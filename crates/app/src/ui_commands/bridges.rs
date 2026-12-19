//! The command `bridges.show`: the bridge rules of a project and what they link in its newest scan
//! (ADR 0126). It is also the answer of `codeskimr bridges`, so the screen and the console agree.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::bridge_report::{bridge_report, rules_report};
use codeskimr_application::bridges::BridgeLinks;
use codeskimr_application::config::PROJECT_CONFIG_FILE;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{CodeIndex, ProjectRepository};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_domain::{Permission, Project, ProjectId};
use serde::Deserialize;

use super::consts::{BRIDGES_SHOW, BRIDGES_SHOW_DESCRIPTION, BRIDGES_SHOW_TITLE};
use super::explorer::ExplorerPorts;
pub use crate::bridges_main_out::{BridgesOut, BridgesShown, MainBridgesOut};
use crate::project_file::{read_project_file, version_of};
use crate::project_roots::ProjectRoots;

/// The input of `bridges.show`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShowInput {
    /// Id of the project.
    pub project: u64,
}

/// The answer of `bridges.show` for one project, also what `codeskimr bridges` prints.
///
/// # Errors
/// `PRJ-201` for an unknown project, `CFG-101` / `CFG-102` if the project file cannot be read or
/// holds an invalid value, `CFG-114` for a rule of a main project that names no sub project of it,
/// otherwise a coded failure of the `STO` group.
pub(crate) fn bridges_answer(
    ports: (&dyn ProjectRepository, &dyn CodeIndex, &dyn BridgeLinks),
    project: ProjectId,
) -> Result<BridgesShown, CodedError> {
    let found = ports.0.project(project)?;
    Ok(match ports.2.main_report(&found)? {
        Some(report) => BridgesShown::Main(MainBridgesOut {
            main: true,
            file_version: String::new(),
            report,
        }),
        None => BridgesShown::Own(own_answer(ports, &found)?),
    })
}

fn own_answer(
    (_, index, bridges): (&dyn ProjectRepository, &dyn CodeIndex, &dyn BridgeLinks),
    found: &Project,
) -> Result<BridgesOut, CodedError> {
    let project = found.id;
    let Some(snapshot) = index.latest_snapshot(project)? else {
        return Ok(BridgesOut {
            scanned: false,
            file_version: String::new(),
            report: rules_report(&bridges.rules(found)?),
        });
    };
    let view = bridges.view(found, snapshot.id)?;
    Ok(BridgesOut {
        scanned: true,
        file_version: String::new(),
        report: bridge_report(&view, index, snapshot.id)?,
    })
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
