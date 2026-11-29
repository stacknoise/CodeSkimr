//! The command `bridges.show`: the bridge rules of a project and what they link in its newest scan
//! (ADR 0126). It is also the answer of `codeskimr bridges`, so the screen and the console agree.

use std::path::Path;
use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::bridge_report::{BridgeReport, bridge_report, rules_report};
use codeskimr_application::bridges::BridgeLinks;
use codeskimr_application::config::PROJECT_CONFIG_FILE;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{CodeIndex, ProjectRepository};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_domain::{Permission, Project, ProjectId, ProjectSource};
use serde::{Deserialize, Serialize};

use super::consts::{BRIDGES_SHOW, BRIDGES_SHOW_DESCRIPTION, BRIDGES_SHOW_TITLE};
use super::explorer::ExplorerPorts;
use crate::project_file::{read_project_file, version_of};

/// The input of `bridges.show`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShowInput {
    /// Id of the project.
    pub project: u64,
}

/// The answer of `bridges.show`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BridgesOut {
    /// Whether the project has a scan; before the first one the rules are listed with no links.
    pub scanned: bool,
    /// The version of the project file as `bridges.show` read it, for `bridges.set` to refuse a
    /// file that changed meanwhile; empty for a Git project and in the answer of the console.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub file_version: String,
    /// The rules with their links.
    #[serde(flatten)]
    pub report: BridgeReport,
}

/// The answer of `bridges.show` for one project, also what `codeskimr bridges` prints.
///
/// # Errors
/// `PRJ-201` for an unknown project, `CFG-101` / `CFG-102` if the project file cannot be read or
/// holds an invalid value, otherwise a coded failure of the `STO` group.
pub(crate) fn bridges_answer(
    (projects, index, bridges): (&dyn ProjectRepository, &dyn CodeIndex, &dyn BridgeLinks),
    project: ProjectId,
) -> Result<BridgesOut, CodedError> {
    let found = projects.project(project)?;
    let Some(snapshot) = index.latest_snapshot(project)? else {
        return Ok(BridgesOut {
            scanned: false,
            file_version: String::new(),
            report: rules_report(&bridges.rules(&found)?),
        });
    };
    let view = bridges.view(&found, snapshot.id)?;
    Ok(BridgesOut {
        scanned: true,
        file_version: String::new(),
        report: bridge_report(&view, index, snapshot.id)?,
    })
}

/// The version of the project file of a folder project; a Git project has none.
fn file_version(project: &Project) -> Result<String, CodedError> {
    match &project.source {
        ProjectSource::Folder(folder) => Ok(version_of(&read_project_file(
            &Path::new(folder.as_str()).join(PROJECT_CONFIG_FILE),
        )?)),
        ProjectSource::Git { .. } => Ok(String::new()),
    }
}

/// Shows the bridge rules of a project and what they link.
pub struct BridgesShow {
    pub(super) ports: Arc<ExplorerPorts>,
}

impl Command for BridgesShow {
    type Input = ShowInput;
    type Output = BridgesOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(BRIDGES_SHOW),
        title_key: BRIDGES_SHOW_TITLE,
        description_key: BRIDGES_SHOW_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project, `CFG-101` /
    /// `CFG-102` if the project file cannot be read or holds an invalid value.
    fn execute(&self, request: Request<'_, Self>) -> Result<BridgesOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let project = ProjectId::new(request.input.project);
        let mut shown = bridges_answer(
            (
                self.ports.projects.as_ref(),
                self.ports.index.as_ref(),
                self.ports.bridges.as_ref(),
            ),
            project,
        )?;
        shown.file_version = file_version(&self.ports.projects.project(project)?)?;
        Ok(shown)
    }
}
