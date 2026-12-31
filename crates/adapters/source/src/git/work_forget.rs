//! Removes the references that the fetches of an ended work left in a clone (ADR 0315).
//!
//! Every followed branch leaves a reference below `refs/codeskimr/work/<id>/` (and its objects),
//! and nothing else touches them. When the work has ended they are not needed any more: the
//! states that were read from them are hidden by their own retention. Only the references go: the
//! objects stay in the clone until its own garbage collection removes them. Only that one folder
//! is removed (its own sub folders are plain folders of loose references and are not checked one
//! by one; a link in place of the folder itself is not followed), and a failure is ignored: the
//! next sweep tries again.

use std::fs;
use std::path::Path;

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::error::CodedError;
use codeskimr_domain::{BranchName, GitUrl, WorkId};

use super::GitCache;
use crate::consts::{GIT_DIR_NAME, WORK_FETCH_TARGET};

impl GitCache {
    /// Removes the references of the work `work` from the clone of `branch` at `url`. A project
    /// without a clone has none, so nothing happens.
    ///
    /// # Errors
    /// The code of a cancel if `cancel` is raised while the clone is in use by another call.
    pub fn forget_work_refs(
        &self,
        (url, branch): (&GitUrl, &BranchName),
        work: WorkId,
        cancel: &CancelToken,
    ) -> Result<(), CodedError> {
        let Ok(clone) = self.existing_clone(url, branch) else {
            return Ok(());
        };
        let _turn = super::CloneLock::take_turns(&clone, cancel)?;
        remove_work_refs(&clone, work);
        Ok(())
    }
}

/// Removes the folder of the references of `work` below `clone`, if it is a real folder.
fn remove_work_refs(clone: &Path, work: WorkId) {
    let folder = clone
        .join(GIT_DIR_NAME)
        .join(WORK_FETCH_TARGET)
        .join(work.get().to_string());
    if fs::symlink_metadata(&folder).is_ok_and(|meta| meta.is_dir()) {
        let _ = fs::remove_dir_all(folder);
    }
}

#[cfg(test)]
#[path = "work_forget_tests.rs"]
mod tests;
