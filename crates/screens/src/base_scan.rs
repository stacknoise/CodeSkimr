//! The commands that scan the base of a comparison and delete the base scans (ADR 0305, package 4).
//!
//! The scan itself is done by the adapter behind [`BaseScans`]: it queues the scan with the other
//! scans, so the stop button and the progress work as for any scan, and joins a request for a
//! state that is being scanned already to that scan. The name is checked here by
//! [`BaseRequest::parse`] before anything is looked up.

use std::sync::Arc;

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::compare::{BaseKind, BaseRequest};
use codeskimr_application::{
    access,
    error::CodedError,
    registry::{Command, CommandDescriptor, CommandId, Request},
};
use codeskimr_domain::{Permission, ProjectId};
use serde::{Deserialize, Serialize};

use crate::consts::{
    SNAPSHOTS_DELETE_BASE, SNAPSHOTS_DELETE_BASE_DESCRIPTION, SNAPSHOTS_DELETE_BASE_TITLE,
    SNAPSHOTS_SCAN_BASE, SNAPSHOTS_SCAN_BASE_DESCRIPTION, SNAPSHOTS_SCAN_BASE_TITLE,
};
use crate::ports::{BaseScanned, BaseScans};

/// The input of `snapshots.scan_base`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScanBaseInput {
    /// Id of the project.
    pub project: u64,
    /// What `name` names: `tag`, `commit` or `branch`.
    pub kind: BaseKind,
    /// The tag, the branch or the commit (7 to 40 hexadecimal characters).
    pub name: String,
}

/// Scans a tag, a branch or a commit as the base of a comparison.
pub struct SnapshotsScanBase {
    pub(super) scans: Arc<dyn BaseScans>,
}

impl Command for SnapshotsScanBase {
    type Input = ScanBaseInput;
    type Output = BaseScanned;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(SNAPSHOTS_SCAN_BASE),
        title_key: SNAPSHOTS_SCAN_BASE_TITLE,
        description_key: SNAPSHOTS_SCAN_BASE_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::Scan,
    };

    /// # Errors
    /// `AUTH-401` without the right to scan, `API-101` for a name that breaks the rules of a
    /// reference name, `PRJ-201` for an unknown project, otherwise the code of the failed scan
    /// (`CMP-403` to `CMP-407` for the base itself).
    fn execute(&self, request: Request<'_, Self>) -> Result<BaseScanned, CodedError> {
        access::require(request.principal, Permission::Scan)?;
        let base = BaseRequest::parse(request.input.kind, &request.input.name)?;
        let project = ProjectId::new(request.input.project);
        self.scans
            .scan(*request.principal, project, &base, &CancelToken::new())
    }
}

/// The input of `snapshots.delete_base`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeleteBaseInput {
    /// Id of the project.
    pub project: u64,
}

/// What `snapshots.delete_base` deleted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct BaseDeleted {
    /// How many base scans were there.
    pub deleted: u32,
}

/// Deletes the base scans of a project.
pub struct SnapshotsDeleteBase {
    pub(super) scans: Arc<dyn BaseScans>,
}

impl Command for SnapshotsDeleteBase {
    type Input = DeleteBaseInput;
    type Output = BaseDeleted;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(SNAPSHOTS_DELETE_BASE),
        title_key: SNAPSHOTS_DELETE_BASE_TITLE,
        description_key: SNAPSHOTS_DELETE_BASE_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::Scan,
    };

    /// # Errors
    /// `AUTH-401` without the right to scan, `PRJ-201` for an unknown project.
    fn execute(&self, request: Request<'_, Self>) -> Result<BaseDeleted, CodedError> {
        access::require(request.principal, Permission::Scan)?;
        let deleted = self.scans.delete(ProjectId::new(request.input.project))?;
        Ok(BaseDeleted { deleted })
    }
}

/// Registers the two commands over `scans`.
///
/// # Errors
/// A coded error if the registry refuses a command.
pub fn register_base_scan(
    registry: &mut codeskimr_application::registry::Registry,
    scans: &Arc<dyn BaseScans>,
) -> Result<(), CodedError> {
    registry
        .register(SnapshotsScanBase {
            scans: Arc::clone(scans),
        })
        .map_err(CodedError::caused_by)?;
    registry
        .register(SnapshotsDeleteBase {
            scans: Arc::clone(scans),
        })
        .map_err(CodedError::caused_by)
}
