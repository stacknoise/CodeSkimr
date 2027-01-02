//! The fork point of a followed branch: the commit where it left the branch of the project (ADR 0315).
//!
//! It is the merge base of the tip of the work and of the project branch, both read from the clone.
//! The clone of the project is shallow, so the two histories often do not meet; then the tip of the
//! project branch is taken, which is what the branch left from when the project branch has not
//! moved since, and an approximation otherwise (the view says so). Nothing is fetched and nothing
//! is written; a failure of any step gives no fork point.

use std::path::Path;

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::ForkPoint;
use codeskimr_domain::{BranchName, CommitHash, GitUrl, WorkId};

use super::GitCache;
use crate::consts::{
    BASE_FETCH_CONFIG_OVERRIDES, REMOTE_REF_PREFIX, WORK_FETCH_TARGET, WORK_TARGET_SEPARATOR,
};

impl GitCache {
    /// The fork point of the branch `name` of the work `work`, for the clone of `branch` at `url`;
    /// `None` if the clone, one of the two references or a commit is missing.
    ///
    /// # Errors
    /// The code of a cancel if `cancel` is raised while the clone is in use by another call.
    pub fn work_fork_point(
        &self,
        (url, branch): (&GitUrl, &BranchName),
        (work, name): (WorkId, &str),
        cancel: &CancelToken,
    ) -> Result<Option<ForkPoint>, CodedError> {
        let Ok(clone) = self.existing_clone(url, branch) else {
            return Ok(None);
        };
        let _turn = super::CloneLock::take_turns(&clone, cancel)?;
        let tip = [
            WORK_FETCH_TARGET,
            &work.get().to_string(),
            WORK_TARGET_SEPARATOR,
            name,
        ]
        .concat();
        let project = [REMOTE_REF_PREFIX, branch.as_str()].concat();
        Ok(fork_point(&clone, &tip, &project))
    }
}

/// The merge base of the references `tip` and `project` of the repository at `clone`, or the commit
/// of `project` if they have none in common or the merge base cannot be computed (a missing commit of
/// the shallow history is the usual cause); only the second case is marked as an approximation.
fn fork_point(clone: &Path, tip: &str, project: &str) -> Option<ForkPoint> {
    let options = gix::open::Options::default().config_overrides(BASE_FETCH_CONFIG_OVERRIDES);
    let repo = gix::open_opts(clone, options).ok()?;
    let id_of = |name: &str| {
        repo.find_reference(name)
            .ok()
            .map(|found| found.id().detach())
    };
    let (tip, project) = (id_of(tip)?, id_of(project)?);
    let base = repo.merge_base(tip, project).ok().flatten();
    let found = base.map_or(project, gix::Id::detach);
    Some(ForkPoint {
        commit: CommitHash::new(found.to_hex().to_string()).ok()?,
        approximate: base.is_none(),
    })
}

#[cfg(test)]
#[path = "work_fork_tests.rs"]
mod tests;
