//! The lifecycle of a scan job as a typestate: `Job<Queued>` → `Job<Running>` → one of
//! `Job<Finished>`, `Job<Cancelled>` or `Job<Failed>`. A transition that makes no sense does not
//! compile, because each method exists only in the state where it is allowed.

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{AlertTrigger, FolderPath, ProjectId, ScanMode, ScanOrigin, Snapshot};

use crate::cancel::CancelToken;
use crate::level2::LanguageReport;
use crate::ports::{BaseScan, PathsReport, ScanWarning, SourceHold};
use crate::selection::Selection;

mod sealed {
    /// Keeps the set of job states closed.
    pub trait Sealed {}
}

/// Marks the states a job can be in. Closed: only the five states of this module exist.
pub trait JobState: sealed::Sealed {}

/// Waiting to be started.
#[derive(Debug)]
pub struct Queued;
/// Currently running.
#[derive(Debug)]
pub struct Running;
/// Ended with a snapshot.
#[derive(Debug)]
pub struct Finished {
    snapshot: Box<Snapshot>,
    level2: Vec<LanguageReport>,
    warnings: Vec<ScanWarning>,
    paths: PathsReport,
    root: FolderPath,
    hold: SourceHold,
}
/// Ended because the user cancelled; no snapshot exists.
#[derive(Debug)]
pub struct Cancelled;
/// Ended because a stage failed.
#[derive(Debug)]
pub struct Failed {
    code: ErrorCode,
}

macro_rules! job_states {
    ($($state:ident),+) => {
        $(
            impl sealed::Sealed for $state {}
            impl JobState for $state {}
        )+
    };
}
job_states!(Queued, Running, Finished, Cancelled, Failed);

/// One scan of one project in state `S`.
#[derive(Debug)]
pub struct Job<S: JobState> {
    project: ProjectId,
    mode: ScanMode,
    cancel: CancelToken,
    level2: bool,
    paths: Selection,
    trigger: AlertTrigger,
    origin: ScanOrigin,
    base: Option<BaseScan>,
    state: S,
}

impl<S: JobState> Job<S> {
    /// The project being scanned.
    #[must_use]
    pub const fn project(&self) -> ProjectId {
        self.project
    }

    /// Full or incremental.
    #[must_use]
    pub const fn mode(&self) -> ScanMode {
        self.mode
    }

    /// Whether level 2 runs after level 1 is stored; false unless the job was built
    /// `with_level2`, and always false for a base scan (ADR 0305), whatever the order of the calls.
    #[must_use]
    pub const fn level2_wanted(&self) -> bool {
        self.level2 && self.base.is_none()
    }

    /// The paths an incremental scan is restricted to; none means the whole project.
    #[must_use]
    pub const fn paths(&self) -> &Selection {
        &self.paths
    }

    /// The channel that started the scan, as the code that built the job knows it (ADR 0072).
    #[must_use]
    pub const fn origin(&self) -> ScanOrigin {
        self.origin
    }

    /// The base of a comparison this job scans in a work folder, if it is a base scan (ADR 0305).
    #[must_use]
    pub const fn base(&self) -> Option<&BaseScan> {
        self.base.as_ref()
    }

    /// What started the scan; the alerts it raises name it (ADR 0068). A scan of a Git project is
    /// a fetch whatever started it.
    #[must_use]
    pub const fn trigger(&self) -> AlertTrigger {
        self.trigger
    }

    fn into_state<T: JobState>(self, state: T) -> Job<T> {
        Job {
            project: self.project,
            mode: self.mode,
            cancel: self.cancel,
            level2: self.level2,
            paths: self.paths,
            trigger: self.trigger,
            origin: self.origin,
            base: self.base,
            state,
        }
    }
}

impl Job<Queued> {
    /// Queues a scan of `project`.
    #[must_use]
    pub fn new(project: ProjectId, mode: ScanMode) -> Self {
        Self {
            project,
            mode,
            cancel: CancelToken::new(),
            level2: false,
            paths: Selection::default(),
            trigger: AlertTrigger::Scan,
            origin: ScanOrigin::Terminal,
            base: None,
            state: Queued,
        }
    }

    /// The same job with the second pass: after level 1 it may start the indexers the project
    /// has consent for. A job does not want this by default, so that MCP, the UI and the server
    /// never start an indexer by accident; only the scan of the command line asks for it
    /// (ADR 0033, decisions 5 and 13).
    #[must_use]
    pub const fn with_level2(mut self) -> Self {
        self.level2 = true;
        self
    }

    /// The same job without the second pass: level 1 only. Watch mode uses it for the scans after
    /// the first, so that no indexer starts on every change of a file (ADR 0033, decision 13).
    #[must_use]
    pub const fn without_level2(mut self) -> Self {
        self.level2 = false;
        self
    }

    /// The same job restricted to the files and folders `paths` name: an incremental scan then
    /// looks only there for changes, and every other file of the previous snapshot stays as it
    /// is, deleted or not. A full scan ignores the limit. No path means the whole project.
    #[must_use]
    pub fn with_paths(mut self, paths: &[String]) -> Self {
        self.paths = Selection::new(paths);
        self
    }

    /// The same job started by the file watcher, so that its alerts say so.
    #[must_use]
    pub const fn from_watcher(mut self) -> Self {
        self.trigger = AlertTrigger::Watcher;
        self.origin = ScanOrigin::Watch;
        self
    }

    /// The same job started by the channel `origin`. The composition root names the channel, never
    /// the request (ADR 0072, decision 2).
    #[must_use]
    pub const fn started_from(mut self, origin: ScanOrigin) -> Self {
        self.origin = origin;
        self
    }

    /// The same job as the scan of the base of a comparison (ADR 0305): a full scan of the work
    /// folder, stored apart from the history, without alerts, trend points and level 2.
    #[must_use]
    pub fn as_base_scan(mut self, base: BaseScan) -> Self {
        self.mode = ScanMode::Full;
        self.level2 = false;
        self.base = Some(base);
        self
    }

    /// Makes the job use `token` as its cancel flag, so that a stop that was meant for work before
    /// the job (the fetch of a base) also stops the job. It replaces the token of the job, so call
    /// it before `cancel_token()`: a handle taken earlier no longer cancels anything.
    #[must_use]
    pub fn with_cancel_token(mut self, token: CancelToken) -> Self {
        self.cancel = token;
        self
    }

    /// A handle that cancels the job; take it before calling `start`.
    #[must_use]
    pub fn cancel_token(&self) -> CancelToken {
        self.cancel.clone()
    }

    /// Moves the job to running.
    #[must_use]
    pub fn start(self) -> Job<Running> {
        self.into_state(Running)
    }

    /// Ends the job before it ran.
    #[must_use]
    pub fn cancel(self) -> Job<Cancelled> {
        self.into_state(Cancelled)
    }
}

impl Job<Running> {
    /// The token that stages poll.
    #[must_use]
    pub const fn token(&self) -> &CancelToken {
        &self.cancel
    }

    /// Ends the job with its snapshot, what the second pass reports per language, the warnings
    /// of the scan and what became of its paths.
    #[must_use]
    pub fn finish(
        self,
        snapshot: Snapshot,
        level2: Vec<LanguageReport>,
        warnings: Vec<ScanWarning>,
        (paths, root, hold): (PathsReport, FolderPath, SourceHold),
    ) -> Job<Finished> {
        self.into_state(Finished {
            snapshot: Box::new(snapshot),
            level2,
            warnings,
            paths,
            root,
            hold,
        })
    }

    /// Ends the job because the user cancelled.
    #[must_use]
    pub fn cancel(self) -> Job<Cancelled> {
        self.into_state(Cancelled)
    }

    /// Ends the job because a stage failed with `code`.
    #[must_use]
    pub fn fail(self, code: ErrorCode) -> Job<Failed> {
        self.into_state(Failed { code })
    }
}

impl Job<Finished> {
    /// The snapshot the scan created.
    #[must_use]
    pub const fn snapshot(&self) -> &Snapshot {
        &self.state.snapshot
    }

    /// What level 2 did for each language; empty if it is not wired.
    #[must_use]
    pub fn level2(&self) -> &[LanguageReport] {
        &self.state.level2
    }

    /// The folder that holds the files of the scan, where level 2 runs its indexers.
    #[must_use]
    pub const fn root(&self) -> &FolderPath {
        &self.state.root
    }

    /// Keeps the shared clone in place; whoever runs level 2 on `root` later holds a copy until
    /// the run has ended (issue #1985).
    #[must_use]
    pub const fn hold(&self) -> &SourceHold {
        &self.state.hold
    }

    /// What became of the paths the job was asked to look at.
    #[must_use]
    pub const fn paths_report(&self) -> &PathsReport {
        &self.state.paths
    }

    /// The warnings of the scan, one per code with a count; empty if there is none.
    #[must_use]
    pub fn warnings(&self) -> &[ScanWarning] {
        &self.state.warnings
    }
}

impl Job<Failed> {
    /// The code of the failure.
    #[must_use]
    pub const fn code(&self) -> ErrorCode {
        self.state.code
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job() -> Job<Queued> {
        Job::new(ProjectId::new(1), ScanMode::Full)
    }

    #[test]
    fn a_job_names_the_channel_that_built_it() {
        assert_eq!(job().origin(), ScanOrigin::Terminal);
        assert_eq!(job().from_watcher().origin(), ScanOrigin::Watch);
        for origin in ScanOrigin::ALL {
            assert_eq!(job().started_from(*origin).origin(), *origin);
        }
    }
}
