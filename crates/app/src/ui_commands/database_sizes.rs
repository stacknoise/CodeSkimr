//! The command `projects.database_sizes`: how much room every table and index of the file of a
//! project takes (ADR 0125), so that one sees what makes a large file large.

use std::sync::Arc;

use codeskimr_application::{
    access,
    error::CodedError,
    ports::{DatabaseSizes, ProjectCatalog, SpaceUse},
    registry::{Command, CommandDescriptor, CommandId, Request},
};
use codeskimr_domain::{Permission, ProjectId};
use serde::{Deserialize, Serialize};

use super::consts::{DATABASE_SIZES, DATABASE_SIZES_DESCRIPTION, DATABASE_SIZES_TITLE};

/// The input of `projects.database_sizes`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DatabaseSizesInput {
    /// Id of the project.
    pub project: u64,
}

/// One table or index of the file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SpaceRow {
    /// Name of the table or index.
    pub name: String,
    /// `table` or `index`.
    pub kind: String,
    /// The table it belongs to.
    pub table: String,
    /// Bytes of its pages.
    pub bytes: u64,
    /// Bytes of its pages that hold no data.
    pub unused_bytes: u64,
    /// Cells of its pages, about its rows or entries.
    pub cells: u64,
}

/// The answer of `projects.database_sizes`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DatabaseSizesOut {
    /// Bytes of one page.
    pub page_bytes: u64,
    /// Bytes of the pages nothing uses.
    pub free_bytes: u64,
    /// Bytes of all tables and indexes together.
    pub used_bytes: u64,
    /// Tables and indexes, the one with the most bytes first.
    pub entries: Vec<SpaceRow>,
}

impl From<SpaceUse> for SpaceRow {
    fn from(space: SpaceUse) -> Self {
        Self {
            name: space.name,
            kind: space.kind,
            table: space.table,
            bytes: space.bytes,
            unused_bytes: space.unused_bytes,
            cells: space.cells,
        }
    }
}

impl From<DatabaseSizes> for DatabaseSizesOut {
    fn from(sizes: DatabaseSizes) -> Self {
        Self {
            page_bytes: sizes.page_bytes,
            free_bytes: sizes.free_bytes,
            used_bytes: sizes.entries.iter().map(|space| space.bytes).sum(),
            entries: sizes.entries.into_iter().map(SpaceRow::from).collect(),
        }
    }
}

/// The answer of `projects.database_sizes` for one project, also what `codeskimr db-sizes` prints.
///
/// # Errors
/// `PRJ-201` for an unknown project, otherwise a coded failure of the `STO` group.
pub(crate) fn database_sizes_answer(
    catalog: &dyn ProjectCatalog,
    project: ProjectId,
) -> Result<DatabaseSizesOut, CodedError> {
    catalog.database_sizes(project).map(DatabaseSizesOut::from)
}

/// Lists the room every table and index of the file of a project takes.
pub struct ProjectsDatabaseSizes {
    pub(super) catalog: Arc<dyn ProjectCatalog>,
}

impl Command for ProjectsDatabaseSizes {
    type Input = DatabaseSizesInput;
    type Output = DatabaseSizesOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(DATABASE_SIZES),
        title_key: DATABASE_SIZES_TITLE,
        description_key: DATABASE_SIZES_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project.
    fn execute(&self, request: Request<'_, Self>) -> Result<DatabaseSizesOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        database_sizes_answer(self.catalog.as_ref(), ProjectId::new(request.input.project))
    }
}
