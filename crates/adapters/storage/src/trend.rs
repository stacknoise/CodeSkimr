//! The key figures of every scan, kept apart from the snapshots (ADR 0189).
//!
//! A snapshot may be hidden and deleted by the retention (ADR 0179); the row of figures in
//! `trend_points` stays, so a later trend view has the history of the project from the first scan
//! on. Only numbers are stored. `file_trend` keeps the same for single files (ADR 0194): a row
//! whenever the content hash of a path differs from the one before.

use codeskimr_application::conventions::{ConventionFigures, ConventionStore};
use codeskimr_application::drift::{DriftFigures, DriftHistory, DriftPoint, DriftStore};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{Confirmation, FindingPlace, NewFindings};
use std::collections::HashSet;

use codeskimr_domain::{CommitHash, ProjectId, SnapshotId};
use rusqlite::{Connection, OptionalExtension, ToSql, params, params_from_iter};

use crate::codec::{Cols, column_int, small};
use crate::consts::PROGRAM_VERSION;
use crate::error::StorageResult;
use crate::projects::load_project;
use crate::sql;
use crate::store::ProjectDb;

/// Stores the figures of the snapshot a scan has just written, inside the write of that scan.
pub(crate) fn record_written(conn: &Connection, snapshot: SnapshotId) -> StorageResult<()> {
    conn.prepare_cached(sql::TREND_POINT_INSERT)?
        .execute(params![column_int(snapshot.get())?, PROGRAM_VERSION])?;
    conn.prepare_cached(sql::FILE_TREND_INSERT)?
        .execute(params![column_int(snapshot.get())?])?;
    Ok(())
}

/// Counts the symbols and references of the points of `project` again from the totals of their
/// snapshots, after level 2 changed those (the point of a scan is written before level 2 runs, so
/// the list of snapshots and the trend would show two numbers for one state).
pub(crate) fn refresh_sizes(conn: &Connection, project: ProjectId) -> StorageResult<()> {
    conn.prepare_cached(sql::TREND_POINT_SIZES)?
        .execute(params![column_int(project.get())?])?;
    Ok(())
}

/// Stores a point for a scan that found nothing changed: the figures of the confirmed snapshot at
/// the time of this scan. A snapshot without a point (written before ADR 0189) gets none.
pub(crate) fn record_confirmed(conn: &Connection, scan: &Confirmation) -> StorageResult<()> {
    conn.prepare_cached(sql::TREND_POINT_CONFIRM)?
        .execute(params![
            column_int(scan.snapshot.get())?,
            scan.at.0,
            scan.commit.as_ref().map(CommitHash::as_str),
            scan.mode.label(),
        ])?;
    Ok(())
}

/// The digest of the rules that the newest point of `snapshot` was judged with.
pub(crate) fn stored_digest(
    conn: &Connection,
    snapshot: SnapshotId,
) -> StorageResult<Option<String>> {
    let digest = conn
        .prepare_cached(sql::DRIFT_DIGEST)?
        .query_row(params![column_int(snapshot.get())?], |row| {
            row.get::<_, Option<String>>(0)
        })
        .optional()?;
    Ok(digest.flatten())
}

/// Writes `figures` into the newest point of `snapshot` with the statement `sql`, which takes the
/// snapshot first and the figures after it.
fn write_figures(
    conn: &Connection,
    sql: &str,
    snapshot: SnapshotId,
    figures: &[&dyn ToSql],
) -> StorageResult<()> {
    let snapshot = column_int(snapshot.get())?;
    let all = std::iter::once(&snapshot as &dyn ToSql).chain(figures.iter().copied());
    conn.prepare_cached(sql)?.execute(params_from_iter(all))?;
    Ok(())
}

/// Writes the drift figures into the newest point of `snapshot` (ADR 0219).
pub(crate) fn record_drift(
    conn: &Connection,
    snapshot: SnapshotId,
    figures: &DriftFigures,
) -> StorageResult<()> {
    write_figures(
        conn,
        sql::DRIFT_RECORD,
        snapshot,
        &[
            &figures.layer_violations_new,
            &figures.layer_violations_old,
            &figures.module_cycles,
            &figures.rules_digest,
        ],
    )
}

impl ConventionStore for ProjectDb {
    fn record_conventions(
        &self,
        snapshot: SnapshotId,
        figures: &ConventionFigures,
    ) -> Result<(), CodedError> {
        let counts: &[&dyn ToSql] = &[
            &figures.new,
            &figures.held,
            &figures.errors,
            &figures.warnings,
        ];
        self.write(|tx| {
            write_figures(tx, sql::CONVENTION_RECORD, snapshot, counts)?;
            write_places(tx, snapshot, &figures.places)
        })
        .map_err(CodedError::from)
    }

    fn has_figures(&self, snapshot: SnapshotId) -> Result<bool, CodedError> {
        self.read(|conn| {
            let checked: i64 = conn
                .prepare_cached(sql::CONVENTION_CHECKED_COUNT)?
                .query_row(params![column_int(snapshot.get())?], |row| row.get(0))?;
            Ok(checked > 0)
        })
        .map_err(CodedError::from)
    }
}

/// Replaces the places of the findings of `snapshot` and notes that the snapshot was checked.
fn write_places(
    conn: &Connection,
    snapshot: SnapshotId,
    places: &[FindingPlace],
) -> StorageResult<()> {
    let id = column_int(snapshot.get())?;
    conn.prepare_cached(sql::CONVENTION_PLACES_DELETE)?
        .execute(params![id])?;
    let mut insert = conn.prepare_cached(sql::CONVENTION_PLACE_INSERT)?;
    for place in places {
        insert.execute(params![id, place.path, place.name])?;
    }
    conn.prepare_cached(sql::CONVENTION_CHECKED_INSERT)?
        .execute(params![id])?;
    Ok(())
}

impl NewFindings for ProjectDb {
    fn places(&self, snapshot: SnapshotId) -> Result<Option<HashSet<FindingPlace>>, CodedError> {
        self.read(|conn| {
            let id = column_int(snapshot.get())?;
            let checked: i64 = conn
                .prepare_cached(sql::CONVENTION_CHECKED_COUNT)?
                .query_row(params![id], |row| row.get(0))?;
            if checked == 0 {
                return Ok(None);
            }
            let places = conn
                .prepare_cached(sql::CONVENTION_PLACES)?
                .query_map(params![id], |row| {
                    Ok(FindingPlace {
                        path: row.get(0)?,
                        name: row.get(1)?,
                    })
                })?
                .collect::<Result<HashSet<_>, _>>()?;
            Ok(Some(places))
        })
        .map_err(CodedError::from)
    }
}

impl DriftStore for ProjectDb {
    fn stored_digest(&self, snapshot: SnapshotId) -> Result<Option<String>, CodedError> {
        self.read(|conn| crate::trend::stored_digest(conn, snapshot))
            .map_err(CodedError::from)
    }

    fn record_drift(&self, snapshot: SnapshotId, figures: &DriftFigures) -> Result<(), CodedError> {
        self.write(|tx| crate::trend::record_drift(tx, snapshot, figures))
            .map_err(CodedError::from)
    }
}

impl DriftHistory for ProjectDb {
    fn drift_points(&self, project: ProjectId) -> Result<Vec<DriftPoint>, CodedError> {
        self.read(|conn| {
            load_project(conn, project)?;
            let points = conn
                .prepare_cached(sql::DRIFT_POINTS)?
                .query_map(params![column_int(project.get())?], |row| {
                    let cols = Cols::new(row);
                    Ok(DriftPoint {
                        created: cols.take()?,
                        program_version: cols.take()?,
                        layer_violations_new: cols.take::<Option<i64>>()?.map(small),
                        layer_violations_old: cols.take::<Option<i64>>()?.map(small),
                        module_cycles: cols.take::<Option<i64>>()?.map(small),
                        ce_sum: small(cols.take()?),
                        rules_digest: cols.take()?,
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?;
            Ok(points)
        })
        .map_err(CodedError::from)
    }
}
