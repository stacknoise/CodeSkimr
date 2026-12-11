//! The project and the newest snapshot of it, which many commands of the pages start from.

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Project, ProjectId, SnapshotId};

use crate::error::CodedError;
use crate::ports::{CodeIndex, ProjectRepository};

/// The project and the id of its newest snapshot; `ProjectNotScanned` if there is none.
///
/// # Errors
/// The error of a port, or `ProjectNotScanned`.
pub fn current_snapshot(
    projects: &dyn ProjectRepository,
    index: &dyn CodeIndex,
    id: ProjectId,
) -> Result<(Project, SnapshotId), CodedError> {
    let project = projects.project(id)?;
    let snapshot = index
        .latest_snapshot(id)?
        .ok_or_else(|| CodedError::new(ErrorCode::ProjectNotScanned))?
        .id;
    Ok((project, snapshot))
}
