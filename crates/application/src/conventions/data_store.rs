//! The port that keeps the check data of the files (ADR 0303).

use std::collections::HashMap;

use codeskimr_domain::{ContentHash, ProjectId, RelativePath};

use super::file_data::FileCheckData;
use crate::error::CodedError;

/// A file with the hash of the content the data was made of.
pub type HashedFile = (RelativePath, ContentHash);

/// The data of a file for the rows of the store.
pub type DataRow = (RelativePath, ContentHash, FileCheckData);

/// Keeps the check data of files by path, content hash and the key of the analysis. The key holds
/// what the data depends on besides the content: the version of the program and the settings the
/// analysis reads. Data of another key is never returned.
pub trait CheckDataStore: Send + Sync {
    /// The data of those of `files` that have a row with `key`. A file without a row, or with a
    /// row that cannot be read, is missing from the answer, and the caller analyses it.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn load_check_data(
        &self,
        project: ProjectId,
        key: &str,
        files: &[HashedFile],
    ) -> Result<HashMap<RelativePath, FileCheckData>, CodedError>;

    /// Stores `rows` under `key`; a row that exists is replaced.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn save_check_data(
        &self,
        project: ProjectId,
        key: &str,
        rows: &[DataRow],
    ) -> Result<(), CodedError>;

    /// Deletes the rows that do not have `key` and the rows of a path and content that no stored
    /// snapshot holds any more. Returns how many rows were deleted. The caller runs it after the
    /// sweep of expired snapshots (ADR 0179), never inside the write of a scan: the unused rows
    /// are found by a pass over the files of all stored snapshots.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn sweep_check_data(&self, project: ProjectId, key: &str) -> Result<u64, CodedError>;
}
