//! The command that removes a project from the app again: what the app stored about it, never the
//! files of a folder project and never the stored logins. The clone of a Git project goes with its
//! last project. The work is in `project_removal`.

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::ScanLocks;
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_domain::{Permission, ProjectId};
use codeskimr_storage::SqliteStore;
use serde::{Deserialize, Serialize};

use super::Context;
use super::consts::{PROJECTS_REMOVE, REMOVE_DESCRIPTION, REMOVE_TITLE};
use crate::project_removal::{Remover, SubProjects};

/// The input of `projects.remove`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct RemoveInput {
    /// Id of the project.
    pub project: u64,
    /// What happens to the sub projects of a main project; needed for a main project.
    #[serde(default)]
    pub subs: Option<SubProjects>,
}

/// What `projects.remove` reports back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Removed {
    /// Id of the project that is gone.
    pub project: u64,
    /// The clone of a Git project that could not be deleted; left out when none stays.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left_behind: Option<String>,
}

/// Removes a project and everything stored about it.
pub struct RemoveProject {
    pub(super) store: Arc<SqliteStore>,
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
    /// `PRJ-113` for a main project without the choice what happens to its sub projects,
    /// `PRJ-302` while a scan of a project runs (a level 2 run is part of a scan); nothing is
    /// deleted for these. A store failure midway keeps what was deleted before it.
    fn execute(&self, request: Request<'_, Self>) -> Result<Removed, CodedError> {
        let id = ProjectId::new(request.input.project);
        let remover = Remover {
            projects: &*self.store,
            removal: &*self.store,
            groups: &*self.store,
            locks: &*self.locks,
            running: &self.context.running,
            locations: &self.context.locations,
        };
        let left_behind = remover.remove(id, request.input.subs)?;
        Ok(Removed {
            project: id.get(),
            left_behind,
        })
    }
}
