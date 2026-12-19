//! The probe clone of the tree for a Git source (ADR 0256): one shallow fetch of the newest
//! commit into a temporary folder, no working tree, counted per folder like a folder browse and
//! deleted at once, whatever the way out. A probe clone that a crash left behind is removed by
//! the clean-up at the next start.
//!
//! The Git library has no partial clone (`--filter=blob:none`), so the blobs of the commit come
//! with it; they are read only to count lines and never written to a working tree.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use std::sync::Arc;

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{BrowsedFolder, CredentialStore, GitBrowser};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{BranchName, GitUrl, ProjectSource};

use super::{Attempt, Login, classify_failure, configured_clone, fetch_only};
use crate::browse::{Direct, WalkBrowser, lines_in, totals};
use crate::consts::{
    CANCEL_POLL_MS, CANCELLED_DETAIL, PROBE_FOLDER_MODE, PROBE_FOLDER_NAME, PROBE_LIMIT_DETAIL,
    PROBE_MAX_DEPTH, PROBE_MAX_ENTRIES, PROBE_PREFIX, PROBE_TIME_LIMIT_SECS, PROBE_TIMEOUT_DETAIL,
    RELATIVE_PATH_SEPARATOR, WORK_SEPARATOR,
};
use crate::error::SourceError;
use crate::fetcher::login_of;

/// Counts the folders of the newest commit of a branch without keeping anything.
#[derive(Debug, Clone)]
pub struct GitProbe {
    root: PathBuf,
    browser: WalkBrowser,
}

impl GitProbe {
    /// The probe below the Git cache folder `cache_root`; `browser` brings the languages, markers
    /// and exclusions of a folder browse.
    #[must_use]
    pub fn new(cache_root: &Path, browser: WalkBrowser) -> Self {
        Self {
            root: cache_root.join(PROBE_FOLDER_NAME),
            browser,
        }
    }

    /// Removes the probe clones that are left over (a crash): the entries with the fixed prefix
    /// in which nothing changed for as long as a probe may run, so a probe of another running
    /// program stays. A link is removed, never followed. Failures are ignored.
    pub fn clean_up(&self) {
        crate::stale::remove_idle_with_prefix(
            &self.root,
            PROBE_PREFIX,
            Duration::from_secs(PROBE_TIME_LIMIT_SECS),
        );
    }

    /// The folders of the newest commit of `branch`, as a folder browse counts them. The probe
    /// clone is gone when this returns.
    ///
    /// # Errors
    /// [`SourceError::BranchNotFound`], [`SourceError::AuthRequired`],
    /// [`SourceError::Credential`], [`SourceError::TooLarge`] and
    /// [`SourceError::GitFetchFailed`] (also for a cancel, a time out and a repository over the
    /// limits).
    pub fn browse(
        &self,
        url: &GitUrl,
        branch: &BranchName,
        login: Option<&Login>,
        cancel: &CancelToken,
    ) -> Result<Vec<BrowsedFolder>, SourceError> {
        let folder = ProbeFolder::create(&self.root)?;
        let attempt = Attempt {
            url,
            branch,
            login,
            cancel,
            sparse: None,
        };
        let interrupt = AtomicBool::new(false);
        let finished = AtomicBool::new(false);
        std::thread::scope(|scope| {
            scope.spawn(|| watch_limits(cancel, &interrupt, &finished));
            let result = self.count(&attempt, &folder.path, &interrupt);
            finished.store(true, Ordering::Release);
            result
        })
    }

    fn count(
        &self,
        attempt: &Attempt<'_>,
        path: &Path,
        interrupt: &AtomicBool,
    ) -> Result<Vec<BrowsedFolder>, SourceError> {
        let used_login = attempt.login.is_some();
        let classify = |error: &gix::Error| classify_failure(error, attempt.branch, used_login);
        let (prepare, refusal) = configured_clone(attempt, path)?;
        let (repo, _) = fetch_only(prepare, &refusal, interrupt, &classify)?;
        if interrupt.load(Ordering::Acquire) {
            return Err(stopped(attempt.cancel));
        }
        let tree = repo
            .head_commit()
            .and_then(|commit| commit.tree_id())
            .map_err(|error| SourceError::git_failed(&error))?;
        let mut walk = Walk {
            browser: &self.browser,
            repo: &repo,
            interrupt,
            direct: BTreeMap::new(),
            entries: 0,
            bytes: 0,
        };
        walk.tree(tree.detach(), "", 0)?;
        Ok(totals(walk.direct))
    }
}

/// Raises the interrupt flag of the Git library when the cancel token is set or the time limit
/// has passed, until `finished` is set.
fn watch_limits(cancel: &CancelToken, interrupt: &AtomicBool, finished: &AtomicBool) {
    let started = Instant::now();
    while !finished.load(Ordering::Acquire) {
        if cancel.is_cancelled() || started.elapsed() >= Duration::from_secs(PROBE_TIME_LIMIT_SECS)
        {
            interrupt.store(true, Ordering::Release);
        }
        std::thread::sleep(Duration::from_millis(CANCEL_POLL_MS));
    }
}

/// The failure of a probe that was interrupted: a cancel, or else the time limit.
fn stopped(cancel: &CancelToken) -> SourceError {
    let detail = if cancel.is_cancelled() {
        CANCELLED_DETAIL
    } else {
        PROBE_TIMEOUT_DETAIL
    };
    SourceError::GitFetchFailed {
        detail: detail.to_owned(),
    }
}

/// The walk over the trees of one commit.
struct Walk<'a> {
    browser: &'a WalkBrowser,
    repo: &'a gix::Repository,
    interrupt: &'a AtomicBool,
    direct: BTreeMap<String, Direct>,
    entries: usize,
    bytes: u64,
}

impl Walk<'_> {
    /// Counts the files of the tree and of every folder below it.
    fn tree(&mut self, id: gix::ObjectId, folder: &str, depth: usize) -> Result<(), SourceError> {
        if depth > PROBE_MAX_DEPTH {
            return Err(over_limit());
        }
        let tree = self
            .repo
            .find_tree(id)
            .map_err(|error| SourceError::git_failed(&error))?;
        for entry in tree.iter() {
            let entry = entry.map_err(|error| SourceError::git_failed(&error))?;
            self.entries += 1;
            if self.entries > PROBE_MAX_ENTRIES {
                return Err(over_limit());
            }
            if self.interrupt.load(Ordering::Acquire) {
                return Err(SourceError::GitFetchFailed {
                    detail: PROBE_TIMEOUT_DETAIL.to_owned(),
                });
            }
            let name = entry.filename().to_string();
            let mode = entry.mode();
            if mode.is_tree() {
                if !self.browser.config().excluded_folders.contains(&name) {
                    self.tree(entry.oid().to_owned(), &join(folder, &name), depth + 1)?;
                }
            } else if mode.is_blob() {
                self.file(entry.oid().to_owned(), folder, &name)?;
            }
        }
        Ok(())
    }

    /// Notes one file in the folder that holds it. Links and submodules are not files.
    fn file(&mut self, id: gix::ObjectId, folder: &str, name: &str) -> Result<(), SourceError> {
        let slot = self.direct.entry(folder.to_owned()).or_default();
        if self.browser.is_marker(name) {
            slot.add_marker(name.to_owned());
        }
        let Some(language) = self.browser.language_of(Path::new(name)) else {
            return Ok(());
        };
        let blob = self
            .repo
            .find_blob(id)
            .map_err(|error| SourceError::git_failed(&error))?;
        self.bytes = self.bytes.saturating_add(blob.data.len() as u64);
        let limit = self.browser.config().max_total_bytes;
        if self.bytes > limit {
            return Err(SourceError::TooLarge { limit_bytes: limit });
        }
        slot.add_file(language, lines_in(&blob.data));
        Ok(())
    }
}

fn over_limit() -> SourceError {
    SourceError::GitFetchFailed {
        detail: PROBE_LIMIT_DETAIL.to_owned(),
    }
}

fn join(folder: &str, name: &str) -> String {
    if folder.is_empty() {
        name.to_owned()
    } else {
        format!("{folder}{RELATIVE_PATH_SEPARATOR}{name}")
    }
}

/// The folder of one probe clone; dropping it deletes the clone, on every way out.
struct ProbeFolder {
    path: PathBuf,
}

impl ProbeFolder {
    /// A new folder below `root`, rights for the owner only, with a name that no other probe has.
    fn create(root: &Path) -> Result<Self, SourceError> {
        create_private(root).map_err(|error| SourceError::git_failed(&error))?;
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        let name = format!(
            "{PROBE_PREFIX}{}{WORK_SEPARATOR}{:?}{WORK_SEPARATOR}{nanos}",
            std::process::id(),
            std::thread::current().id()
        );
        Ok(Self {
            path: root.join(name),
        })
    }
}

impl Drop for ProbeFolder {
    fn drop(&mut self) {
        remove_entry(&self.path);
    }
}

/// Creates the folder and its parents; on Unix the folders get the rights of the owner only.
fn create_private(path: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new()
            .recursive(true)
            .mode(PROBE_FOLDER_MODE)
            .create(path)
    }
    #[cfg(not(unix))]
    {
        fs::create_dir_all(path)
    }
}

/// Removes a folder or a link at `path`; a link is removed, not followed. Failures are ignored:
/// the clean-up at the next start tries again.
fn remove_entry(path: &Path) {
    let removed = match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => fs::remove_dir_all(path),
        Ok(_) => fs::remove_file(path),
        Err(error) => Err(error),
    };
    if removed.is_err() {
        tracing::warn!(probe = ?path.file_name(), "a probe clone could not be removed");
    }
}

/// The `GitBrowser` port: the probe clone with the credentials of the secret store.
#[derive(Debug)]
pub struct ProbeBrowser<S> {
    probe: GitProbe,
    credentials: Arc<S>,
}

impl<S> ProbeBrowser<S> {
    /// The browser that counts with `probe` and logs in with credentials from `credentials`.
    #[must_use]
    pub fn new(probe: GitProbe, credentials: Arc<S>) -> Self {
        Self { probe, credentials }
    }
}

impl<S: CredentialStore + 'static> GitBrowser for ProbeBrowser<S> {
    fn browse(
        &self,
        source: &ProjectSource,
        cancel: &CancelToken,
    ) -> Result<Vec<BrowsedFolder>, CodedError> {
        let ProjectSource::Git {
            url,
            branch,
            credential,
        } = source
        else {
            return Err(CodedError::new(ErrorCode::ProjectSourceInvalid));
        };
        let login = login_of(&self.credentials, credential.as_ref());
        Ok(self.probe.browse(url, branch, login.as_ref(), cancel)?)
    }
}
