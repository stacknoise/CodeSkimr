//! `projects.adopt_repo_file`: takes the `.codeskimr.toml` of the repository of a Git project over
//! into its local project file, once (ADR 0255). The repository file stays ignored; afterwards
//! only the local file counts, and the user edits that.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::RepoFileAdoption;
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_domain::{Permission, ProjectId};
use serde::{Deserialize, Serialize};

use crate::consts::{
    PROJECTS_ADOPT_REPO_FILE, PROJECTS_ADOPT_REPO_FILE_DESCRIPTION, PROJECTS_ADOPT_REPO_FILE_TITLE,
};

/// The input of `projects.adopt_repo_file`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AdoptInput {
    /// Id of the Git project.
    pub project: u64,
}

/// What `projects.adopt_repo_file` reports back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Adopted {
    /// Id of the project whose local project file now holds the text.
    pub project: u64,
}

/// Copies the project file of the repository into the local project file.
pub struct AdoptRepoFile {
    /// What does the copying.
    pub adoption: Arc<dyn RepoFileAdoption>,
}

impl Command for AdoptRepoFile {
    type Input = AdoptInput;
    type Output = Adopted;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(PROJECTS_ADOPT_REPO_FILE),
        title_key: PROJECTS_ADOPT_REPO_FILE_TITLE,
        description_key: PROJECTS_ADOPT_REPO_FILE_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::Manage,
    };

    /// # Errors
    /// `AUTH-401` without the right to manage projects, `PRJ-201` for an unknown project,
    /// `PRJ-112` if there is nothing to take over or a local file exists, `CFG-104` if the local
    /// file cannot be written.
    fn execute(&self, request: Request<'_, Self>) -> Result<Adopted, CodedError> {
        access::require(request.principal, Permission::Manage)?;
        let project = request.input.project;
        self.adoption.adopt(ProjectId::new(project))?;
        Ok(Adopted { project })
    }
}
