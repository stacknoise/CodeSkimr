//! How many scans a project keeps and how many last scans it lists (ADR 0133, ADR 0155).

use codeskimr_domain::ProjectId;

use crate::error::CodedError;

/// Reads and writes the number of scans one project keeps (adapter: `codeskimr_storage`). A
/// project without its own number keeps what `snapshots.retention_count` says; the value is stored
/// as the user chose it and checked against the limit by the caller.
pub trait RetentionStore: Send + Sync {
    /// The number the project chose, `None` if it uses the default.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn project_retention(&self, project: ProjectId) -> Result<Option<u32>, CodedError>;

    /// Stores the number of `project`, or forgets it (`None`) so that the default applies. Nothing
    /// is deleted: the next scan prunes.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn store_retention(&self, project: ProjectId, count: Option<u32>) -> Result<(), CodedError>;

    /// The number of last scans the project chose for its list "Last scans", `None` if it uses
    /// `scans.recent_count` (ADR 0155).
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn project_recent_scans(&self, project: ProjectId) -> Result<Option<u32>, CodedError>;

    /// Stores the number of last scans of `project`, or forgets it (`None`) so that the default
    /// applies. The log shrinks with the next scan.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn store_recent_scans(&self, project: ProjectId, count: Option<u32>) -> Result<(), CodedError>;

    /// Hides the chosen snapshots of `project`, never its newest one, and starts the deletion of
    /// their rows; returns how many it hid. The caller has checked that the snapshots exist
    /// (ADR 0272).
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn delete_snapshots(&self, project: ProjectId, snapshots: &[u64]) -> Result<u32, CodedError>;
}
