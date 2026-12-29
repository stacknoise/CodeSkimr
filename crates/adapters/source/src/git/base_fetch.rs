//! Fetches the one commit a base scan needs and the clone does not have (ADR 0305).
//!
//! The reference is built from the checked name with a fixed pattern and lands in a namespace of
//! its own, `refs/codeskimr/base/`: no other reference is touched and `HEAD` never moves. The
//! fetch is shallow (one commit), reads the clone with the hardened settings of an update, asks for
//! the credential of the project only, and ends at a time limit and a size limit.

use std::fs;
use std::num::NonZeroU32;
use std::path::Path;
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

use super::{GitCache, Login, LoginRefusal, cancelled, folder_name, responder};
use crate::consts::{
    BASE_FETCH_BRANCH_SOURCE, BASE_FETCH_BRANCH_TARGET, BASE_FETCH_COMMIT_TARGET,
    BASE_FETCH_HASH_LENGTHS, BASE_FETCH_POLL_MS, BASE_FETCH_TAG_TARGET, BASE_TAG_PREFIX,
    CLONE_CONFIG_OVERRIDES, GIT_DIR_NAME, MILLIS_PER_SECOND, OBJECTS_DIR_NAME, PACK_DIR_NAME,
    REFSPEC_FORCE, REFSPEC_SEPARATOR, SHALLOW_CLONE_DEPTH,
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
    /// `CMP-407` if the name cannot be fetched or a limit was hit, the code of the Git failure
    /// otherwise (`SRC-...`); a raised `cancel` ends the fetch with the code of a cancel. No
    /// text of the failure carries a credential or a path.
    pub fn fetch_base(
        &self,
        (url, branch): (&GitUrl, &BranchName),
        request: &BaseRequest,
        (login, cancel): (Option<&Login>, &CancelToken),
        limits: BaseFetchLimits,
    ) -> Result<(), CodedError> {
        let spec =
            base_refspec(request).ok_or_else(|| CodedError::new(ErrorCode::BaseFetchOverLimit))?;
        let clone = self.cache_root.join(folder_name(url, branch));
        if !clone.join(GIT_DIR_NAME).is_dir() {
            return Err(CodedError::new(ErrorCode::BaseWorkFailed));
        }
        let lock = self.lock_of(&clone);
        let _turn = lock.take_turn(cancel)?;
        let run = Run {
            url,
            login,
            cancel,
            limits,
        };
        Ok(run.fetch(&clone, &spec)?)
    }
}

/// One fetch of a base.
struct Run<'a> {
    url: &'a GitUrl,
    login: Option<&'a Login>,
    cancel: &'a CancelToken,
    limits: BaseFetchLimits,
}

/// Why the watcher stopped the transfer.
#[derive(Default)]
struct Verdict {
    interrupt: AtomicBool,
    over_limit: AtomicBool,
}

impl Run<'_> {
    fn fetch(&self, clone: &Path, spec: &str) -> Result<(), SourceError> {
        let packs = clone
            .join(GIT_DIR_NAME)
            .join(OBJECTS_DIR_NAME)
            .join(PACK_DIR_NAME);
        let before = folder_bytes(&packs);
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
        if self.cancel.is_cancelled() {
            return Err(cancelled());
        }
        if verdict.over_limit.load(Ordering::Acquire) || slow || grown > self.limits.bytes {
            return Err(SourceError::BaseFetchOverLimit);
        }
        result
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
        let options = gix::open::Options::default().config_overrides(CLONE_CONFIG_OVERRIDES);
        let mut repo = gix::open_opts(clone, options).map_err(|error| failed(&error))?;
        repo.committer_or_set_generic_fallback()
            .map_err(|error| failed(&error))?;
        let remote = repo
            .remote_at(self.url.as_str())
            .map_err(|error| failed(&error))?
            .with_fetch_tags(Tags::None)
            .with_refspecs([spec], Direction::Fetch)
            .map_err(|error| failed(&error))?;
        let mut connection = remote
            .connect(Direction::Fetch)
            .map_err(|error| failed(&error))?;
        let refusal = LoginRefusal::default();
        let origin = self.url.origin().to_owned();
        connection.set_credentials(responder(self.login.cloned(), refusal.clone(), origin));
        let depth = NonZeroU32::new(SHALLOW_CLONE_DEPTH).unwrap_or(NonZeroU32::MIN);
        let outcome = connection
            .prepare_fetch(Discard, gix::remote::ref_map::Options::default())
            .map_err(|error| failed(&error))?
            .with_shallow(Shallow::DepthAtRemote(depth))
            .receive(Discard, interrupt);
        outcome.map(|_| ()).map_err(|error| {
            refusal
                .take()
                .map_or_else(|| failed(&error), SourceError::from)
        })
    }
}

#[cfg(test)]
#[path = "base_fetch_tests.rs"]
mod tests;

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
