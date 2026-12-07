//! The files of the newest snapshot with their size and complexity, for the code map (ADR 0195;
//! adapter: `codeskimr_storage`).

use codeskimr_domain::ProjectId;

use crate::error::CodedError;

/// One file of the code map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapFile {
    /// The path of the file in the project.
    pub path: String,
    /// The id of the language pack of the file.
    pub language: String,
    /// Lines of the file.
    pub loc: u32,
    /// The highest cyclomatic complexity of its callables, 0 without any.
    pub complexity: u32,
    /// The first type of the file, which the explorer opens; `None` for a file without a type.
    pub first_type: Option<u64>,
}

/// The files of the code map, the largest first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CodeMapRows {
    /// The id of the newest snapshot; `None` before the first scan.
    pub snapshot: Option<u64>,
    /// The files, at most the limit.
    pub files: Vec<MapFile>,
    /// How many files the snapshot holds.
    pub total: u32,
    /// The lines of the files beyond the limit.
    pub others_loc: u64,
}

/// Reads the files of the newest snapshot for the code map (adapter: `codeskimr_storage`).
pub trait CodeMapRead: Send + Sync {
    /// The largest `limit` files of the newest snapshot; empty before the first scan.
    ///
    /// # Errors
    /// `PRJ-201` for an unknown project, otherwise a coded failure of the `STO` group.
    fn code_map(&self, project: ProjectId, limit: u32) -> Result<CodeMapRows, CodedError>;
}
