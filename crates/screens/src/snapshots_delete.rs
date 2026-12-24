//! The command `snapshots.delete`: deletes chosen snapshots of a project (ADR 0272). Only people use
//! it: it is not an MCP tool, so an agent cannot remove the starting point of a feature.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::compare::snapshot_list;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{CodeIndex, ProjectRepository, ReleaseStore, RetentionStore};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Registry, Request};
use codeskimr_application::releases::refuse_releases;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Permission, ProjectId};
use serde::{Deserialize, Serialize};

use crate::consts::{SNAPSHOTS_DELETE, SNAPSHOTS_DELETE_DESCRIPTION, SNAPSHOTS_DELETE_TITLE};

/// The ports that `snapshots.delete` reads and writes.
pub struct SnapshotsDeletePorts {
    /// The projects.
    pub projects: Arc<dyn ProjectRepository>,
    /// The index, to list the kept snapshots.
    pub index: Arc<dyn CodeIndex>,
    /// The names of the releases, which this command never deletes.
    pub releases: Arc<dyn ReleaseStore>,
    /// The store that deletes the snapshots.
    pub store: Arc<dyn RetentionStore>,
}

/// The input of `snapshots.delete`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeleteInput {
    /// Id of the project.
    pub project: u64,
    /// The snapshots to delete.
    pub snapshots: Vec<u64>,
}

/// What `snapshots.delete` did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DeleteOut {
    /// How many snapshots were deleted.
    pub deleted: u32,
}

impl SnapshotsDeletePorts {
    /// Deletes the chosen snapshots; the newest one is refused with `PRJ-120`, a release with
    /// `PRJ-132` (ADR 0290), a snapshot that is not kept with `CMP-201`. Nothing is deleted if one of them is refused.
    fn delete(&self, project: ProjectId, chosen: &[u64]) -> Result<DeleteOut, CodedError> {
        self.projects.project(project)?;
        let kept = snapshot_list(self.index.as_ref(), project)?.snapshots;
        let newest = kept.first().map(|snapshot| snapshot.snapshot);
        if chosen.iter().any(|id| Some(*id) == newest) {
            return Err(CodedError::new(ErrorCode::ProjectNewestSnapshotKept));
        }
        if chosen
            .iter()
            .any(|id| kept.iter().all(|snapshot| snapshot.snapshot != *id))
        {
            return Err(CodedError::new(ErrorCode::SnapshotNotFound));
        }
        refuse_releases(self.releases.as_ref(), project, chosen)?;
        let deleted = self.store.delete_snapshots(project, chosen)?;
        Ok(DeleteOut { deleted })
    }
}

/// Deletes chosen snapshots of a project.
pub struct SnapshotsDelete {
    /// The ports of the command.
    pub ports: Arc<SnapshotsDeletePorts>,
}

impl Command for SnapshotsDelete {
    type Input = DeleteInput;
    type Output = DeleteOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(SNAPSHOTS_DELETE),
        title_key: SNAPSHOTS_DELETE_TITLE,
        description_key: SNAPSHOTS_DELETE_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::Manage,
    };

    /// # Errors
    /// `AUTH-401` without the right to manage, `PRJ-201` for an unknown project, `PRJ-120` for the
    /// newest snapshot, `PRJ-132` for a release, `CMP-201` for a snapshot that is not kept.
    fn execute(&self, request: Request<'_, Self>) -> Result<DeleteOut, CodedError> {
        access::require(request.principal, Permission::Manage)?;
        self.ports.delete(
            ProjectId::new(request.input.project),
            &request.input.snapshots,
        )
    }
}

/// Registers `snapshots.delete` on the one store that is the projects, the index, the releases and the retention.
///
/// # Errors
///
/// A coded error if the registry refuses the command (registered twice).
pub fn register_snapshots_delete<S>(
    registry: &mut Registry,
    store: Arc<S>,
) -> Result<(), CodedError>
where
    S: ProjectRepository + CodeIndex + ReleaseStore + RetentionStore + 'static,
{
    let ports = SnapshotsDeletePorts {
        projects: store.clone(),
        index: store.clone(),
        releases: store.clone(),
        store,
    };
    registry
        .register(SnapshotsDelete {
            ports: Arc::new(ports),
        })
        .map_err(CodedError::caused_by)
}
