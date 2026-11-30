//! The command `projects.compact`: shrinks the database file of a project by writing it anew
//! without its free pages (ADR 0133).

use std::path::Path;
use std::sync::Arc;

use codeskimr_application::{
    access,
    error::CodedError,
    ports::{Compaction, ProjectCatalog},
    registry::{Command, CommandDescriptor, CommandId, Request},
};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Permission, ProjectId};
use serde::{Deserialize, Serialize};

use super::consts::{COMPACT, COMPACT_DESCRIPTION, COMPACT_TITLE};

/// The input of `projects.compact`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompactInput {
    /// Id of the project.
    pub project: u64,
}

/// What `projects.compact` reports back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CompactOut {
    /// Id of the project.
    pub project: u64,
    /// Bytes of the file before (without its log).
    pub before_bytes: u64,
    /// Bytes of the file after (without its log).
    pub after_bytes: u64,
}

/// The free bytes of the disk that holds the file of `project`, from the data of the catalog.
fn available_bytes(catalog: &dyn ProjectCatalog, project: ProjectId) -> Result<u64, CodedError> {
    let overviews = catalog.overviews()?;
    let info = overviews
        .iter()
        .find(|overview| overview.project.id == project)
        .and_then(|overview| overview.database.as_ref())
        .ok_or_else(|| CodedError::new(ErrorCode::ProjectNotFound))?;
    let folder = Path::new(&info.path)
        .parent()
        .ok_or_else(|| CodedError::new(ErrorCode::DatabaseFailed))?;
    fs4::available_space(folder).map_err(|_| CodedError::new(ErrorCode::DatabaseFailed))
}

/// Shrinks the file of a project, also what `codeskimr compact` runs.
///
/// # Errors
/// `PRJ-201` for an unknown project, `STO-502` if the disk has not the room (the file is
/// unchanged), `STO-302` if the file is in use, otherwise a coded failure of the `STO` group.
pub(crate) fn compact_answer(
    catalog: &dyn ProjectCatalog,
    project: ProjectId,
) -> Result<CompactOut, CodedError> {
    let available = available_bytes(catalog, project)?;
    let Compaction {
        before_bytes,
        after_bytes,
    } = catalog.compact(project, available)?;
    Ok(CompactOut {
        project: project.get(),
        before_bytes,
        after_bytes,
    })
}

/// Shrinks the database file of a project.
pub struct ProjectsCompact {
    pub(super) catalog: Arc<dyn ProjectCatalog>,
}

impl Command for ProjectsCompact {
    type Input = CompactInput;
    type Output = CompactOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(COMPACT),
        title_key: COMPACT_TITLE,
        description_key: COMPACT_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::Manage,
    };

    /// # Errors
    /// `AUTH-401` without the right to manage, otherwise as [`compact_answer`].
    fn execute(&self, request: Request<'_, Self>) -> Result<CompactOut, CodedError> {
        access::require(request.principal, Permission::Manage)?;
        compact_answer(self.catalog.as_ref(), ProjectId::new(request.input.project))
    }
}
