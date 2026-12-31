//! Git sources: shallow clone of one branch into a cache folder (blueprint section 7, "Fetch").
//!
//! An update works in a private work folder and then swaps the result in: the Git data of the old
//! copy is duplicated there, only the new commits are fetched into it and the files are written
//! from them (`update.rs`). If there is no old copy or the update fails for any reason, the branch
//! is cloned again. Either way the old copy is parked, the new one is moved into place, and only
//! then the old one is deleted. If anything fails or the scan is cancelled, the old copy is back in
//! place and the work folder is removed.
//! A crash skips that cleanup; the next fetch removes work folders in which nothing changed for a day
//! and parked copies of swaps that began a day ago.
//!
//! Secrets never reach the clone: `GitUrl` carries no credentials (Git would write the URL into
//! `.git/config`), and a credential from the secret store is lent to the login
//! callback of the connection for exactly one attempt (blueprint 12.2, 12.3).

use std::collections::HashMap;
use std::fs;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError, TryLockError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::ports::{AuthError, Credential, FetchedSource, SourceHold};
use codeskimr_codes::Coded;
use codeskimr_domain::{BranchName, CommitHash, FolderPath, GitUrl, ProjectSource};
use gix::credentials::helper::Action;
use gix::credentials::protocol::Outcome;
use gix::sec::identity::Credentials;

use crate::consts::{
    AUTH_FAILURE_HINTS, BRANCH_REF_PREFIX, CANCEL_POLL_MS, CANCELLED_DETAIL,
    CLONE_CONFIG_OVERRIDES, HTTP_NOT_FOUND_HINT, LOG_CODE, LOG_REASON, MISSING_BRANCH_HINT,
    NO_LOGIN_MESSAGE, SHALLOW_CLONE_DEPTH, URL_SCHEME_MARKER, WORK_FOLDER_MAX_AGE_SECS,
    WORK_PREFIX, WORK_SEPARATOR,
};
use crate::error::{SourceError, error_chain_text};

mod base_fetch;
mod base_prune;
mod file_lock;
mod probe;
mod sparse;
mod update;
mod work_fetch;
mod work_forget;
mod work_fork;
mod work_list;
mod work_refspec;

pub use base_fetch::BaseFetchLimits;
pub use probe::{GitProbe, ProbeBrowser};
pub use sparse::SparseSet;
pub use work_list::{WorkListLimits, WorkTip};

/// Lends the credential of a login to a closure, once per call. It reads from the secret store
/// every time and nothing is kept between calls.
type Lender = dyn Fn(&mut dyn FnMut(&Credential)) -> Result<(), AuthError> + Send + Sync;

/// How to log in to a remote that wants credentials.
#[derive(Clone)]
pub struct Login {
    lender: Arc<Lender>,
}

impl Login {
    /// A login that takes its credential from `lend`.
    pub fn new(
        lend: impl Fn(&mut dyn FnMut(&Credential)) -> Result<(), AuthError> + Send + Sync + 'static,
    ) -> Self {
        Self {
            lender: Arc::new(lend),
        }
    }
}

/// Clones Git repositories below `cache_root`, one folder per URL and branch.
#[derive(Debug, Clone)]
pub struct GitCache {
    cache_root: PathBuf,
    /// The scans that read each clone of this cache: a fetch waits until none of them reads the
    /// clone it swaps (ADR 0256, H3).
    locks: Arc<Mutex<HashMap<PathBuf, Arc<CloneLock>>>>,
}

/// The turn to fetch of each clone of the process: a fetch of a shared clone waits for another fetch
/// of it, so two sub projects never swap the same folder at once, and the fetch of a base (which
/// builds a cache of its own) does not run beside a normal fetch (issue #2518). The key is the
/// folder as `cache_root.join(folder_name(..))` names it, which both fetches use. Another process
/// is kept out by the lock file of the clone (`file_lock`). A mutex lives as long as the process,
/// one for each clone that was fetched.
fn turn_of(target: &Path) -> &'static Mutex<()> {
    static TURNS: OnceLock<Mutex<HashMap<PathBuf, &'static Mutex<()>>>> = OnceLock::new();
    let mut turns = TURNS
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    turns
        .entry(target.to_path_buf())
        .or_insert_with(|| Box::leak(Box::default()))
}

/// The scans that read one clone: a fetch waits until no scan reads the clone.
#[derive(Debug, Default)]
struct CloneLock {
    /// How many scans read the clone now.
    readers: Mutex<usize>,
    /// Signals that a scan has let go of the clone.
    idle: Condvar,
}

/// A scan that reads the clone; the clone is not swapped while one exists. It is the token that
/// the [`SourceHold`] of the fetched source holds.
struct ScanHold(Arc<CloneLock>);

/// The turn to fetch of one clone: the turn of the process and the lock file for other processes.
struct Turn {
    _file: fs::File,
    _process: MutexGuard<'static, ()>,
}

impl CloneLock {
    /// Waits for both turns to fetch the clone at `target`: the one of this process, then the lock
    /// file, which another process holds too.
    fn take_turns(target: &Path, cancel: &CancelToken) -> Result<Turn, SourceError> {
        let process = Self::take_turn(turn_of(target), cancel)?;
        let file = file_lock::take_file(target, cancel)?;
        Ok(Turn {
            _file: file,
            _process: process,
        })
    }

    fn readers(&self) -> std::sync::MutexGuard<'_, usize> {
        self.readers.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Waits for the turn to fetch; a cancel ends the wait, also behind a fetch that waits for the
    /// scans itself. The turn is held from the start of a fetch until it has handed out the hold of
    /// its own scan.
    fn take_turn(
        turn: &'static Mutex<()>,
        cancel: &CancelToken,
    ) -> Result<MutexGuard<'static, ()>, SourceError> {
        loop {
            match turn.try_lock() {
                Ok(turn) => return Ok(turn),
                Err(TryLockError::Poisoned(poisoned)) => return Ok(poisoned.into_inner()),
                Err(TryLockError::WouldBlock) if cancel.is_cancelled() => return Err(cancelled()),
                Err(TryLockError::WouldBlock) => {
                    std::thread::sleep(Duration::from_millis(CANCEL_POLL_MS));
                }
            }
        }
    }

    /// Waits until no scan reads the clone. Only a fetch adds a reader, and a fetch holds
    /// its turn meanwhile, so nothing new comes in while this waits.
    fn wait_for_scans(&self, cancel: &CancelToken) -> Result<(), SourceError> {
        let mut readers = self.readers();
        while *readers > 0 {
            if cancel.is_cancelled() {
                return Err(cancelled());
            }
            readers = self
                .idle
                .wait_timeout(readers, Duration::from_millis(CANCEL_POLL_MS))
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        Ok(())
    }

    /// Takes a place among the scans that read the clone.
    fn hold(self: &Arc<Self>) -> SourceHold {
        *self.readers() += 1;
        SourceHold::new(ScanHold(Arc::clone(self)))
    }
}

impl Drop for ScanHold {
    fn drop(&mut self) {
        let mut readers = self.0.readers();
        *readers = readers.saturating_sub(1);
        self.0.idle.notify_all();
    }
}

impl GitCache {
    /// Creates the cache; the folder is created on first use.
    #[must_use]
    pub fn new(cache_root: PathBuf) -> Self {
        Self {
            cache_root,
            locks: Arc::default(),
        }
    }

    /// Where the clone of `branch` of `url` lies, whether or not it was fetched yet. Nothing is
    /// created or fetched.
    #[must_use]
    pub fn checkout_dir(&self, url: &GitUrl, branch: &BranchName) -> PathBuf {
        self.cache_root.join(folder_name(url, branch))
    }

    /// Deletes the clone of `branch` of `url` below the cache folder, if there is one. Only the
    /// folder this cache named for the pair is touched, never a path that came from the caller;
    /// a link in its place is removed, not followed. The empty lock file next to the clone stays
    /// (see `file_lock`): removing it could let two fetches lock two different files.
    ///
    /// # Errors
    /// The failure of the file system, except that a clone that is not there is no failure.
    pub fn remove_checkout(&self, url: &GitUrl, branch: &BranchName) -> std::io::Result<()> {
        let target = self.checkout_dir(url, branch);
        match fs::symlink_metadata(&target) {
            Ok(meta) if meta.is_dir() => fs::remove_dir_all(&target),
            Ok(_) => fs::remove_file(&target),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        }
    }

    /// Deletes the clone of a project and carries on when it stays: the folder that is still
    /// there (the failure is logged), or `None` when the clone is gone or `source` has none.
    #[must_use]
    pub fn remove_or_report(&self, source: &ProjectSource) -> Option<String> {
        let ProjectSource::Git { url, branch, .. } = source else {
            return None;
        };
        let error = self.remove_checkout(url, branch).err()?;
        let folder = self.checkout_dir(url, branch);
        tracing::warn!(kind = ?error.kind(), clone = ?folder.file_name());
        Some(folder.to_string_lossy().into_owned())
    }

    /// The lock of the clone at `target`.
    fn lock_of(&self, target: &Path) -> Arc<CloneLock> {
        let mut locks = self.locks.lock().unwrap_or_else(PoisonError::into_inner);
        Arc::clone(locks.entry(target.to_path_buf()).or_default())
    }

    /// Makes the newest commit of `branch` available and returns where it lies.
    ///
    /// Without `login` there is no login; the system's Git credential helper is never asked (ADR 0253).
    ///
    /// # Errors
    /// [`SourceError::BranchNotFound`], [`SourceError::AuthRequired`],
    /// [`SourceError::Credential`] or [`SourceError::GitFetchFailed`] (also when `cancel` was
    /// raised).
    pub fn fetch(
        &self,
        url: &GitUrl,
        branch: &BranchName,
        login: Option<&Login>,
        cancel: &CancelToken,
    ) -> Result<FetchedSource, SourceError> {
        self.fetch_sparse((url, branch), (login, cancel), None)
    }

    /// Like [`GitCache::fetch`]; with a sparse set only the files below its folders are written
    /// to the working tree (ADR 0256). One fetch serves every sub project that uses the clone.
    ///
    /// # Errors
    /// As [`GitCache::fetch`].
    pub fn fetch_sparse(
        &self,
        (url, branch): (&GitUrl, &BranchName),
        (login, cancel): (Option<&Login>, &CancelToken),
        sparse: Option<&SparseSet>,
    ) -> Result<FetchedSource, SourceError> {
        if cancel.is_cancelled() {
            return Err(cancelled());
        }
        fs::create_dir_all(&self.cache_root).map_err(|error| SourceError::git_failed(&error))?;
        crate::stale::remove_left_behind(
            &self.cache_root,
            Duration::from_secs(WORK_FOLDER_MAX_AGE_SECS),
        );
        let target = self.cache_root.join(folder_name(url, branch));
        let lock = self.lock_of(&target);
        let _turn = CloneLock::take_turns(&target, cancel)?;
        let work = WorkFolder::new(&self.cache_root);
        let attempt = Attempt {
            url,
            branch,
            login,
            cancel,
            sparse,
        };
        prepare_polling(&attempt, &target, &work.fresh)?;
        let commit = head_commit(&work.fresh)?;
        // The scans that read the clone end first; the new copy goes in when nobody reads it, and
        // the scan of this fetch takes its place among the readers before any other fetch can.
        lock.wait_for_scans(cancel)?;
        work.swap_into(&target)?;
        let hold = lock.hold();
        let root = FolderPath::new(target.to_string_lossy().into_owned())
            .map_err(|error| SourceError::git_failed(&error))?;
        Ok(FetchedSource {
            root,
            commit: Some(commit),
            refs: crate::refs::of_clone(&target, branch.as_str()),
            hold,
        })
    }
}

fn cancelled() -> SourceError {
    SourceError::GitFetchFailed {
        detail: CANCELLED_DETAIL.to_owned(),
    }
}

/// A stable folder name for a URL and branch; it contains no part of the URL itself.
fn folder_name(url: &GitUrl, branch: &BranchName) -> String {
    let mut hasher = blake3::Hasher::new();
    hasher.update(url.as_str().as_bytes());
    hasher.update(&[0]);
    hasher.update(branch.as_str().as_bytes());
    hasher.finalize().to_hex().to_string()
}

/// The private folders of one fetch. Dropping it removes whatever is left in them.
struct WorkFolder {
    /// Where the new clone is prepared.
    fresh: PathBuf,
    /// Where the old copy is parked during the swap.
    parked: PathBuf,
}

impl WorkFolder {
    fn new(cache_root: &Path) -> Self {
        // Process, thread and time tell concurrent fetches apart without shared state.
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        let id = format!(
            "{WORK_PREFIX}{}{WORK_SEPARATOR}{:?}{WORK_SEPARATOR}{nanos}",
            std::process::id(),
            std::thread::current().id()
        );
        Self {
            fresh: cache_root.join(&id),
            parked: cache_root.join(format!("{id}{WORK_SEPARATOR}{WORK_PREFIX}")),
        }
    }

    /// Replaces `target` by the new clone; on failure the old copy is restored.
    fn swap_into(&self, target: &Path) -> Result<(), SourceError> {
        let had_old = target.exists();
        if had_old {
            fs::rename(target, &self.parked).map_err(|error| SourceError::git_failed(&error))?;
        }
        if let Err(error) = fs::rename(&self.fresh, target) {
            if had_old {
                // Best effort: the old copy is the only valid state left.
                let _ = fs::rename(&self.parked, target);
            }
            return Err(SourceError::git_failed(&error));
        }
        Ok(())
    }
}

impl Drop for WorkFolder {
    fn drop(&mut self) {
        // Leftovers of a failed fetch; nothing useful can be done if the removal fails.
        let _ = fs::remove_dir_all(&self.fresh);
        let _ = fs::remove_dir_all(&self.parked);
    }
}

/// What one clone needs to know.
struct Attempt<'a> {
    url: &'a GitUrl,
    branch: &'a BranchName,
    login: Option<&'a Login>,
    cancel: &'a CancelToken,
    sparse: Option<&'a SparseSet>,
}

/// Prepares the new copy in `fresh`: an update of the copy in `target` if there is one, otherwise
/// (or if the update fails for any reason other than a cancel) a clone. Meanwhile a helper thread
/// turns the cancel token into Git's interrupt flag.
fn prepare_polling(attempt: &Attempt<'_>, target: &Path, fresh: &Path) -> Result<(), SourceError> {
    let interrupt = AtomicBool::new(false);
    let finished = AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            while !finished.load(Ordering::Acquire) {
                if attempt.cancel.is_cancelled() {
                    interrupt.store(true, Ordering::Release);
                }
                std::thread::sleep(Duration::from_millis(CANCEL_POLL_MS));
            }
        });
        let result = update_or_clone(attempt, target, fresh, &interrupt);
        finished.store(true, Ordering::Release);
        result
    })
}

/// An update that fails for any reason but a cancel is not reported to the caller: the clone that
/// follows gives the answer it needs. The reason is logged instead (issue #365), so a clone that
/// keeps falling back can be found. If the leftovers of the update cannot be removed, the clone
/// fails on the folder that is not empty.
fn update_or_clone(
    attempt: &Attempt<'_>,
    target: &Path,
    fresh: &Path,
    interrupt: &AtomicBool,
) -> Result<(), SourceError> {
    if update::can_update(target) {
        match update::check_pack_count(target) {
            Err(error) => log_reason(&error, false),
            Ok(()) => match update::update_branch(attempt, target, fresh, interrupt) {
                Ok(()) => return Ok(()),
                Err(_) if attempt.cancel.is_cancelled() => return Err(cancelled()),
                Err(error) => log_reason(&error, true),
            },
        }
    }
    if attempt.cancel.is_cancelled() {
        return Err(cancelled());
    }
    // Whatever the update left behind must not get in the way of the clone.
    let _ = fs::remove_dir_all(fresh);
    clone_branch(attempt, fresh, interrupt)
}

/// Logs why the clone is made again instead of updated: as a warning if the update failed, as
/// information if the pack limit asked for it. The text of the cause carries no credentials (E-05)
/// and the log writer masks what is left.
fn log_reason(error: &SourceError, failed: bool) {
    let reason = match error {
        SourceError::GitFetchFailed { detail } => detail.clone(),
        other => other.to_string(),
    };
    if failed {
        tracing::warn!({ LOG_CODE } = error.code().id(), { LOG_REASON } = %reason);
    } else {
        tracing::info!({ LOG_CODE } = error.code().id(), { LOG_REASON } = %reason);
    }
}

/// Shallow clone of one branch with its working tree. With a sparse set only the files below its
/// folders are written (ADR 0256).
fn clone_branch(
    attempt: &Attempt<'_>,
    path: &Path,
    interrupt: &AtomicBool,
) -> Result<(), SourceError> {
    let used_login = attempt.login.is_some();
    let classify = |error: &gix::Error| classify_failure(error, attempt.branch, used_login);
    let (prepare, refusal) = configured_clone(attempt, path)?;
    if let Some(sparse) = attempt.sparse {
        let (repo, _) = fetch_only(prepare, &refusal, interrupt, &classify)?;
        let tip = repo.head_id().map_err(|error| classify(&error))?;
        return update::write_tree(&repo, tip.detach(), Some(sparse), interrupt);
    }
    let mut prepare = prepare;
    let outcome = prepare.fetch_then_checkout(gix::progress::Discard, interrupt);
    let (mut checkout, _) = match outcome {
        Ok(done) => done,
        Err(error) => {
            return Err(refusal
                .take()
                .map_or_else(|| classify(&error), SourceError::from));
        }
    };
    checkout
        .main_worktree(gix::progress::Discard, interrupt)
        .map_err(|error| classify(&error))?;
    Ok(())
}

/// The shallow clone of the branch of `attempt` into `path`, ready to fetch, with the login of
/// the attempt. The refusal tells why the secret store did not give a credential.
fn configured_clone(
    attempt: &Attempt<'_>,
    path: &Path,
) -> Result<(gix::clone::PrepareFetch, LoginRefusal), SourceError> {
    let branch = attempt.branch;
    let depth = NonZeroU32::new(SHALLOW_CLONE_DEPTH).unwrap_or(NonZeroU32::MIN);
    let used_login = attempt.login.is_some();
    let mut prepare = gix::prepare_clone(attempt.url.as_str(), path)
        .map_err(|error| classify_failure(&error, branch, used_login))?
        .with_in_memory_config_overrides(CLONE_CONFIG_OVERRIDES)
        .with_shallow(gix::remote::fetch::Shallow::DepthAtRemote(depth))
        .with_ref_name(Some(&format!("{BRANCH_REF_PREFIX}{branch}")))
        .map_err(|error| SourceError::git_failed(&error))?;
    let refusal = LoginRefusal::default();
    let (login, origin) = (attempt.login.cloned(), attempt.url.origin().to_owned());
    let shared = refusal.clone();
    // Every request of the connection asks the secret store again; nothing is kept in between.
    prepare = prepare.configure_connection(move |connection| {
        connection.set_credentials(responder(login.clone(), shared.clone(), origin.clone()));
        Ok(())
    });
    Ok((prepare, refusal))
}

/// Fetches without writing a working tree.
fn fetch_only(
    mut prepare: gix::clone::PrepareFetch,
    refusal: &LoginRefusal,
    interrupt: &AtomicBool,
    classify: &dyn Fn(&gix::Error) -> SourceError,
) -> Result<(gix::Repository, gix::remote::fetch::Outcome), SourceError> {
    prepare
        .fetch_only(gix::progress::Discard, interrupt)
        .map_err(|error| {
            refusal
                .take()
                .map_or_else(|| classify(&error), SourceError::from)
        })
}

/// Why the secret store could not provide the credential, if that was the reason a login failed.
#[derive(Clone, Default)]
struct LoginRefusal(Arc<Mutex<Option<AuthError>>>);

impl LoginRefusal {
    fn set(&self, error: AuthError) {
        if let Ok(mut slot) = self.0.lock() {
            *slot = Some(error);
        }
    }

    fn take(&self) -> Option<AuthError> {
        self.0.lock().ok().and_then(|mut slot| slot.take())
    }
}

/// The answer of a connection to every request for a login. Without a login nobody answers: the
/// system's credential helper is never asked (ADR 0253), so a source without a credential gets
/// in only if the remote lets everybody in.
fn responder(
    login: Option<Login>,
    refusal: LoginRefusal,
    origin: String,
) -> impl FnMut(Action) -> gix::Result<Option<Outcome>> + Send + 'static {
    move |action| match &login {
        Some(login) => answer(login, &refusal, &origin, action),
        None => Ok(None),
    }
}

/// Answers one request of the connection. Only `Get` needs a secret; Git is not told to store or
/// erase anything, because the secret store is the only place that keeps credentials.
///
/// The credential is only given to the server the source points at. After a redirect to another
/// host Git asks again with the new address; that request gets no credential.
fn answer(
    login: &Login,
    refusal: &LoginRefusal,
    origin: &str,
    action: Action,
) -> gix::Result<Option<Outcome>> {
    let Action::Get(context) = action else {
        return Ok(None);
    };
    if !is_origin(&context, origin) {
        return Ok(None);
    }
    let mut outcome = None;
    let lent = (login.lender)(&mut |credential| {
        outcome = Some(Outcome {
            credentials: Credentials::UsernamePassword {
                username: credential.expose_user().to_owned(),
                password: credential.expose_secret().to_owned(),
                oauth_refresh_token: None,
            },
            next: context.clone().into(),
        });
    });
    match lent {
        Ok(()) => Ok(outcome),
        Err(error) => {
            refusal.set(error);
            Err(gix::error::Exn::from(gix::error::message(NO_LOGIN_MESSAGE)).into())
        }
    }
}

/// Whether the request is for `origin` (`scheme://host[:port]`).
fn is_origin(context: &gix::credentials::protocol::Context, origin: &str) -> bool {
    let mut parts = context.clone();
    if parts.destructure_url_in_place(false).is_err() {
        return false;
    }
    let (Some(protocol), Some(host)) = (&parts.protocol, &parts.host) else {
        return false;
    };
    format!("{protocol}{URL_SCHEME_MARKER}{host}").eq_ignore_ascii_case(origin)
}

/// Sorts a Git failure into the codes a user can act on.
///
/// The failure class comes from the error itself (`gix` marks a refused login as unauthenticated
/// and a missing object as not found), not from its wording. Hosts such as GitHub answer an
/// invalid token for a repository they hide with 403 or 404, so a failed login with a credential
/// is reported as a rejected credential. The missing branch and a plain 404 are still recognised
/// by text, because `gix` has no variant for them; `tests/login.rs` and `tests/fetch.rs` pin the wording.
fn classify_failure(error: &gix::Error, branch: &BranchName, used_login: bool) -> SourceError {
    let text = error_chain_text(error).to_lowercase();
    let refused = error.is_unauthenticated() || error.is_permission_denied();
    if text.contains(MISSING_BRANCH_HINT) {
        SourceError::BranchNotFound {
            branch: branch.clone(),
        }
    } else if used_login && (refused || error.is_not_found() || text.contains(HTTP_NOT_FOUND_HINT))
    {
        SourceError::Credential(AuthError::Rejected)
    } else if refused || AUTH_FAILURE_HINTS.iter().any(|hint| text.contains(hint)) {
        SourceError::AuthRequired
    } else {
        SourceError::git_failed(error)
    }
}

/// The commit the clone's `HEAD` points to.
fn head_commit(path: &Path) -> Result<CommitHash, SourceError> {
    let repository = gix::open(path).map_err(|error| SourceError::git_failed(&error))?;
    let id = repository
        .head_id()
        .map_err(|error| SourceError::git_failed(&error))?;
    CommitHash::new(id.to_hex().to_string()).map_err(|error| SourceError::git_failed(&error))
}
