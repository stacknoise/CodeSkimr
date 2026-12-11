//! The lock that lets one program at a time scan a project.

use codeskimr_domain::ProjectId;

use crate::error::CodedError;

/// Proof that this program holds the scan lock of one project; the lock is let go when it is
/// dropped. The adapter decides what the lock is (a file lock, so a program that crashes lets go
/// of it too).
pub struct ScanLockGuard {
    _held: Box<dyn Send>,
}

impl ScanLockGuard {
    /// Wraps whatever keeps the lock held for as long as it lives.
    #[must_use]
    pub fn new(held: Box<dyn Send>) -> Self {
        Self { _held: held }
    }
}

/// One scan per project at a time, across all programs that use the same data folder: the app,
/// the terminal and an MCP server all write the file of the project, and two writers at once end
/// with a failure of the database (`STO-601`).
pub trait ScanLocks: Send + Sync {
    /// Takes the lock of `project` without waiting.
    ///
    /// # Errors
    /// `PRJ-302` if a scan of the project holds the lock already, in this program or in another
    /// one; `APP-901` if the lock cannot be taken for another reason.
    fn try_lock(&self, project: ProjectId) -> Result<ScanLockGuard, CodedError>;
}
