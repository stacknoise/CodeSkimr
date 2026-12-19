//! Removes a project, and a main project together with what happens to its sub projects (ADR
//! 0256). The command `projects.remove` only reads its input and calls this.

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{ProjectGroups, ProjectRemoval, ProjectRepository, ScanLocks};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::ProjectId;
use serde::Deserialize;

use crate::locations::Locations;
use crate::project_roots::{ProjectRoots, remove_unused_clone};
use crate::running::RunningScans;

/// What happens to the sub projects when their main project is removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubProjects {
    /// They are removed too, each as if it had been removed alone.
    Remove,
    /// They stay as projects without a main project; a Git sub project keeps its folder of the
    /// clone, which stays as long as one project uses it.
    Keep,
}

/// What the removal of a project needs.
pub(crate) struct Remover<'a> {
    /// The projects.
    pub(crate) projects: &'a dyn ProjectRepository,
    /// Deletes what is stored about a project.
    pub(crate) removal: &'a dyn ProjectRemoval,
    /// The sub projects of a main project.
    pub(crate) groups: &'a dyn ProjectGroups,
    /// The lock that a scan of a project holds.
    pub(crate) locks: &'a dyn ScanLocks,
    /// The scans that run.
    pub(crate) running: &'a RunningScans,
    /// The folders of the program.
    pub(crate) locations: &'a Locations,
}

impl Remover<'_> {
    /// Removes `id`, and with `SubProjects::Remove` its sub projects first. Every project is held
    /// against a scan before the first one is deleted, so a scan that runs stops the whole call.
    /// Returns the folder of a clone that stays because it could not be deleted.
    ///
    /// # Errors
    /// `PRJ-201` for an unknown project, `PRJ-113` for a main project without a choice, `PRJ-302`
    /// while a scan of one of the projects runs; nothing is deleted for these. Otherwise the
    /// failure of the store, which can come in the middle of the deletion: what was deleted
    /// before stays deleted (sub projects first), the rest stays, and the failure is `PRJ-305`
    /// when at least one project was deleted before it.
    pub(crate) fn remove(
        &self,
        id: ProjectId,
        subs: Option<SubProjects>,
    ) -> Result<Option<String>, CodedError> {
        self.projects.project_for_removal(id)?;
        let below: Vec<ProjectId> = self
            .groups
            .sub_projects(id)?
            .into_iter()
            .map(|(sub, _)| sub)
            .collect();
        let doomed = match (below.is_empty(), subs) {
            (true, _) | (false, Some(SubProjects::Keep)) => Vec::new(),
            (false, Some(SubProjects::Remove)) => below,
            (false, None) => return Err(CodedError::new(ErrorCode::SubProjectsChoiceMissing)),
        };
        let targets: Vec<ProjectId> = doomed.into_iter().chain([id]).collect();
        let mut held = Vec::new();
        for target in &targets {
            let scanning = self.running.start(*target)?;
            let locked = self.locks.try_lock(*target)?;
            held.push((scanning, locked, self.running.mark_removing(*target)));
        }
        self.delete_all(targets)
    }

    /// Deletes the held projects in order, the main project last. A failure after the first
    /// project is gone is `PRJ-305`, so the caller knows that some projects remain; the person
    /// sees which in the list of projects.
    fn delete_all(&self, targets: Vec<ProjectId>) -> Result<Option<String>, CodedError> {
        let mut left_behind = None;
        for (done, target) in targets.into_iter().enumerate() {
            left_behind = self
                .delete(target)
                .map_err(|error| partial(done, error))?;
        }
        Ok(left_behind)
    }

    /// Deletes one project that is held already.
    fn delete(&self, id: ProjectId) -> Result<Option<String>, CodedError> {
        let project = self.projects.project_for_removal(id)?;
        self.removal.remove_project(id)?;
        ProjectRoots::new(self.locations).forget_files(&project);
        remove_unused_clone(self.removal, self.locations, &project.source)
    }
}

/// The failure of the deletion of a project after `done` others were deleted: the failure itself
/// for the first one, `PRJ-305` after that.
fn partial(done: usize, error: CodedError) -> CodedError {
    if done == 0 {
        error
    } else {
        CodedError::new(ErrorCode::ProjectsNotAllRemoved)
    }
}
