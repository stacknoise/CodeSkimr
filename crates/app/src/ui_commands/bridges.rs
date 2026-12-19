//! The command `bridges.show`: the bridge rules of a project and what they link in its newest scan
//! (ADR 0126). It is also the answer of `codeskimr bridges`, so the screen and the console agree.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::config::PROJECT_CONFIG_FILE;
use codeskimr_application::error::CodedError;
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_domain::{Permission, Project, ProjectId};
use serde::Deserialize;

use super::consts::{BRIDGES_SHOW, BRIDGES_SHOW_DESCRIPTION, BRIDGES_SHOW_TITLE};
use super::explorer::ExplorerPorts;
pub(crate) use crate::bridges_main_out::bridges_answer;
pub use crate::bridges_main_out::{BridgesOut, BridgesShown};
use crate::project_file::{read_project_file, version_of};
use crate::project_roots::ProjectRoots;

/// The input of `bridges.show`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShowInput {
    /// Id of the project.
    pub project: u64,
}

/// The version of the project file of a project.
fn file_version(project: &Project, roots: &ProjectRoots) -> Result<String, CodedError> {
    Ok(version_of(&read_project_file(
        &roots.file_dir(project).join(PROJECT_CONFIG_FILE),
    )?))
}

/// Shows the bridge rules of a project and what they link.
pub struct BridgesShow {
    pub(super) ports: Arc<ExplorerPorts>,
}

impl Command for BridgesShow {
    type Input = ShowInput;
    type Output = BridgesShown;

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
    fn execute(&self, request: Request<'_, Self>) -> Result<BridgesShown, CodedError> {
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
        let version = file_version(&self.ports.projects.project(project)?, &self.ports.roots)?;
        match &mut shown {
            BridgesShown::Main(out) => out.file_version = version,
            BridgesShown::Own(out) => out.file_version = version,
        }
        Ok(shown)
    }
}
