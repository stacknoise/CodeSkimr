//! What agents may write into the layers and rules of a project (ADR 0188): the files that the
//! MCP tool `edit_architecture` writes through, and the two commands of the setting. The setting
//! can only be changed by the UI.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use codeskimr_application::architecture_edit::ArchitectureEdits;
use codeskimr_application::config::PROJECT_CONFIG_FILE;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{FileText, ProjectFileText, ProjectRepository};
use codeskimr_application::registry::Request;
use codeskimr_application::registry::{Command, CommandDescriptor, UiProof};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{ArchitectureWrite, Permission, ProjectId, ProjectSource};
use codeskimr_storage::SqliteStore;
use serde::{Deserialize, Serialize};

use super::annotation_wire::label;
use super::consts::{
    ARCHITECTURE_SCHEMA, ARCHITECTURE_SETTINGS_GET, ARCHITECTURE_SETTINGS_GET_DESCRIPTION,
    ARCHITECTURE_SETTINGS_GET_TITLE, ARCHITECTURE_SETTINGS_SET,
    ARCHITECTURE_SETTINGS_SET_DESCRIPTION, ARCHITECTURE_SETTINGS_SET_TITLE,
};
use super::instructions::{ProjectInput, descriptor};
use super::layers::update_project_file;
use crate::project_file::{read_project_file, require_version, version_of};

/// The project files of the folder projects, for the writing of layers and rules by agents.
pub(crate) struct ProjectFiles {
    projects: Arc<dyn ProjectRepository>,
}

impl ProjectFiles {
    pub(crate) fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    fn path(&self, project: ProjectId) -> Result<PathBuf, CodedError> {
        let project = self.projects.project(project)?;
        let ProjectSource::Folder(folder) = &project.source else {
            return Err(CodedError::new(ErrorCode::ProjectSourceInvalid));
        };
        Ok(Path::new(folder.as_str()).join(PROJECT_CONFIG_FILE))
    }
}

impl ProjectFileText for ProjectFiles {
    fn read(&self, project: ProjectId) -> Result<FileText, CodedError> {
        let text = read_project_file(&self.path(project)?)?;
        Ok(FileText {
            version: version_of(&text),
            text,
        })
    }

    fn replace(&self, project: ProjectId, expected: &str, text: &str) -> Result<(), CodedError> {
        update_project_file(&self.path(project)?, |old| {
            require_version(old, Some(expected))?;
            Ok((text.to_owned(), ()))
        })
    }
}

/// What the commands of the setting work through.
pub struct ArchitecturePorts {
    pub(super) edits: Arc<ArchitectureEdits>,
    pub(super) projects: Arc<dyn ProjectRepository>,
}

impl ArchitecturePorts {
    /// The ports over the catalog, which knows the projects and keeps the setting.
    pub(crate) fn over(store: &Arc<SqliteStore>) -> Arc<Self> {
        Arc::new(Self {
            edits: crate::architecture_service::architecture_edits(store),
            projects: store.clone(),
        })
    }

    fn project(&self, id: u64) -> Result<ProjectId, CodedError> {
        let id = ProjectId::new(id);
        self.projects.project(id)?;
        Ok(id)
    }
}

/// The answer of the commands of the setting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SettingsOut {
    /// The version of this answer.
    pub schema: u32,
    /// What agents may write now: `off`, `strengthen` or `full`.
    pub agent_write: &'static str,
    /// The values the setting takes.
    pub values: Vec<&'static str>,
}

fn settings_out(value: ArchitectureWrite) -> SettingsOut {
    SettingsOut {
        schema: ARCHITECTURE_SCHEMA,
        agent_write: value.label(),
        values: ArchitectureWrite::ALL
            .iter()
            .map(|one| one.label())
            .collect(),
    }
}

/// Shows the setting `architecture.agent_write` of a project.
pub struct ArchitectureSettingsGet {
    pub(super) ports: Arc<ArchitecturePorts>,
}

impl Command for ArchitectureSettingsGet {
    type Input = ProjectInput;
    type Output = SettingsOut;

    const DESCRIPTOR: CommandDescriptor = descriptor(
        ARCHITECTURE_SETTINGS_GET,
        (
            ARCHITECTURE_SETTINGS_GET_TITLE,
            ARCHITECTURE_SETTINGS_GET_DESCRIPTION,
        ),
        Permission::Read,
    );
    const TOKEN_REQUIRED: bool = true;

    fn execute(&self, request: Request<'_, Self>) -> Result<SettingsOut, CodedError> {
        let project = self.ports.project(request.input.project)?;
        Ok(settings_out(self.ports.edits.mode(project)?))
    }
}

/// The input of `architecture.settings_set`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SettingsSetInput {
    /// Id of the project.
    pub project: u64,
    /// `off`, `strengthen` or `full`.
    pub agent_write: String,
}

/// Sets the setting `architecture.agent_write` of a project.
pub struct ArchitectureSettingsSet {
    pub(super) ports: Arc<ArchitecturePorts>,
}

impl Command for ArchitectureSettingsSet {
    type Input = SettingsSetInput;
    type Output = SettingsOut;

    const DESCRIPTOR: CommandDescriptor = descriptor(
        ARCHITECTURE_SETTINGS_SET,
        (
            ARCHITECTURE_SETTINGS_SET_TITLE,
            ARCHITECTURE_SETTINGS_SET_DESCRIPTION,
        ),
        Permission::Manage,
    );
    const UI_PROOF: UiProof = UiProof::Required;

    fn execute(&self, request: Request<'_, Self>) -> Result<SettingsOut, CodedError> {
        let input = request.input;
        let project = self.ports.project(input.project)?;
        let value: ArchitectureWrite = label(&input.agent_write)?;
        self.ports.edits.set_mode(project, value)?;
        Ok(settings_out(value))
    }
}
