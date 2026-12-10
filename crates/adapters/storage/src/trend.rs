//! The key figures of every scan, kept apart from the snapshots (ADR 0189).
//!
//! A snapshot may be hidden and deleted by the retention (ADR 0179); the row of figures in
//! `trend_points` stays, so a later trend view has the history of the project from the first scan
//! on. Only numbers are stored. `file_trend` keeps the same for single files (ADR 0194): a row
//! whenever the content hash of a path differs from the one before.

use codeskimr_application::ports::Confirmation;
use codeskimr_domain::{CommitHash, SnapshotId};
use rusqlite::{Connection, params};

use crate::codec::column_int;
use crate::consts::PROGRAM_VERSION;
use crate::error::StorageResult;
use crate::sql;

/// Stores the figures of the snapshot a scan has just written, inside the write of that scan.
pub(crate) fn record_written(conn: &Connection, snapshot: SnapshotId) -> StorageResult<()> {
    conn.prepare_cached(sql::TREND_POINT_INSERT)?
        .execute(params![column_int(snapshot.get())?, PROGRAM_VERSION])?;
    conn.prepare_cached(sql::FILE_TREND_INSERT)?
        .execute(params![column_int(snapshot.get())?])?;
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
