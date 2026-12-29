//! Deleting the snapshots that the retention gave up, after the commit of the scan (ADR 0179).
//!
//! A scan only hides them (`expired`); this sweep deletes their rows in short writes of a slice of
//! files each, so other writers get in between and the scan does not wait for minutes. A sweep that
//! the end of the program interrupts is finished by the next one: the rows that are gone are not
//! looked for again.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use codeskimr_application::error::CodedError;
use codeskimr_domain::ProjectId;
use rusqlite::params;

use crate::codec::column_int;
use crate::consts::{LOG_SNAPSHOT_SWEPT, SWEEP_SLICE_FILES};
use crate::error::StorageResult;
use crate::snapshots::{delete_shared_rows, expire_base, expire_chosen};
use crate::sql;
use crate::store::ProjectDb;

impl ProjectDb {
    /// Deletes the snapshots of `project` that the retention hid, oldest first. It looks at `stop`
    /// between two writes and ends early when it is set. Returns whether none is left.
    ///
    /// # Errors
    /// A coded failure of the `STO` group; what was deleted stays deleted.
    pub fn sweep_expired(&self, project: ProjectId, stop: &AtomicBool) -> Result<bool, CodedError> {
        self.sweep(column_int(project.get())?, stop)
            .map_err(CodedError::from)
    }

    /// Hides the chosen snapshots of `project`, never its newest one, and returns how many it hid.
    /// `sweep_expired` deletes their rows afterwards (ADR 0272).
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    pub fn expire_snapshots(&self, project: ProjectId, ids: &[u64]) -> Result<usize, CodedError> {
        let rows = ids
            .iter()
            .map(|id| column_int(*id))
            .collect::<StorageResult<Vec<_>>>()?;
        let project = column_int(project.get())?;
        self.write(|tx| expire_chosen(tx, project, &rows))
            .map_err(CodedError::from)
    }

    /// Hides all but the newest `keep` base snapshots of `project` (ADR 0305). The history is not
    /// touched; `sweep_expired` deletes their rows afterwards.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    pub fn expire_base_snapshots(&self, project: ProjectId, keep: u32) -> Result<(), CodedError> {
        let project = column_int(project.get())?;
        self.write(|tx| expire_base(tx, project, keep))
            .map_err(CodedError::from)
    }

    /// Hides every base snapshot of `project` (ADR 0305) and returns how many it hid; the history
    /// is not touched. `sweep_expired` deletes their rows afterwards.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    pub fn expire_all_base_snapshots(&self, project: ProjectId) -> Result<u32, CodedError> {
        let project = column_int(project.get())?;
        self.write(|tx| {
            let hidden = tx.execute(sql::BASE_SNAPSHOTS_EXPIRE, params![project, 0])?;
            tx.execute(sql::SCAN_LOG_OF_EXPIRED_DELETE, params![project])?;
            Ok(u32::try_from(hidden).unwrap_or(u32::MAX))
        })
        .map_err(CodedError::from)
    }

    fn sweep(&self, project: i64, stop: &AtomicBool) -> StorageResult<bool> {
        loop {
            let oldest: Option<i64> = self.read(|conn| {
                Ok(
                    conn.query_row(sql::SNAPSHOT_EXPIRED_OLDEST, params![project], |row| {
                        row.get(0)
                    })?,
                )
            })?;
            let Some(snapshot) = oldest else {
                return Ok(true);
            };
            if !self.sweep_snapshot(snapshot, stop)? {
                return Ok(false);
            }
        }
    }

    /// Deletes one hidden snapshot; `false` if `stop` ended it before it was done.
    fn sweep_snapshot(&self, snapshot: i64, stop: &AtomicBool) -> StorageResult<bool> {
        let started = Instant::now();
        let mut after = i64::MIN;
        loop {
            if stop.load(Ordering::SeqCst) {
                return Ok(false);
            }
            let ids = self.read(|conn| {
                let mut statement = conn.prepare_cached(sql::FILE_IDS_AFTER)?;
                let rows = statement
                    .query_map(params![snapshot, after, SWEEP_SLICE_FILES], |row| {
                        row.get::<_, i64>(0)
                    })?;
                Ok(rows.collect::<Result<Vec<_>, _>>()?)
            })?;
            let (Some(first), Some(last)) = (ids.first().copied(), ids.last().copied()) else {
                break;
            };
            self.write(|tx| delete_shared_rows(tx, snapshot, first, last))?;
            after = last;
        }
        self.write(|tx| {
            for delete in sql::SNAPSHOT_CONTENT_DELETE {
                tx.prepare_cached(delete)?.execute(params![snapshot])?;
            }
            tx.execute(sql::SNAPSHOT_PRUNE, params![snapshot])?;
            Ok(())
        })?;
        let elapsed_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        tracing::info!(event = LOG_SNAPSHOT_SWEPT, snapshot, elapsed_ms);
        Ok(true)
    }
}
