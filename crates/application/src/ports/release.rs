//! The names of releases: snapshots that are kept and protected (ADR 0290).

use codeskimr_domain::{ProjectId, Release, ReleaseName, ReleaseNote, SnapshotId};

use crate::error::CodedError;

/// Reads and writes the names of the snapshots of one project (adapter: `codeskimr_storage`). A
/// release is an ordinary snapshot that has a name; nothing is copied.
pub trait ReleaseStore: Send + Sync {
    /// Gives a snapshot a name and a note, or replaces both when it has them already.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, `CMP-201` if the snapshot is not one of its kept
    /// snapshots, `PRJ-131` if another snapshot of the project has the name, otherwise a coded
    /// failure of the `STO` group.
    fn name_snapshot(
        &self,
        project: ProjectId,
        snapshot: SnapshotId,
        name: &ReleaseName,
        note: Option<&ReleaseNote>,
    ) -> Result<(), CodedError>;

    /// Takes the name and the note off a snapshot, which is then an ordinary snapshot again. A
    /// snapshot without a name stays as it is.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, `CMP-201` if the snapshot is not one of its kept
    /// snapshots, otherwise a coded failure of the `STO` group.
    fn clear_release(&self, project: ProjectId, snapshot: SnapshotId) -> Result<(), CodedError>;

    /// The releases of a project, newest first.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn releases(&self, project: ProjectId) -> Result<Vec<Release>, CodedError>;

    /// The snapshot that has this name, if there is one.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn release_snapshot(
        &self,
        project: ProjectId,
        name: &ReleaseName,
    ) -> Result<Option<SnapshotId>, CodedError>;
}
