//! The command that removes a project from the app again.
//!
//! It deletes what the app stored about the project: scans, layers, the level 2 confirmation, tool
//! reports and annotations. It never touches the files of a folder project and never the stored
//! logins, which other projects may use. The clone of a Git project lies in the app's own data
//! folder, named by the app after the address and branch, so it is removed with the project. A
//! clone that cannot be deleted (a program holds a file in it) does not undo the removal; the
//! answer names its folder, so the screen can ask the user to delete it by hand.

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{ProjectRemoval, ProjectRepository, ScanLocks};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_domain::{Permission, ProjectId, ProjectSource};
use codeskimr_source::GitCache;
use serde::{Deserialize, Serialize};

use super::Context;
use super::consts::{PROJECTS_REMOVE, REMOVE_DESCRIPTION, REMOVE_TITLE};

/// The input of `projects.remove`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct RemoveInput {
    /// Id of the project.
    pub project: u64,
}

/// What `projects.remove` reports back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Removed {
    /// Id of the project that is gone.
    pub project: u64,
    /// The folder of the clone of a Git project that could not be deleted and is still there;
    /// left out when nothing is left behind.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left_behind: Option<String>,
}

/// Removes a project and everything stored about it.
pub struct RemoveProject {
    pub(super) projects: Arc<dyn ProjectRepository>,
    pub(super) removal: Arc<dyn ProjectRemoval>,
    pub(super) locks: Arc<dyn ScanLocks>,
    pub(super) context: Arc<Context>,
}

impl Command for RemoveProject {
    type Input = RemoveInput;
    type Output = Removed;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(PROJECTS_REMOVE),
        title_key: REMOVE_TITLE,
        description_key: REMOVE_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::RegisterProject,
    };

    /// # Errors
    /// `AUTH-401` without the right to register projects, `PRJ-201` for an unknown project,
    /// `PRJ-302` while a scan of the project runs (a level 2 run is part of a scan), otherwise the
    /// failure of the store; nothing is deleted then.
    fn execute(&self, request: Request<'_, Self>) -> Result<Removed, CodedError> {
        let id = ProjectId::new(request.input.project);
        let project = self.projects.project_for_removal(id)?;
        // The scan lock is held until the project is gone, so no scan can start in between.
        let _scanning = self.context.running.start(id)?;
        let _locked = self.locks.try_lock(id)?;
        let _removing = self.context.running.mark_removing(id);
        self.removal.remove_project(id)?;
        let left_behind = self.forget_clone(id, &project.source);
        Ok(Removed {
            project: id.get(),
            left_behind,
        })
    }
}

impl RemoveProject {
    /// Deletes the clone of a Git project and returns its folder if it is still there. The
    /// project is gone already, so a clone that cannot be deleted is logged and reported in the
    /// answer, not turned into a failure of the removal.
    fn forget_clone(&self, id: ProjectId, source: &ProjectSource) -> Option<String> {
        let ProjectSource::Git { url, branch, .. } = source else {
            return None;
        };
        let cache = GitCache::new(self.context.locations.git_cache());
        let error = cache.remove_checkout(url, branch).err()?;
        tracing::warn!(project = id.get(), kind = ?error.kind());
        Some(
            cache
                .checkout_dir(url, branch)
                .to_string_lossy()
                .into_owned(),
        )
    }
}
