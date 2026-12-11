//! What agents may write into the layers and rules of a project (ADR 0188): the files that the
//! MCP tool `edit_architecture` writes through, and the two commands of the setting. The setting
//! can only be changed by the UI.

use std::sync::Arc;

use codeskimr_application::architecture_edit::ArchitectureEdits;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{FileText, ProjectFileText, ProjectRepository};
use codeskimr_application::registry::Request;
use codeskimr_application::registry::{Command, CommandDescriptor, UiProof};
use codeskimr_domain::{ArchitectureWrite, Permission, ProjectId};
use codeskimr_storage::SqliteStore;
use serde::{Deserialize, Serialize};

use super::annotation_wire::label;
use super::consts::{
    ARCHITECTURE_SCHEMA, ARCHITECTURE_SETTINGS_GET, ARCHITECTURE_SETTINGS_GET_DESCRIPTION,
    ARCHITECTURE_SETTINGS_GET_TITLE, ARCHITECTURE_SETTINGS_SET,
    ARCHITECTURE_SETTINGS_SET_DESCRIPTION, ARCHITECTURE_SETTINGS_SET_TITLE,
};
use super::instructions::descriptor;
use super::layers::update_project_file;
use super::unused_keep::project_file_of;
use crate::project_file::{read_project_file, require_version, version_of};

/// The project files of the folder projects, for the writing of layers and rules by agents.
pub(crate) struct ProjectFiles {
    projects: Arc<dyn ProjectRepository>,
}

impl ProjectFiles {
    pub(crate) fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }
}

impl ProjectFileText for ProjectFiles {
    fn read(&self, project: ProjectId) -> Result<FileText, CodedError> {
        let text = read_project_file(&project_file_of(self.projects.as_ref(), project)?)?;
        Ok(FileText {
            version: version_of(&text),
            text,
        })
    }

    fn replace(&self, project: ProjectId, expected: &str, text: &str) -> Result<(), CodedError> {
        update_project_file(&project_file_of(self.projects.as_ref(), project)?, |old| {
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
pub struct ArchitectureSettingOut {
    /// The version of this answer.
    pub schema: u32,
    /// What agents may write now: `off`, `strengthen` or `full`.
    pub agent_write: &'static str,
    /// The values the setting takes.
    pub values: Vec<&'static str>,
}

/// The input of `architecture.settings_get`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct ArchitectureProject {
    /// Id of the project.
    pub project: u64,
}

/// The input of `architecture.settings_set`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ArchitectureSettingIn {
    /// Id of the project.
    pub project: u64,
    /// `off`, `strengthen` or `full`.
    pub agent_write: String,
}

impl ArchitecturePorts {
    fn shown(&self, project: u64) -> Result<ArchitectureSettingOut, CodedError> {
        let value = self.edits.mode(self.project(project)?)?;
        Ok(setting_out(value))
    }

    fn changed(&self, input: &ArchitectureSettingIn) -> Result<ArchitectureSettingOut, CodedError> {
        let value: ArchitectureWrite = label(&input.agent_write)?;
        self.edits.set_mode(self.project(input.project)?, value)?;
        Ok(setting_out(value))
    }
}

fn setting_out(value: ArchitectureWrite) -> ArchitectureSettingOut {
    let values = ArchitectureWrite::ALL.iter().map(|one| one.label());
    ArchitectureSettingOut {
        schema: ARCHITECTURE_SCHEMA,
        agent_write: value.label(),
        values: values.collect(),
    }
}

/// The descriptor of a command of the setting; the titles belong to the id.
const fn setting_descriptor(
    (id, title, description): (&'static str, &'static str, &'static str),
    permission: Permission,
) -> CommandDescriptor {
    descriptor(id, (title, description), permission)
}

/// Shows the setting `architecture.agent_write` of a project.
pub struct ArchitectureSettingsGet {
    pub(super) ports: Arc<ArchitecturePorts>,
}

impl Command for ArchitectureSettingsGet {
    type Input = ArchitectureProject;
    type Output = ArchitectureSettingOut;
    const TOKEN_REQUIRED: bool = true;
    const DESCRIPTOR: CommandDescriptor = setting_descriptor(
        (
            ARCHITECTURE_SETTINGS_GET,
            ARCHITECTURE_SETTINGS_GET_TITLE,
            ARCHITECTURE_SETTINGS_GET_DESCRIPTION,
        ),
        Permission::Read,
    );

    fn execute(&self, request: Request<'_, Self>) -> Result<Self::Output, CodedError> {
        self.ports.shown(request.input.project)
    }
}

/// Sets the setting `architecture.agent_write` of a project; only the UI can.
pub struct ArchitectureSettingsSet {
    pub(super) ports: Arc<ArchitecturePorts>,
}

impl Command for ArchitectureSettingsSet {
    type Input = ArchitectureSettingIn;
    type Output = ArchitectureSettingOut;
    const UI_PROOF: UiProof = UiProof::Required;
    const DESCRIPTOR: CommandDescriptor = setting_descriptor(
        (
            ARCHITECTURE_SETTINGS_SET,
            ARCHITECTURE_SETTINGS_SET_TITLE,
            ARCHITECTURE_SETTINGS_SET_DESCRIPTION,
        ),
        Permission::Manage,
    );

    fn execute(&self, request: Request<'_, Self>) -> Result<Self::Output, CodedError> {
        self.ports.changed(&request.input)
    }
}
