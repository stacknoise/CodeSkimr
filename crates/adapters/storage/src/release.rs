//! The names of releases: the `ReleaseStore` port (ADR 0290).

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::ReleaseStore;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{ProjectId, Release, ReleaseName, ReleaseNote, SnapshotId};
use rusqlite::{Connection, OptionalExtension, params};

use crate::codec::{Cols, column_int, id_from};
use crate::error::{StorageError, StorageResult};
use crate::headers::{snapshot_columns, snapshot_of};
use crate::projects::load_project;
use crate::sql;
use crate::store::ProjectDb;

/// Fails with `CMP-201` unless `snapshot` is a kept snapshot of `project`.
fn require_kept(conn: &Connection, project: i64, snapshot: i64) -> StorageResult<()> {
    let kept: i64 = conn.query_row(sql::SNAPSHOT_KEPT, params![snapshot, project], |row| {
        row.get(0)
    })?;
    if kept == 0 {
        return Err(StorageError::ReleaseRule(ErrorCode::SnapshotNotFound));
    }
    Ok(())
}

/// Writes the name and the note of a snapshot, or takes them off for `None`.
fn set_release(
    conn: &Connection,
    snapshot: i64,
    release: Option<(&ReleaseName, Option<&ReleaseNote>)>,
) -> StorageResult<()> {
    let name = release.map(|(name, _)| name.as_str());
    let note = release.and_then(|(_, note)| note).map(ReleaseNote::as_str);
    conn.execute(sql::SNAPSHOT_RELEASE_SET, params![name, note, snapshot])?;
    Ok(())
}

/// One row of [`sql::RELEASES`] as a release.
fn release_of(row: &rusqlite::Row<'_>) -> rusqlite::Result<ReleaseRow> {
    let cols = Cols::new(row);
    let columns = snapshot_columns(&cols)?;
    Ok((
        columns,
        cols.take::<String>()?,
        cols.take::<Option<String>>()?,
    ))
}

type ReleaseRow = (crate::headers::SnapshotColumns, String, Option<String>);

fn release_from(project: ProjectId, row: ReleaseRow) -> StorageResult<Release> {
    let (columns, name, note) = row;
    Ok(Release {
        snapshot: snapshot_of(project, columns)?,
        name: ReleaseName::new(name)?,
        note: note.map(ReleaseNote::new).transpose()?,
    })
}

impl ReleaseStore for ProjectDb {
    fn name_snapshot(
        &self,
        project: ProjectId,
        snapshot: SnapshotId,
        name: &ReleaseName,
        note: Option<&ReleaseNote>,
    ) -> Result<(), CodedError> {
        self.write(|tx| {
            load_project(tx, project)?;
            let (project_row, snapshot_row) =
                (column_int(project.get())?, column_int(snapshot.get())?);
            require_kept(tx, project_row, snapshot_row)?;
            let taken: i64 = tx.query_row(
                sql::RELEASE_NAME_TAKEN,
                params![project_row, name.as_str(), snapshot_row],
                |row| row.get(0),
            )?;
            if taken > 0 {
                return Err(StorageError::ReleaseRule(ErrorCode::ReleaseNameTaken));
            }
            set_release(tx, snapshot_row, Some((name, note)))
        })
        .map_err(CodedError::from)
    }

    fn clear_release(&self, project: ProjectId, snapshot: SnapshotId) -> Result<(), CodedError> {
        self.write(|tx| {
            load_project(tx, project)?;
            let snapshot_row = column_int(snapshot.get())?;
            require_kept(tx, column_int(project.get())?, snapshot_row)?;
            set_release(tx, snapshot_row, None)
        })
        .map_err(CodedError::from)
    }

    fn releases(&self, project: ProjectId) -> Result<Vec<Release>, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            let mut statement = conn.prepare_cached(sql::RELEASES)?;
            let rows = statement
                .query_map(params![column_int(project.get())?], release_of)?
                .collect::<Result<Vec<_>, _>>()?;
            rows.into_iter()
                .map(|row| release_from(project, row))
                .collect()
        })
        .map_err(CodedError::from)
    }

    fn release_snapshot(
        &self,
        project: ProjectId,
        name: &ReleaseName,
    ) -> Result<Option<SnapshotId>, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            let id: Option<i64> = conn
                .query_row(
                    sql::RELEASE_SNAPSHOT,
                    params![column_int(project.get())?, name.as_str()],
                    |row| row.get(0),
                )
                .optional()?;
            id.map(|id| Ok(SnapshotId::new(id_from(id)?))).transpose()
        })
        .map_err(CodedError::from)
    }
}
