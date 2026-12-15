//! The job register: the scans that run in the processes of this installation (ADR 0120; adapter:
//! `codeskimr_storage`, the catalog).
//!
//! A row holds ids, labels and numbers, never a path, a name, a source text or a credential.

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{JobId, JobKind, JobStatus, ProjectId, ScanMode, ScanOrigin, SnapshotId};

use crate::consts::{JOB_KEEP_COUNT, JOB_KEEP_MS, JOB_STALE_MS};
use crate::error::CodedError;
use crate::stage::StageKind;

/// What a process tells when it starts a scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobStart {
    /// What the job does.
    pub kind: JobKind,
    /// The project that is scanned.
    pub project: ProjectId,
    /// The channel that started the scan.
    pub origin: ScanOrigin,
    /// Full or incremental.
    pub mode: ScanMode,
    /// The token that a process draws once at its start; a reader skips its own rows by it.
    pub owner: String,
}

/// How far the stage that reports has come, as `ScanProgressed` says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct JobProgress {
    /// The stage; none before the first report.
    pub stage: Option<StageKind>,
    /// Units finished so far.
    pub done: u32,
    /// Units in total, zero if unknown.
    pub total: u32,
    /// Milliseconds since the stage started.
    pub stage_elapsed_ms: u64,
}

/// How a job ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobEnd {
    /// `Finished`, `Failed` or `Cancelled`.
    pub status: JobStatus,
    /// The code of a failure.
    pub code: Option<ErrorCode>,
    /// The snapshot a finished scan wrote or confirmed.
    pub snapshot: Option<SnapshotId>,
}

/// The limits that decide when a row is stale and when a closed row is forgotten.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobLimits {
    /// A running row that was not updated for this long is `Lost`, in milliseconds.
    pub stale_ms: i64,
    /// A closed row older than this is deleted and is no longer listed, in milliseconds.
    pub keep_ms: i64,
    /// At most this many closed rows are kept.
    pub keep_count: u32,
}

impl JobLimits {
    /// The limits of the program (ADR 0120).
    pub const STANDARD: Self = Self {
        stale_ms: JOB_STALE_MS,
        keep_ms: JOB_KEEP_MS,
        keep_count: JOB_KEEP_COUNT,
    };
}

/// One row of the register, as a reader sees it: a stale running row is already `Lost`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobRow {
    /// The row.
    pub id: JobId,
    /// What the job does.
    pub kind: JobKind,
    /// The project that is scanned.
    pub project: ProjectId,
    /// The channel that started the scan.
    pub origin: ScanOrigin,
    /// Full or incremental.
    pub mode: ScanMode,
    /// The token of the process that writes the row.
    pub owner: String,
    /// Where the job stands.
    pub status: JobStatus,
    /// How far it has come.
    pub progress: JobProgress,
    /// When it started, in milliseconds since the Unix epoch.
    pub started_ms: i64,
    /// When its process reported last.
    pub updated_ms: i64,
    /// When it ended.
    pub ended_ms: Option<i64>,
    /// The code of a failure.
    pub code: Option<ErrorCode>,
    /// The snapshot a finished scan wrote or confirmed.
    pub snapshot: Option<SnapshotId>,
}

/// The register of the jobs of all processes. Every method is cheap and never blocks for long: a
/// process that scans must not wait for it.
pub trait JobRegister: Send + Sync {
    /// Writes a new running row and forgets the closed rows beyond `limits`.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn begin(&self, start: &JobStart, now_ms: i64, limits: &JobLimits)
    -> Result<JobId, CodedError>;

    /// Writes a new row in the state `waiting`: the process has the scan but waits for the scan
    /// lock of its project (ADR 0223). The first progress of [`JobRegister::beat`] makes it a
    /// running row, and a waiting row that gets no heartbeat is lost like a running one.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn begin_waiting(
        &self,
        start: &JobStart,
        now_ms: i64,
        limits: &JobLimits,
    ) -> Result<JobId, CodedError>;

    /// Writes the heartbeat of a waiting row, without progress. It stays waiting.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn wait_beat(&self, id: JobId, now_ms: i64) -> Result<(), CodedError>;

    /// Writes the progress and the heartbeat of a running row. A waiting row becomes a running one,
    /// and a row that was taken for lost is
    /// running again.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn beat(&self, id: JobId, progress: &JobProgress, now_ms: i64) -> Result<(), CodedError>;

    /// Closes the row.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn end(&self, id: JobId, end: &JobEnd, now_ms: i64) -> Result<(), CodedError>;

    /// The running rows and the closed ones, newest first. A running row that is stale by
    /// `limits` is closed as `Lost` first.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn list(&self, now_ms: i64, limits: &JobLimits) -> Result<Vec<JobRow>, CodedError>;

    /// Asks the process of a running or waiting row to stop its scan: sets a flag that the process reads
    /// with its heartbeat. `false` if there is no running row of that id or if its program cannot
    /// be stopped this way (the channel MCP).
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn request_cancel(&self, id: JobId) -> Result<bool, CodedError>;

    /// Whether the row was asked to stop; `false` for a row that does not exist.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn cancel_requested(&self, id: JobId) -> Result<bool, CodedError>;
}
