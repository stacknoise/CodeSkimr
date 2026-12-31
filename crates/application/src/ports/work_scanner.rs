//! The scan of the tree of a fetched branch tip (ADR 0315; adapter: the composition root).

use codeskimr_domain::{ProjectId, SnapshotId};

use crate::cancel::CancelToken;
use crate::error::CodedError;

/// Scans the tree of a commit that the clone of a project holds.
pub trait WorkScanner: Send + Sync {
    /// Scans the tree of `commit` (hex) like the base of a comparison: stored apart from the
    /// history, with no alert, no trend point and no level 2 (ADR 0305, ADR 0315). Level 2 never
    /// runs here without isolation, and there is no silent fallback to it.
    ///
    /// # Errors
    /// `CMP-406` if the scans of the hour are used up, `CMP-405` for a source without a Git
    /// history or a tree that cannot be written, otherwise the code of the failed stage.
    fn scan_commit(
        &self,
        project: ProjectId,
        commit: &str,
        cancel: &CancelToken,
    ) -> Result<SnapshotId, CodedError>;
}
