//! The events of the application layer.

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    JobKind, JobRef, JobStatus, LanguageId, Level2Stage, ProjectId, ScanOrigin, SkipReason,
    Snapshot, SnapshotId,
};

use crate::stage::{PersistStep, StageKind};

/// Something that happened and that other parts may want to show.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// A stage of a scan started or advanced.
    ScanProgressed(ScanProgressed),
    /// A snapshot was written.
    SnapshotCreated(SnapshotCreated),
    /// Files of a project changed on disk.
    FilesChanged(FilesChanged),
    /// A scan ended without a snapshot.
    ScanStopped(ScanStopped),
    /// The alerts of a project changed (ADR 0068).
    AlertsChanged(AlertsChanged),
    /// A level 2 run started, before it works on its first language (ADR 0123).
    Level2Started(Level2Started),
    /// A level 2 run moved on to a language or a stage (ADR 0072).
    Level2Progressed(Level2Progressed),
    /// A level 2 run ended, in any way (ADR 0072).
    Level2Finished(Level2Finished),
    /// A job of the server or of another process started, ended or was lost (ADR 0120, 0123).
    JobChanged(JobChanged),
    /// A job that has no event of its own advanced (ADR 0123).
    JobProgressed(JobProgressed),
}

/// The state of a job changed. It names ids and labels only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobChanged {
    /// The row: of the register or of the list of the server.
    pub job: JobRef,
    /// What the job does.
    pub kind: JobKind,
    /// The project the job works on.
    pub project: ProjectId,
    /// The channel that started the job; `browser` for a job of the server itself.
    pub origin: ScanOrigin,
    /// Where the job stands now.
    pub status: JobStatus,
    /// The code of a failure.
    pub code: Option<ErrorCode>,
    /// The snapshot a finished scan wrote or confirmed.
    pub snapshot: Option<SnapshotId>,
}

/// A job moved on: how much it has done of what it knows it has to do (`total` 0: not known).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobProgressed {
    /// The row of the list of the server.
    pub job: JobRef,
    /// Units done.
    pub done: u32,
    /// Units in total; zero while that is not known.
    pub total: u32,
}

/// A level 2 run started. It names the project only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Level2Started {
    /// Project whose run it is.
    pub project: ProjectId,
}

/// A level 2 run works on a language. It names ids and labels only, never a path or a tool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Level2Progressed {
    /// Project whose run it is.
    pub project: ProjectId,
    /// The language the run works on.
    pub language: LanguageId,
    /// Every language that the same indexer run covers, `language` among them: TypeScript,
    /// JavaScript and TSX share one run. One run is one job.
    pub group: Vec<LanguageId>,
    /// What it does for it.
    pub stage: Level2Stage,
}

/// A level 2 run ended: checked, failed, cancelled or skipped as a whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Level2Finished {
    /// Project whose run it was.
    pub project: ProjectId,
    /// The snapshot the run worked on.
    pub snapshot: SnapshotId,
    /// Languages an indexer checked.
    pub checked: u32,
    /// Languages that were skipped, with a reason in the report.
    pub skipped: u32,
    /// Languages whose run failed.
    pub failed: u32,
    /// Why the run did not start, if it was refused as a whole (ADR 0123).
    pub reason: Option<SkipReason>,
}

/// Progress inside one stage. `total` is zero while the amount of work is unknown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScanProgressed {
    /// Project being scanned.
    pub project: ProjectId,
    /// Stage that reports.
    pub stage: StageKind,
    /// Units finished so far.
    pub done: u32,
    /// Units in total, or zero if unknown.
    pub total: u32,
    /// Milliseconds since the stage started, so that a screen need not time the stream itself.
    pub elapsed_ms: u64,
    /// The step of writing the snapshot that the stage `Persist` is in, if it tells.
    pub step: Option<PersistStep>,
}

/// A scan ended with a snapshot: a new one, or the newest one confirmed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnapshotCreated {
    /// The new snapshot.
    pub snapshot: Snapshot,
    /// Time that loading language packs took during the scan (ADR 0059). A screen that shows the
    /// duration of the scan leaves it out; zero if nothing was loaded.
    pub pack_load: std::time::Duration,
    /// Whether the scan found no file changed and wrote nothing: the snapshot is the one the
    /// project already had, confirmed by the scan (ADR 0093).
    pub unchanged: bool,
    /// Whether the snapshot is a base scan, kept apart from the history (ADR 0305): a screen that
    /// follows the newest scan of the project must not take it for one.
    pub base: bool,
}

/// File-system changes were detected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FilesChanged {
    /// Project whose files changed.
    pub project: ProjectId,
    /// Number of changed files.
    pub files: u32,
    /// The operating system lost events; scan the whole folder instead of trusting the list of
    /// changed files.
    pub rescan: bool,
}

/// Why a scan ended without a snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopReason {
    /// The user cancelled; nothing was written.
    Cancelled,
    /// A stage failed with this code.
    Failed(ErrorCode),
}

/// A scan ended without a snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScanStopped {
    /// Project that was scanned.
    pub project: ProjectId,
    /// Why it stopped.
    pub reason: StopReason,
}

/// The alert list of a project changed. It names no symbol and no text: events are not filtered
/// per user, so a subscriber asks for the alerts it may see (ADR 0068, decision 7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlertsChanged {
    /// The project.
    pub project: ProjectId,
    /// How many alerts of the project are open now.
    pub open: u32,
}
