//! The command `snapshots.list`: the snapshots of a project that are kept (ADR 0155). It is the
//! second list of the tab "Scan"; the command line (`codeskimr snapshots`) and the MCP tool
//! (`list_snapshots`) give the same answer through the same use case.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::compare::{SnapshotListAnswer, snapshot_list};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{CodeIndex, ProjectRepository};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_domain::{Permission, ProjectId};

use super::consts::{SNAPSHOTS_LIST, SNAPSHOTS_LIST_DESCRIPTION, SNAPSHOTS_LIST_TITLE};
use super::scans::ListInput;

/// What the command reads.
pub struct SnapshotListPorts {
    pub(super) projects: Arc<dyn ProjectRepository>,
    pub(super) index: Arc<dyn CodeIndex>,
}

/// Lists the kept snapshots of a project, newest first.
pub struct SnapshotsList {
    pub(super) ports: Arc<SnapshotListPorts>,
}

impl Command for SnapshotsList {
    type Input = ListInput;
    type Output = SnapshotListAnswer;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(SNAPSHOTS_LIST),
        title_key: SNAPSHOTS_LIST_TITLE,
        description_key: SNAPSHOTS_LIST_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<SnapshotListAnswer, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let project = ProjectId::new(request.input.project);
        self.ports.projects.project(project)?;
        snapshot_list(self.ports.index.as_ref(), project)
    }
}
