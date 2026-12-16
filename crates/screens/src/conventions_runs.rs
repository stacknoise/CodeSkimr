//! One convention check per project at a time (`PRJ-304`, ADR 0116).

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, PoisonError};

use codeskimr_application::error::CodedError;
use codeskimr_codes::ErrorCode;

/// The projects with a running check; a second check of the same project is refused (`PRJ-304`),
/// so a double click or a second tab cannot start several full analyses of one folder.
#[derive(Debug, Default)]
pub struct Runs {
    projects: Arc<Mutex<BTreeSet<u64>>>,
}

/// Marks a project as being checked until it is dropped.
#[derive(Debug)]
pub struct RunGuard {
    projects: Arc<Mutex<BTreeSet<u64>>>,
    project: u64,
}

impl Runs {
    /// Marks `project` as being checked.
    ///
    /// # Errors
    /// `PRJ-304` if a check of the project is running already.
    pub fn begin(&self, project: u64) -> Result<RunGuard, CodedError> {
        let fresh = self
            .projects
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(project);
        if !fresh {
            return Err(CodedError::new(ErrorCode::CheckInProgress));
        }
        Ok(RunGuard {
            projects: Arc::clone(&self.projects),
            project,
        })
    }
}

impl Drop for RunGuard {
    fn drop(&mut self) {
        self.projects
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&self.project);
    }
}
