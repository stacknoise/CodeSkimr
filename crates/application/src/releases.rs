//! Releases: snapshots with a name that are kept and protected (ADR 0290). Naming, taking the name
//! off, listing, the name that a Git tag suggests and the deletion of a release.

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{ProjectId, Release, ReleaseName, ReleaseNote, SnapshotId};
use serde::Serialize;

use crate::compare::snapshot_list;
use crate::consts::COMPARE_SCHEMA;
use crate::error::CodedError;
use crate::ports::{CodeIndex, ReleaseStore, RetentionStore};

/// A release as the screens and the console show it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReleaseOut {
    /// The snapshot that is the release; it can be compared like any snapshot.
    pub snapshot: u64,
    /// The name, unique within the project.
    pub name: String,
    /// The note, if the release has one.
    pub note: Option<String>,
    /// When the scan that wrote the snapshot ended, in seconds since the epoch.
    pub created: i64,
    /// The commit of that scan, if the source is a Git repository.
    pub commit: Option<String>,
    /// `full` or `incremental`: how the snapshot was scanned.
    pub mode: &'static str,
    /// Number of files of the snapshot.
    pub files: u32,
    /// Number of symbols of the snapshot.
    pub symbols: u32,
}

/// The releases of a project, newest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReleaseListAnswer {
    /// Version of this format.
    pub schema: u32,
    /// The releases.
    pub releases: Vec<ReleaseOut>,
}

impl From<&Release> for ReleaseOut {
    fn from(release: &Release) -> Self {
        let snapshot = &release.snapshot;
        Self {
            snapshot: snapshot.id.get(),
            name: release.name.to_string(),
            note: release.note.as_ref().map(ToString::to_string),
            created: snapshot.created.0,
            commit: snapshot.commit.as_ref().map(ToString::to_string),
            mode: snapshot.mode.label(),
            files: snapshot.stats.files,
            symbols: snapshot.stats.symbols,
        }
    }
}

/// Gives a snapshot a name and an optional note; an empty note is no note.
///
/// # Errors
/// `PRJ-130` for a name or a note that is empty, too long or not on one line, `PRJ-131` if another
/// snapshot has the name, `CMP-201` if the snapshot is not kept, `PRJ-201` for an unknown project.
pub fn name_snapshot(
    store: &dyn ReleaseStore,
    project: ProjectId,
    snapshot: u64,
    (name, note): (&str, Option<&str>),
) -> Result<(), CodedError> {
    let invalid = |_| CodedError::new(ErrorCode::ReleaseNameInvalid);
    let name = ReleaseName::new(name).map_err(invalid)?;
    let note = note
        .filter(|text| !text.trim().is_empty())
        .map(ReleaseNote::new)
        .transpose()
        .map_err(invalid)?;
    store.name_snapshot(project, SnapshotId::new(snapshot), &name, note.as_ref())
}

/// Takes the name off a snapshot: it is an ordinary snapshot again and can be deleted like one.
///
/// # Errors
/// `CMP-201` if the snapshot is not kept, `PRJ-201` for an unknown project.
pub fn clear_release(
    store: &dyn ReleaseStore,
    project: ProjectId,
    snapshot: u64,
) -> Result<(), CodedError> {
    store.clear_release(project, SnapshotId::new(snapshot))
}

/// The releases of a project, newest first.
///
/// # Errors
/// `PRJ-201` for an unknown project, otherwise a coded failure of the `STO` group.
pub fn release_list(
    store: &dyn ReleaseStore,
    project: ProjectId,
) -> Result<ReleaseListAnswer, CodedError> {
    Ok(ReleaseListAnswer {
        schema: COMPARE_SCHEMA,
        releases: store
            .releases(project)?
            .iter()
            .map(ReleaseOut::from)
            .collect(),
    })
}

/// Refuses a deletion of snapshots through the snapshot path if one of them is a release: a
/// release is deleted in the list of releases only (`release_delete`).
///
/// # Errors
/// `PRJ-132` if one of the `chosen` snapshots is a release.
pub fn refuse_releases(
    store: &dyn ReleaseStore,
    project: ProjectId,
    chosen: &[u64],
) -> Result<(), CodedError> {
    let releases = store.releases(project)?;
    if releases
        .iter()
        .any(|release| chosen.contains(&release.snapshot.id.get()))
    {
        return Err(CodedError::new(ErrorCode::ReleaseNotDeletableAsSnapshot));
    }
    Ok(())
}

/// The ports that the deletion of a release uses.
pub struct ReleaseDeletion<'a> {
    /// Where the names are kept.
    pub releases: &'a dyn ReleaseStore,
    /// The index, to find the newest snapshot.
    pub index: &'a dyn CodeIndex,
    /// The store that deletes the snapshots.
    pub retention: &'a dyn RetentionStore,
}

impl ReleaseDeletion<'_> {
    /// Deletes a release. `typed` is the name that the user wrote to confirm.
    ///
    /// # Errors
    /// `CMP-201` if the snapshot is not a release of the project, `PRJ-133` if `typed` is not its
    /// name, `PRJ-120` for the newest snapshot, `PRJ-201` for an unknown project.
    pub fn delete(&self, project: ProjectId, snapshot: u64, typed: &str) -> Result<(), CodedError> {
        let releases = self.releases.releases(project)?;
        let release = releases
            .iter()
            .find(|release| release.snapshot.id.get() == snapshot)
            .ok_or_else(|| CodedError::new(ErrorCode::SnapshotNotFound))?;
        if typed.trim() != release.name.as_str() {
            return Err(CodedError::new(ErrorCode::ReleaseNameNotConfirmed));
        }
        let newest = snapshot_list(self.index, project)?
            .snapshots
            .first()
            .map(|newest| newest.snapshot);
        if newest == Some(snapshot) {
            return Err(CodedError::new(ErrorCode::ProjectNewestSnapshotKept));
        }
        self.retention.delete_snapshots(project, &[snapshot])?;
        Ok(())
    }
}

/// The name that Git suggests for a release made of `snapshot`: the tag that pointed at the commit
/// of the scan, else the tag of the newest earlier scan. `None` without any tag (a folder, or a
/// repository that has no tag yet). It is only a suggestion; the user writes the name.
///
/// # Errors
/// A coded failure of the `STO` group, from the port that reads the scan log.
pub fn suggest_name(
    index: &dyn CodeIndex,
    project: ProjectId,
    snapshot: u64,
) -> Result<Option<String>, CodedError> {
    let history = index.scan_history(project)?;
    let Some(own) = history.iter().find(|row| row.snapshot.get() == snapshot) else {
        return Ok(None);
    };
    Ok(history
        .iter()
        .filter(|row| !row.base_scan && row.created <= own.created)
        .find_map(|row| row.refs.tag.as_ref().map(ToString::to_string)))
}
