//! The job register in the catalog (ADR 0120): the scans of the processes of this installation.

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{JobEnd, JobLimits, JobProgress, JobRegister, JobRow, JobStart};
use codeskimr_application::stage::StageKind;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{JobId, JobStatus, ProjectId, ScanOrigin, SnapshotId};
use rusqlite::{OptionalExtension, Row, params};

use super::SqliteStore;
use super::consts::{
    JOB_ANY_STALE, JOB_BEAT, JOB_CANCEL_REQUESTED, JOB_DELETE_PROJECT, JOB_END, JOB_INSERT,
    JOB_LIST, JOB_MARK_LOST, JOB_PRUNE_AGE, JOB_PRUNE_COUNT, JOB_REQUEST_CANCEL, JOB_WAIT_BEAT,
};
use super::registry::Registry;
use crate::codec::{Cols, column_int, id_from, small_from};
use crate::error::StorageResult;

impl Registry {
    /// Writes a new row, running or waiting for its turn, and forgets the closed rows beyond
    /// `limits`.
    pub(crate) fn job_begin(
        &self,
        start: &JobStart,
        status: JobStatus,
        now_ms: i64,
        limits: &JobLimits,
    ) -> StorageResult<JobId> {
        let (running, waiting) = (JobStatus::Running.label(), JobStatus::Waiting.label());
        let conn = self.conn();
        conn.execute(
            JOB_PRUNE_AGE,
            params![now_ms, limits.keep_ms, running, waiting],
        )?;
        conn.execute(
            JOB_PRUNE_COUNT,
            params![i64::from(limits.keep_count), running, waiting],
        )?;
        conn.execute(
            JOB_INSERT,
            params![
                start.kind.label(),
                column_int(start.project.get())?,
                start.origin.label(),
                start.mode.label(),
                start.owner,
                status.label(),
                now_ms
            ],
        )?;
        Ok(JobId::new(id_from(conn.last_insert_rowid())?))
    }

    /// Writes the progress and the heartbeat of a row.
    pub(crate) fn job_beat(
        &self,
        id: JobId,
        progress: &JobProgress,
        now_ms: i64,
    ) -> StorageResult<()> {
        self.conn().execute(
            JOB_BEAT,
            params![
                column_int(id.get())?,
                progress.stage.map(StageKind::label),
                progress.done,
                progress.total,
                column_int(progress.stage_elapsed_ms)?,
                now_ms,
                JobStatus::Running.label(),
                JobStatus::Lost.label(),
                JobStatus::Waiting.label()
            ],
        )?;
        Ok(())
    }

    /// Writes the heartbeat of a row that waits for its turn.
    pub(crate) fn job_wait_beat(&self, id: JobId, now_ms: i64) -> StorageResult<()> {
        self.conn().execute(
            JOB_WAIT_BEAT,
            params![column_int(id.get())?, now_ms, JobStatus::Waiting.label()],
        )?;
        Ok(())
    }

    /// Closes a row.
    pub(crate) fn job_end(&self, id: JobId, end: &JobEnd, now_ms: i64) -> StorageResult<()> {
        self.conn().execute(
            JOB_END,
            params![
                column_int(id.get())?,
                end.status.label(),
                end.code.map(ErrorCode::id),
                end.snapshot
                    .map(|snapshot| column_int(snapshot.get()))
                    .transpose()?,
                now_ms
            ],
        )?;
        Ok(())
    }

    /// Closes the rows that are running or waiting and stale as lost.
    fn mark_stale_lost(&self, now_ms: i64, limits: &JobLimits) -> StorageResult<()> {
        let conn = self.conn();
        let stale: bool = conn.query_row(
            JOB_ANY_STALE,
            params![
                now_ms,
                limits.stale_ms,
                JobStatus::Running.label(),
                JobStatus::Waiting.label()
            ],
            |row| row.get(0),
        )?;
        if stale {
            conn.execute(
                JOB_MARK_LOST,
                params![
                    now_ms,
                    limits.stale_ms,
                    JobStatus::Lost.label(),
                    JobStatus::Running.label(),
                    JobStatus::Waiting.label()
                ],
            )?;
        }
        Ok(())
    }

    /// Closes the running rows that are stale as lost, then reads every row.
    pub(crate) fn job_list(&self, now_ms: i64, limits: &JobLimits) -> StorageResult<Vec<JobRow>> {
        self.mark_stale_lost(now_ms, limits)?;
        let conn = self.conn();
        let mut statement = conn.prepare_cached(JOB_LIST)?;
        let rows = statement.query_map(
            params![
                now_ms,
                limits.keep_ms,
                JobStatus::Running.label(),
                JobStatus::Waiting.label()
            ],
            |row| Ok(job_columns(row)),
        )?;
        let mut jobs = Vec::new();
        for row in rows {
            // A row that this version cannot read (a label it does not know) is left out.
            if let Ok(job) = row? {
                jobs.push(job);
            }
        }
        Ok(jobs)
    }

    /// Asks a running row to stop; `false` if there is no running row of that id or its program
    /// cannot be stopped from here.
    pub(crate) fn job_request_cancel(&self, id: JobId) -> StorageResult<bool> {
        // A number that no row can carry names no row.
        let Ok(number) = column_int(id.get()) else {
            return Ok(false);
        };
        let changed = self.conn().execute(
            JOB_REQUEST_CANCEL,
            params![
                number,
                JobStatus::Running.label(),
                ScanOrigin::Mcp.label(),
                JobStatus::Waiting.label()
            ],
        )?;
        Ok(changed > 0)
    }

    /// Whether the row was asked to stop.
    pub(crate) fn job_cancel_requested(&self, id: JobId) -> StorageResult<bool> {
        let asked: Option<bool> = self
            .conn()
            .query_row(
                JOB_CANCEL_REQUESTED,
                params![column_int(id.get())?],
                |row| row.get(0),
            )
            .optional()?;
        Ok(asked.unwrap_or(false))
    }

    /// Forgets the rows of a project that goes.
    pub(crate) fn job_forget(&self, project: ProjectId) -> StorageResult<()> {
        self.conn()
            .execute(JOB_DELETE_PROJECT, params![column_int(project.get())?])?;
        Ok(())
    }
}

fn job_columns(row: &Row<'_>) -> StorageResult<JobRow> {
    let cols = Cols::new(row);
    let id = id_from(cols.take()?)?;
    let project = id_from(cols.take()?)?;
    let origin: String = cols.take()?;
    let mode: String = cols.take()?;
    let owner = cols.take()?;
    let status: String = cols.take()?;
    let stage: Option<String> = cols.take()?;
    let (done, total): (i64, i64) = (cols.take()?, cols.take()?);
    let elapsed: i64 = cols.take()?;
    let (started_ms, updated_ms): (i64, i64) = (cols.take()?, cols.take()?);
    let ended_ms = cols.take()?;
    let code: Option<String> = cols.take()?;
    let snapshot: Option<i64> = cols.take()?;
    let kind: String = cols.take()?;
    Ok(JobRow {
        id: JobId::new(id),
        kind: kind.parse()?,
        project: ProjectId::new(project),
        origin: origin.parse()?,
        mode: mode.parse()?,
        owner,
        status: status.parse()?,
        progress: JobProgress {
            stage: stage.as_deref().and_then(StageKind::from_label),
            done: small_from(done)?,
            total: small_from(total)?,
            stage_elapsed_ms: id_from(elapsed)?,
        },
        started_ms,
        updated_ms,
        ended_ms,
        code: code
            .as_deref()
            .and_then(|id| ErrorCode::ALL.iter().copied().find(|code| code.id() == id)),
        snapshot: snapshot
            .map(|value| id_from(value).map(SnapshotId::new))
            .transpose()?,
    })
}

impl JobRegister for SqliteStore {
    fn begin(
        &self,
        start: &JobStart,
        now_ms: i64,
        limits: &JobLimits,
    ) -> Result<JobId, CodedError> {
        self.registry
            .job_begin(start, JobStatus::Running, now_ms, limits)
            .map_err(CodedError::from)
    }

    fn begin_waiting(
        &self,
        start: &JobStart,
        now_ms: i64,
        limits: &JobLimits,
    ) -> Result<JobId, CodedError> {
        self.registry
            .job_begin(start, JobStatus::Waiting, now_ms, limits)
            .map_err(CodedError::from)
    }

    fn wait_beat(&self, id: JobId, now_ms: i64) -> Result<(), CodedError> {
        self.registry
            .job_wait_beat(id, now_ms)
            .map_err(CodedError::from)
    }

    fn beat(&self, id: JobId, progress: &JobProgress, now_ms: i64) -> Result<(), CodedError> {
        self.registry
            .job_beat(id, progress, now_ms)
            .map_err(CodedError::from)
    }

    fn end(&self, id: JobId, end: &JobEnd, now_ms: i64) -> Result<(), CodedError> {
        self.registry
            .job_end(id, end, now_ms)
            .map_err(CodedError::from)
    }

    fn list(&self, now_ms: i64, limits: &JobLimits) -> Result<Vec<JobRow>, CodedError> {
        self.registry
            .job_list(now_ms, limits)
            .map_err(CodedError::from)
    }

    fn request_cancel(&self, id: JobId) -> Result<bool, CodedError> {
        self.registry
            .job_request_cancel(id)
            .map_err(CodedError::from)
    }

    fn cancel_requested(&self, id: JobId) -> Result<bool, CodedError> {
        self.registry
            .job_cancel_requested(id)
            .map_err(CodedError::from)
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;

    use codeskimr_domain::{JobKind, ScanMode, ScanOrigin};

    use super::*;

    const LIMITS: JobLimits = JobLimits {
        stale_ms: 100,
        keep_ms: 1_000,
        keep_count: 2,
    };

    fn store() -> SqliteStore {
        SqliteStore::open_in_memory(NonZeroU32::new(3).unwrap()).unwrap()
    }

    fn start(project: u64) -> JobStart {
        JobStart {
            kind: JobKind::Scan,
            project: ProjectId::new(project),
            origin: ScanOrigin::Terminal,
            mode: ScanMode::Full,
            owner: String::from("process"),
        }
    }

    fn progress(done: u32) -> JobProgress {
        JobProgress {
            stage: Some(StageKind::Analyze),
            done,
            total: 10,
            stage_elapsed_ms: 7,
        }
    }

    fn finished() -> JobEnd {
        JobEnd {
            status: JobStatus::Finished,
            code: None,
            snapshot: Some(SnapshotId::new(5)),
        }
    }

    #[test]
    fn the_kind_of_a_job_is_written_and_read_back() {
        let store = store();
        let shrink = JobStart {
            kind: JobKind::Compact,
            ..start(3)
        };
        store.begin(&start(3), 1_000, &LIMITS).unwrap();
        store.begin(&shrink, 1_001, &LIMITS).unwrap();
        let kinds: Vec<JobKind> = store
            .list(1_002, &LIMITS)
            .unwrap()
            .iter()
            .map(|row| row.kind)
            .collect();
        assert_eq!(kinds, [JobKind::Compact, JobKind::Scan]);
    }

    #[test]
    fn a_job_runs_reports_and_ends() {
        let store = store();
        let id = store.begin(&start(3), 1_000, &LIMITS).unwrap();
        store.beat(id, &progress(4), 1_050).unwrap();
        let rows = store.list(1_060, &LIMITS).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].status, JobStatus::Running);
        assert_eq!(rows[0].progress, progress(4));
        assert_eq!(rows[0].project, ProjectId::new(3));
        assert_eq!(rows[0].owner, "process");
        store.end(id, &finished(), 1_070).unwrap();
        let rows = store.list(1_080, &LIMITS).unwrap();
        assert_eq!(rows[0].status, JobStatus::Finished);
        assert_eq!(rows[0].snapshot, Some(SnapshotId::new(5)));
        assert_eq!(rows[0].ended_ms, Some(1_070));
    }

    #[test]
    fn a_running_row_without_a_heartbeat_is_lost_and_runs_again_with_the_next_one() {
        let store = store();
        let id = store.begin(&start(3), 1_000, &LIMITS).unwrap();
        let rows = store.list(1_101, &LIMITS).unwrap();
        assert_eq!(rows[0].status, JobStatus::Lost);
        assert_eq!(rows[0].ended_ms, Some(1_101));
        store.beat(id, &progress(1), 1_110).unwrap();
        let rows = store.list(1_120, &LIMITS).unwrap();
        assert_eq!(rows[0].status, JobStatus::Running);
        assert_eq!(rows[0].ended_ms, None);
    }

    #[test]
    fn a_clock_that_goes_back_never_makes_a_row_lost() {
        let store = store();
        store.begin(&start(3), 5_000, &LIMITS).unwrap();
        assert_eq!(
            store.list(1_000, &LIMITS).unwrap()[0].status,
            JobStatus::Running
        );
    }

    #[test]
    fn a_closed_row_stays_closed_when_a_late_heartbeat_comes() {
        let store = store();
        let id = store.begin(&start(3), 1_000, &LIMITS).unwrap();
        store.end(id, &finished(), 1_010).unwrap();
        store.beat(id, &progress(9), 1_020).unwrap();
        assert_eq!(
            store.list(1_030, &LIMITS).unwrap()[0].status,
            JobStatus::Finished
        );
    }

    #[test]
    fn closed_rows_go_by_age_and_by_count_but_running_rows_stay() {
        let store = store();
        let old = store.begin(&start(1), 0, &LIMITS).unwrap();
        store.end(old, &finished(), 10).unwrap();
        let running = store.begin(&start(2), 2_000, &LIMITS).unwrap();
        for project in 3..6 {
            let id = store.begin(&start(project), 2_000, &LIMITS).unwrap();
            store.end(id, &finished(), 2_001).unwrap();
        }
        store.begin(&start(6), 2_002, &LIMITS).unwrap();
        let rows = store.list(2_003, &LIMITS).unwrap();
        let kept: Vec<_> = rows.iter().map(|row| row.project.get()).collect();
        assert!(!kept.contains(&1), "the old row is forgotten");
        assert!(kept.contains(&2) && kept.contains(&6), "running rows stay");
        assert_eq!(
            rows.iter().filter(|row| !row.status.is_running()).count(),
            2
        );
        let _ = running;
    }

    #[test]
    fn a_closed_row_past_its_age_is_not_listed_although_nothing_started_since() {
        let store = store();
        let id = store.begin(&start(3), 0, &LIMITS).unwrap();
        store.end(id, &finished(), 10).unwrap();
        let running = store.begin(&start(4), 0, &LIMITS).unwrap();
        store.beat(running, &progress(1), 1_005).unwrap();
        assert_eq!(store.list(1_010, &LIMITS).unwrap().len(), 2);
        let rows = store.list(1_011, &LIMITS).unwrap();
        let kept: Vec<_> = rows.iter().map(|row| row.id).collect();
        assert_eq!(kept, [running]);
    }

    #[test]
    fn removing_a_project_takes_its_rows_with_it() {
        let store = store();
        store.begin(&start(3), 1_000, &LIMITS).unwrap();
        store.begin(&start(4), 1_000, &LIMITS).unwrap();
        store.registry.delete(ProjectId::new(3)).unwrap();
        let rows = store.list(1_001, &LIMITS).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].project, ProjectId::new(4));
    }

    #[test]
    fn a_waiting_row_is_listed_as_waiting_and_runs_with_its_first_progress() {
        let store = store();
        let id = store.begin_waiting(&start(3), 1_000, &LIMITS).unwrap();
        assert_eq!(
            store.list(1_010, &LIMITS).unwrap()[0].status,
            JobStatus::Waiting
        );
        store.wait_beat(id, 1_050).unwrap();
        let row = &store.list(1_060, &LIMITS).unwrap()[0];
        assert_eq!((row.status, row.updated_ms), (JobStatus::Waiting, 1_050));
        store.beat(id, &progress(1), 1_070).unwrap();
        assert_eq!(
            store.list(1_080, &LIMITS).unwrap()[0].status,
            JobStatus::Running
        );
    }

    #[test]
    fn a_waiting_row_without_a_heartbeat_is_lost_and_a_beating_one_stays() {
        let store = store();
        let dead = store.begin_waiting(&start(3), 1_000, &LIMITS).unwrap();
        let alive = store.begin_waiting(&start(4), 1_000, &LIMITS).unwrap();
        store.wait_beat(alive, 1_150).unwrap();
        let rows = store.list(1_200, &LIMITS).unwrap();
        let state = |id| rows.iter().find(|row| row.id == id).unwrap().status;
        assert_eq!(
            (state(dead), state(alive)),
            (JobStatus::Lost, JobStatus::Waiting)
        );
    }

    #[test]
    fn a_waiting_row_stays_when_closed_rows_go_and_can_be_asked_to_stop() {
        let store = store();
        let waiting = store.begin_waiting(&start(3), 1_000, &LIMITS).unwrap();
        for project in 4..8 {
            let id = store.begin(&start(project), 1_001, &LIMITS).unwrap();
            store.end(id, &finished(), 1_002).unwrap();
        }
        store.begin(&start(9), 1_003, &LIMITS).unwrap();
        let rows = store.list(1_004, &LIMITS).unwrap();
        assert!(rows.iter().any(|row| row.id == waiting));
        assert!(store.request_cancel(waiting).unwrap());
        assert!(store.cancel_requested(waiting).unwrap());
    }

    #[test]
    fn a_failure_keeps_its_code() {
        let store = store();
        let id = store.begin(&start(3), 1_000, &LIMITS).unwrap();
        let end = JobEnd {
            status: JobStatus::Failed,
            code: Some(ErrorCode::SnapshotInProgress),
            snapshot: None,
        };
        store.end(id, &end, 1_010).unwrap();
        let rows = store.list(1_020, &LIMITS).unwrap();
        assert_eq!(rows[0].code, Some(ErrorCode::SnapshotInProgress));
    }

    #[test]
    fn a_running_row_can_be_asked_to_stop_and_says_so() {
        let store = store();
        let id = store.begin(&start(3), 1_000, &LIMITS).unwrap();
        assert!(!store.cancel_requested(id).unwrap());
        assert!(store.request_cancel(id).unwrap());
        assert!(store.cancel_requested(id).unwrap());
    }

    #[test]
    fn a_closed_row_or_an_unknown_one_cannot_be_asked_to_stop() {
        let store = store();
        let id = store.begin(&start(3), 1_000, &LIMITS).unwrap();
        store.end(id, &finished(), 1_010).unwrap();
        assert!(!store.request_cancel(id).unwrap());
        assert!(!store.request_cancel(JobId::new(99)).unwrap());
        assert!(!store.cancel_requested(JobId::new(99)).unwrap());
    }

    #[test]
    fn a_scan_of_the_channel_mcp_cannot_be_asked_to_stop() {
        let store = store();
        let mut mcp = start(3);
        mcp.origin = ScanOrigin::Mcp;
        let id = store.begin(&mcp, 1_000, &LIMITS).unwrap();
        assert!(!store.request_cancel(id).unwrap());
        assert!(!store.cancel_requested(id).unwrap());
    }

    #[test]
    fn a_catalog_of_the_first_version_gets_the_column_for_the_flag() {
        let folder = std::env::temp_dir().join(format!("codeskimr-jobs-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("catalog.db");
        let old = rusqlite::Connection::open(&path).unwrap();
        old.execute_batch(
            "CREATE TABLE jobs (id INTEGER PRIMARY KEY AUTOINCREMENT, kind TEXT NOT NULL, \
             project INTEGER NOT NULL, origin TEXT NOT NULL, mode TEXT NOT NULL, \
             owner TEXT NOT NULL, status TEXT NOT NULL, stage TEXT, \
             done INTEGER NOT NULL DEFAULT 0, total INTEGER NOT NULL DEFAULT 0, \
             stage_elapsed_ms INTEGER NOT NULL DEFAULT 0, started INTEGER NOT NULL, \
             updated INTEGER NOT NULL, ended INTEGER, code TEXT, snapshot INTEGER) STRICT;",
        )
        .unwrap();
        drop(old);
        let store = SqliteStore::open(&path, NonZeroU32::new(3).unwrap()).unwrap();
        let id = store.begin(&start(3), 1_000, &LIMITS).unwrap();
        assert!(store.request_cancel(id).unwrap());
        drop(store);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_second_program_that_adds_the_column_at_the_same_time_finds_it_there() {
        let store = store();
        let conn = store.registry.conn();
        // The first program has added the column already: the second one's `ALTER` fails with
        // "duplicate column" and that counts as done.
        super::super::registry::add_cancel_column(&conn).unwrap();
    }

    #[test]
    fn a_job_number_that_no_row_can_carry_names_no_row() {
        let store = store();
        assert!(!store.request_cancel(JobId::new(u64::MAX)).unwrap());
    }
}
