//! Fetches the one commit a base scan needs and the clone does not have (ADR 0305).
//!
//! The reference is built from the checked name with a fixed pattern and lands in a namespace of
//! its own, `refs/codeskimr/base/`: no other reference is touched and `HEAD` never moves. The
//! fetch is shallow (one commit), reads the clone with the hardened settings of an update, asks for
//! the credential of the project only, and ends at a time limit and a size limit.

use std::fs;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::compare::{BaseKind, BaseRequest};
use codeskimr_application::error::CodedError;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{BranchName, GitUrl};
use gix::progress::Discard;
use gix::remote::Direction;
use gix::remote::fetch::{Shallow, Tags};

use super::{GitCache, Login, LoginRefusal, cancelled, classify_failure, folder_name, responder};
use crate::consts::{
    BASE_FETCH_BRANCH_SOURCE, BASE_FETCH_BRANCH_TARGET, BASE_FETCH_COMMIT_TARGET,
    BASE_FETCH_CONFIG_OVERRIDES, BASE_FETCH_HASH_LENGTHS, BASE_FETCH_NO_MATCH_HINT,
    BASE_FETCH_POLL_MS, BASE_FETCH_TAG_TARGET, BASE_TAG_PREFIX, CLONE_CONFIG_OVERRIDES,
    GIT_DIR_NAME, MILLIS_PER_SECOND, OBJECTS_DIR_NAME, PACK_DIR_NAME, REFSPEC_FORCE,
    REFSPEC_SEPARATOR, SHALLOW_CLONE_DEPTH, SHALLOW_FILE_NAME, SHALLOW_RESTORE_NAME,
};
use crate::error::SourceError;

/// How long and how much the fetch of a base may take.
#[derive(Debug, Clone, Copy)]
pub struct BaseFetchLimits {
    /// The most seconds the transfer may run.
    pub seconds: u64,
    /// The most bytes the transfer may add to the clone.
    pub bytes: u64,
}

/// The pattern of the reference to fetch for `request`, or `None` if the name cannot be fetched
/// (the start of a hash is no name a remote can be asked for). Source and target are built from
/// fixed parts and the checked name, and the whole of both is checked as a reference name again.
pub(super) fn base_refspec(request: &BaseRequest) -> Option<String> {
    let name = request.name();
    let (source, target): (String, String) = match request.kind() {
        BaseKind::Tag => (
            [BASE_TAG_PREFIX, name].concat(),
            [BASE_FETCH_TAG_TARGET, name].concat(),
        ),
        BaseKind::Branch => (
            [BASE_FETCH_BRANCH_SOURCE, name].concat(),
            [BASE_FETCH_BRANCH_TARGET, name].concat(),
        ),
        BaseKind::Commit => {
            let full = BASE_FETCH_HASH_LENGTHS.contains(&name.len())
                && name.chars().all(|c| c.is_ascii_hexdigit());
            if !full {
                return None;
            }
            let hash = name.to_ascii_lowercase();
            (
                hash.clone(),
                [BASE_FETCH_COMMIT_TARGET, hash.as_str()].concat(),
            )
        }
        BaseKind::Release => return None,
    };
    let checked = |text: &str| gix::validate::reference::name(text.into()).is_ok();
    let source_ok = request.kind() == BaseKind::Commit || checked(&source);
    (source_ok && checked(&target))
        .then(|| [REFSPEC_FORCE, &source, REFSPEC_SEPARATOR, &target].concat())
}

impl GitCache {
    /// Fetches the commit that `request` names from the remote of the clone of `branch` at `url`
    /// into the clone, as a shallow fetch into `refs/codeskimr/base/`. Only call it when the
    /// clone does not have the commit.
    ///
    /// # Errors
    /// `CMP-403` if the name cannot be fetched (the start of a hash) or the remote lacks it,
    /// `CMP-407` if a limit was hit, the code of the Git failure
    /// otherwise (`SRC-...`); a raised `cancel` ends the fetch with the code of a cancel. No
    /// text of the failure carries a credential or a path.
    pub fn fetch_base(
        &self,
        (url, branch): (&GitUrl, &BranchName),
        request: &BaseRequest,
        (login, cancel): (Option<&Login>, &CancelToken),
        limits: BaseFetchLimits,
    ) -> Result<(), CodedError> {
        let spec = base_refspec(request).ok_or_else(|| CodedError::new(ErrorCode::BaseNotFound))?;
        let clone = self.cache_root.join(folder_name(url, branch));
        if !clone.join(GIT_DIR_NAME).is_dir() {
            return Err(CodedError::new(ErrorCode::BaseWorkFailed));
        }
        let _turn = super::CloneLock::take_turns(&clone, cancel)?;
        let run = Run {
            url,
            branch,
            login,
            cancel,
            limits,
            depth: SHALLOW_CLONE_DEPTH,
        };
        run.fetch(&clone, &spec)?;
        let target = spec
            .rsplit_once(REFSPEC_SEPARATOR)
            .map(|(_, target)| target);
        super::base_prune::prune_base_refs(&clone, target);
        Ok(())
    }
}

/// One fetch of a base.
pub(super) struct Run<'a> {
    pub(super) url: &'a GitUrl,
    pub(super) branch: &'a BranchName,
    pub(super) login: Option<&'a Login>,
    pub(super) cancel: &'a CancelToken,
    pub(super) limits: BaseFetchLimits,
    /// How many commits deep the shallow fetch goes.
    pub(super) depth: u32,
}

/// Why the watcher stopped the transfer.
#[derive(Default)]
struct Verdict {
    interrupt: AtomicBool,
    over_limit: AtomicBool,
}

impl Run<'_> {
    pub(super) fn fetch(&self, clone: &Path, spec: &str) -> Result<(), SourceError> {
        let packs = clone
            .join(GIT_DIR_NAME)
            .join(OBJECTS_DIR_NAME)
            .join(PACK_DIR_NAME);
        let before = folder_bytes(&packs);
        let known = pack_names(&packs);
        let shallow = fs::read(shallow_file(clone)).ok();
        let started = Instant::now();
        let verdict = Verdict::default();
        let finished = AtomicBool::new(false);
        let result = std::thread::scope(|scope| {
            scope.spawn(|| self.watch((&packs, before, started), &verdict, &finished));
            let result = self.transfer(clone, spec, &verdict.interrupt);
            finished.store(true, Ordering::Release);
            result
        });
        let grown = folder_bytes(&packs).saturating_sub(before);
        let slow = started.elapsed() > Duration::from_secs(self.limits.seconds);
        let outcome = if self.cancel.is_cancelled() {
            Err(cancelled())
        } else if verdict.over_limit.load(Ordering::Acquire) || slow || grown > self.limits.bytes {
            Err(SourceError::BaseFetchOverLimit)
        } else {
            result
        };
        if outcome.is_err() {
            // A fetch that failed leaves nothing: a second try must run into the limit again and
            // not find the state in the clone.
            undo(clone, spec, (&packs, &known));
            restore_shallow(clone, shallow);
        }
        outcome.map_err(not_on_remote)
    }

    /// Ends the transfer when the cancel was raised or a limit is hit.
    fn watch(
        &self,
        (packs, before, started): (&Path, u64, Instant),
        verdict: &Verdict,
        done: &AtomicBool,
    ) {
        let limit = Duration::from_millis(self.limits.seconds.saturating_mul(MILLIS_PER_SECOND));
        while !done.load(Ordering::Acquire) {
            let over = started.elapsed() > limit
                || folder_bytes(packs).saturating_sub(before) > self.limits.bytes;
            if over {
                verdict.over_limit.store(true, Ordering::Release);
            }
            if over || self.cancel.is_cancelled() {
                verdict.interrupt.store(true, Ordering::Release);
            }
            std::thread::sleep(Duration::from_millis(BASE_FETCH_POLL_MS));
        }
    }

    fn transfer(
        &self,
        clone: &Path,
        spec: &str,
        interrupt: &AtomicBool,
    ) -> Result<(), SourceError> {
        let failed = |error: &dyn std::error::Error| SourceError::git_failed(error);
        let options = gix::open::Options::default().config_overrides(BASE_FETCH_CONFIG_OVERRIDES);
        let mut repo = gix::open_opts(clone, options).map_err(|error| failed(&error))?;
        repo.committer_or_set_generic_fallback()
            .map_err(|error| failed(&error))?;
        let remote = repo
            .remote_at(self.url.as_str())
            .map_err(|error| failed(&error))?
            .with_fetch_tags(Tags::None)
            .with_refspecs([spec], Direction::Fetch)
            .map_err(|error| failed(&error))?;
        let refusal = LoginRefusal::default();
        let sort = |error| self.sort(&refusal, error);
        let mut connection = remote.connect(Direction::Fetch).map_err(sort)?;
        let origin = self.url.origin().to_owned();
        connection.set_credentials(responder(self.login.cloned(), refusal.clone(), origin));
        let depth = NonZeroU32::new(self.depth).unwrap_or(NonZeroU32::MIN);
        connection
            .prepare_fetch(Discard, gix::remote::ref_map::Options::default())
            .map_err(sort)?
            .with_shallow(Shallow::DepthAtRemote(depth))
            .receive(Discard, interrupt)
            .map(|_| ())
            .map_err(sort)
    }

    /// The failure of the transfer as the code a person can act on: a refused login by the reason
    /// the secret store gave, otherwise as every fetch sorts it (rejected credential, login
    /// needed, other failure).
    pub(super) fn sort<E>(&self, refusal: &LoginRefusal, error: E) -> SourceError
    where
        gix::Error: From<E>,
    {
        refusal.take().map_or_else(
            || classify_failure(&gix::Error::from(error), self.branch, self.login.is_some()),
            SourceError::from,
        )
    }
}

#[cfg(test)]
#[path = "base_fetch_tests.rs"]
mod tests;

/// The error of a fetch whose pattern matched no reference of the remote is "not found".
fn not_on_remote(error: SourceError) -> SourceError {
    match &error {
        SourceError::GitFetchFailed { detail } if detail.contains(BASE_FETCH_NO_MATCH_HINT) => {
            SourceError::BaseNotOnRemote
        }
        _ => error,
    }
}

/// The names of the files directly in `dir`.
fn pack_names(dir: &Path) -> Vec<std::ffi::OsString> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.file_name())
        .collect()
}

/// Deletes the reference the fetch wrote and the pack files it added to `packs` (those not in
/// `known`). Every step is best effort: what cannot be removed stays for the next normal fetch.
fn undo(clone: &Path, spec: &str, (packs, known): (&Path, &[std::ffi::OsString])) {
    let options = gix::open::Options::default().config_overrides(CLONE_CONFIG_OVERRIDES);
    let target = spec
        .rsplit_once(REFSPEC_SEPARATOR)
        .map(|(_, target)| target);
    if let (Ok(repo), Some(target)) = (gix::open_opts(clone, options), target)
        && let Ok(reference) = repo.find_reference(target)
    {
        let _ = reference.delete();
    }
    for name in pack_names(packs)
        .into_iter()
        .filter(|name| !known.contains(name))
    {
        let _ = fs::remove_file(packs.join(name));
    }
}

/// The file that lists the commits where the history of a shallow clone ends.
fn shallow_file(clone: &Path) -> PathBuf {
    clone.join(GIT_DIR_NAME).join(SHALLOW_FILE_NAME)
}

/// Puts the shallow file back as it was before a fetch that failed: the fetch added the commit it
/// asked for, whose pack is removed again. The old content is written beside the file and renamed
/// over it, so no reader sees a half-written file. Best effort, like the rest of the undo: a pack
/// that could not be removed leaves its objects in the clone, which the next normal fetch drops.
fn restore_shallow(clone: &Path, before: Option<Vec<u8>>) {
    let path = shallow_file(clone);
    let _ = match before {
        Some(bytes) => {
            let beside = path.with_file_name(SHALLOW_RESTORE_NAME);
            fs::write(&beside, bytes).and_then(|()| fs::rename(&beside, &path))
        }
        None => fs::remove_file(&path),
    };
}

/// The size of the files directly in `dir`; a link is not followed.
fn folder_bytes(dir: &Path) -> u64 {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| fs::symlink_metadata(entry.path()).ok())
        .filter(fs::Metadata::is_file)
        .map(|meta| meta.len())
        .sum()
}
