//! The entry point of a scan: builds the pipeline from the ports and drives one job through it.

use std::sync::Arc;
use std::time::Duration;

use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{
    AlertTrigger, FolderPath, LanguageId, Permission, Principal, Project, ProjectId, ProjectSource,
    ScanMode, ScanOrigin, SkipReason, Snapshot, SnapshotId,
};

use super::flow::{Chain, Halt, Pipeline, Single, StageContext};
use super::job::{Cancelled, Failed, Finished, Job, Queued, Running};
use super::report_step::ReportStep;
use super::stages::{
    AnalyzeStage, DiscoverStage, FetchStage, MeasureStage, PersistStage, Persisted, ResolveStage,
    ScanRequest,
};
use crate::access;
use crate::alerts::AlertStep;
use crate::cancel::CancelToken;
use crate::consts::{
    LOG_ALERT_STEP_FAILED, LOG_ALERTS_CHECKED, LOG_CONVENTIONS_NOT_STORED, LOG_DRIFT_NOT_STORED,
    LOG_IDS_NOT_CAUGHT_UP, LOG_REPORT_NOT_STORED, LOG_SCAN_LOCK_TAKEN, LOG_SCAN_QUEUED,
    LOG_TREND_NOT_STORED, SCAN_LOCK_POLL,
};
use crate::conventions::{CheckDataSink, ConventionStep};
use crate::drift::DriftStep;
use crate::error::CodedError;
use crate::events::{
    Event, EventBus, Level2Finished, Level2Started, ScanStopped, SnapshotCreated, StopReason,
};
use crate::ids::{IdSequence, ProjectIds, project_of_snapshot};
use crate::level2::{LanguageReport, Level2Outcome, Level2Pass, Skipped};
use crate::ports::{
    Clock, FileAnalyzer, FileDiscovery, LanguageLine, LanguageOutcome, MemoryLimit, MemoryWatch,
    MetricsCalculator, ProjectGroups, ProjectRepository, ProjectScanner, ReferenceResolver,
    Rescanned, ScanLockGuard, ScanLocks, ScanWarning, SnapshotStore, SourceProvider,
    StartingFolders,
};

/// Everything the scanner needs from the adapters, wired by the composition root.
#[derive(Clone)]
pub struct ScannerPorts {
    /// Makes the source available.
    pub source: Arc<dyn SourceProvider>,
    /// Lists and hashes files.
    pub discovery: Arc<dyn FileDiscovery>,
    /// Parses and extracts.
    pub analyzer: Arc<dyn FileAnalyzer>,
    /// Resolves references.
    pub resolver: Arc<dyn ReferenceResolver>,
    /// Computes metrics.
    pub metrics: Arc<dyn MetricsCalculator>,
    /// Reads projects and writes snapshots.
    pub projects: Arc<dyn ProjectRepository>,
    /// Writes snapshots.
    pub store: Arc<dyn SnapshotStore>,
    /// Current time.
    pub clock: Arc<dyn Clock>,
    /// Tells where the packages of a folder language start (ADR 0119).
    pub folders: Arc<dyn StartingFolders>,
    /// Tells where a sub project lies in the shared clone of its main project (ADR 0256); `None`
    /// where no project has a main project.
    pub groups: Option<Arc<dyn ProjectGroups>>,
    /// Most threads that analyse files at the same time; 0 means one per core (`scan.max_workers`).
    pub max_workers: u32,
    /// Most files a scan names when it left them out (`scan.max_left_out_listed`).
    pub max_left_out_listed: u32,
}

/// The six stages in order, with every type spelled out by the compiler.
type ScanFlow = Chain<
    Chain<
        Chain<Chain<Chain<Single<FetchStage>, DiscoverStage>, AnalyzeStage>, ResolveStage>,
        MeasureStage,
    >,
    PersistStage,
>;

/// How a job ended.
#[derive(Debug)]
pub enum JobResult {
    /// A snapshot was written.
    Finished(Job<Finished>),
    /// The user cancelled; no snapshot was written.
    Cancelled(Job<Cancelled>),
    /// A stage failed; no snapshot was written.
    Failed(Job<Failed>),
}

/// Runs scan jobs. Create one per application and reuse it.
pub struct Scanner {
    ports: ScannerPorts,
    projects: Arc<dyn ProjectRepository>,
    events: EventBus,
    level2: Option<Level2Pass>,
    alerts: Option<AlertStep>,
    reports: Option<ReportStep>,
    drift: Option<DriftStep>,
    conventions: Option<ConventionStep>,
    check_data: Option<Arc<CheckDataSink>>,
    analyzer: Arc<dyn FileAnalyzer>,
    ids: Arc<ProjectIds>,
    store: Arc<dyn SnapshotStore>,
    memory: Option<MemoryLimit>,
    locks: Option<Arc<dyn ScanLocks>>,
}

/// The six stages in order, wired with the ports of the scanner.
fn pipeline_of(
    ports: &ScannerPorts,
    (ids, check_data): (&Arc<IdSequence>, Option<&Arc<CheckDataSink>>),
) -> Pipeline<ScanFlow> {
    Pipeline::new(FetchStage {
        source: Arc::clone(&ports.source),
        groups: ports.groups.clone(),
        ids: Arc::clone(ids),
    })
    .then(DiscoverStage {
        discovery: Arc::clone(&ports.discovery),
        projects: Arc::clone(&ports.projects),
        analyzer: Arc::clone(&ports.analyzer),
        folders: Arc::clone(&ports.folders),
    })
    .then(AnalyzeStage {
        analyzer: Arc::clone(&ports.analyzer),
        ids: Arc::clone(ids),
        max_workers: ports.max_workers,
        projects: Arc::clone(&ports.projects),
        check_data: check_data.cloned(),
    })
    .then(ResolveStage {
        projects: Arc::clone(&ports.projects),
        resolver: Arc::clone(&ports.resolver),
        analyzer: Arc::clone(&ports.analyzer),
        ids: Arc::clone(ids),
    })
    .then(MeasureStage {
        calculator: Arc::clone(&ports.metrics),
    })
    .then(PersistStage {
        store: Arc::clone(&ports.store),
        clock: Arc::clone(&ports.clock),
        max_left_out_listed: ports.max_left_out_listed,
    })
}

impl Scanner {
    /// Takes the ports of the six stages. `ids` is moved up to the store when a scan starts, so
    /// it only has to be shared by the scanners that write to the same store in this process.
    #[must_use]
    pub fn new(ports: ScannerPorts, ids: &Arc<ProjectIds>, events: EventBus) -> Self {
        Self {
            projects: Arc::clone(&ports.projects),
            analyzer: Arc::clone(&ports.analyzer),
            store: Arc::clone(&ports.store),
            ports,
            events,
            level2: None,
            alerts: None,
            reports: None,
            drift: None,
            conventions: None,
            check_data: None,
            ids: Arc::clone(ids),
            memory: None,
            locks: None,
        }
    }

    /// Lets one program at a time scan a project: a scan or a second pass takes the lock of its
    /// project first and holds it to its end. Without locks the scanner trusts its caller to
    /// never run two scans of a project at once.
    #[must_use]
    pub fn with_locks(mut self, locks: Arc<dyn ScanLocks>) -> Self {
        self.locks = Some(locks);
        self
    }

    /// Limits the memory a scan may add (`scan.max_memory_mb`, ADR 0087) and the memory of the
    /// whole program: a scan that passes either is stopped with `PRJ-503`.
    #[must_use]
    pub fn with_memory(mut self, limit: MemoryLimit) -> Self {
        self.memory = Some(limit);
        self
    }

    /// Adds the second pass: after each scan the indexers of the languages run, if the user
    /// allowed it (ADR 0033).
    #[must_use]
    pub fn with_level2(mut self, pass: Level2Pass) -> Self {
        self.level2 = Some(pass);
        self
    }

    /// Adds the drift step: after each scan the layer violations and the cycles are counted next
    /// to the key figures of the scan (ADR 0219). A failure of it never undoes the snapshot.
    #[must_use]
    pub fn with_drift(mut self, step: DriftStep) -> Self {
        self.drift = Some(step);
        self
    }

    /// Adds the convention step: after each scan the findings of the convention check are counted
    /// next to the key figures of the scan (issue #1457). A failure of it never undoes the snapshot.
    #[must_use]
    pub fn with_conventions(mut self, step: ConventionStep) -> Self {
        self.conventions = Some(step);
        self
    }

    /// Keeps the check data of the files each scan analyses, for the convention step (ADR 0303).
    #[must_use]
    pub fn with_check_data(mut self, sink: CheckDataSink) -> Self {
        self.check_data = Some(Arc::new(sink));
        self
    }

    /// Adds the alert step: after each snapshot the critical symbols are compared with their
    /// baselines (ADR 0068). It runs after the snapshot is stored, so a failure of it never
    /// undoes the snapshot.
    #[must_use]
    pub fn with_alerts(mut self, step: AlertStep) -> Self {
        self.alerts = Some(step);
        self
    }

    /// Adds the report step: after each scan its level, channel and level 2 outcomes are stored
    /// (ADR 0072). A failure to store them becomes the warning `PRJ-502`; the snapshot stays.
    #[must_use]
    pub fn with_reports(mut self, step: ReportStep) -> Self {
        self.reports = Some(step);
        self
    }

    /// Runs `job` for `principal` to its end and publishes `SnapshotCreated` or `ScanStopped`.
    ///
    /// A caller without `Permission::Scan` gets `Failed` with `AUTH-401`; nothing is read and no
    /// event is published, so a denied caller learns nothing about the project. A job that fails
    /// to load its project ends as `Failed`, like any stage failure.
    #[must_use]
    pub fn run(&self, principal: &Principal, job: Job<Queued>) -> JobResult {
        let project_id = job.project();
        let mode = job.mode();
        let job = job.start();
        // Whatever ends this run, a panic included, the bus stops listing the scan as running.
        let _tracking = self.events.track(project_id);
        // A clock of the whole analyzer: scans that run at the same time can count each other's
        // loads, so the value can be a little too long (see `FileAnalyzer::pack_load_time`).
        let loading_before = self.analyzer.pack_load_time();
        // Nothing is published when the caller is denied: the scan that holds the lock is not
        // this one. A scan whose project is scanned already waits for its turn (ADR 0223).
        let _lock = match self.admit(*principal, project_id, job.token()) {
            Ok(lock) => lock,
            Err(cause) => return Self::refused(job, cause.code()),
        };
        let (project, sequence) = match self.load(project_id) {
            Ok(loaded) => loaded,
            Err(cause) => return self.fail(job.fail(cause.code()), project_id),
        };
        let pipeline = pipeline_of(&self.ports, (&sequence, self.check_data.as_ref()));
        let trigger = trigger_of(&project.source, job.trigger());
        let ctx = StageContext::new(project_id, job.token(), &self.events);
        let watch = self.watch_memory(&job);
        let outcome = pipeline.run(
            ScanRequest {
                project,
                mode,
                paths: job.paths().clone(),
                base: job.base().cloned(),
            },
            &ctx,
        );
        let out_of_memory = watch.as_ref().is_some_and(MemoryWatch::tripped);
        drop(watch);
        match outcome {
            Ok(persisted) => self.finished(*principal, job, (persisted, trigger, loading_before)),
            Err(_) if out_of_memory => self.fail(job.fail(ErrorCode::ScanMemoryLimit), project_id),
            Err(Halt::Cancelled(_)) => {
                self.stopped(project_id, StopReason::Cancelled);
                JobResult::Cancelled(job.cancel())
            }
            Err(Halt::Failed(error)) => self.fail(job.fail(error.code()), project_id),
        }
    }

    /// The result of a job that was not admitted: cancelled while it waited, or failed.
    fn refused(job: Job<Running>, code: ErrorCode) -> JobResult {
        if code == ErrorCode::ScanCancelled {
            JobResult::Cancelled(job.cancel())
        } else {
            JobResult::Failed(job.fail(code))
        }
    }

    /// Checks the permission to scan, then takes the scan lock of `project`, waiting for it while
    /// another scan of the project runs.
    fn admit(
        &self,
        principal: Principal,
        project: ProjectId,
        cancel: &CancelToken,
    ) -> Result<Option<ScanLockGuard>, CodedError> {
        access::require(&principal, Permission::Scan)?;
        self.lock_waiting(project, cancel)
    }

    /// Like [`Scanner::lock`], but a lock that another scan holds is waited for, every
    /// `SCAN_LOCK_POLL`, until it is free or `cancel` is raised (`PRJ-303`). The lock is a file
    /// lock, so the wait holds across programs and ends when the holder crashes too.
    fn lock_waiting(
        &self,
        project: ProjectId,
        cancel: &CancelToken,
    ) -> Result<Option<ScanLockGuard>, CodedError> {
        let mut announced = false;
        loop {
            match self.lock(project) {
                Err(cause) if cause.code() == ErrorCode::SnapshotInProgress => {
                    if !announced {
                        tracing::info!(event = LOG_SCAN_QUEUED);
                        announced = true;
                    }
                    if cancel.is_cancelled() {
                        return Err(CodedError::new(ErrorCode::ScanCancelled));
                    }
                    std::thread::sleep(SCAN_LOCK_POLL);
                }
                other => return other,
            }
        }
    }

    /// Starts to watch the memory of the scan of `job`, if a limit is set.
    fn watch_memory(&self, job: &Job<Running>) -> Option<MemoryWatch> {
        let limit = self.memory.as_ref()?;
        Some(limit.watch(job.token().clone()))
    }

    /// The scan lock of `project`; `None` for a scanner without locks.
    fn lock(&self, project: ProjectId) -> Result<Option<ScanLockGuard>, CodedError> {
        self.locks
            .as_ref()
            .map(|locks| locks.try_lock(project))
            .transpose()
    }

    /// The project of a job and the id sequence of its file, moved up to the file.
    fn load(&self, project: ProjectId) -> Result<(Project, Arc<IdSequence>), CodedError> {
        Ok((self.projects.project(project)?, self.catch_up(project)?))
    }

    /// Moves the id sequence above every stored id. Another process (a scan in the terminal while
    /// the app or an MCP server runs) may have written rows since this scanner was built; without
    /// this its ids would be handed out a second time and the snapshot would be refused.
    fn catch_up(&self, project: ProjectId) -> Result<Arc<IdSequence>, CodedError> {
        Ok(self.ids.of(project, self.store.next_free_ids(project)?))
    }

    /// Level 1 is complete and usable now; level 2 may take minutes. Tells so, runs the second
    /// pass and ends the job.
    fn finished(
        &self,
        principal: Principal,
        job: Job<Running>,
        (persisted, trigger, loading_before): (Persisted, AlertTrigger, Duration),
    ) -> JobResult {
        let loading = self.analyzer.pack_load_time_since(loading_before);
        let base = job.base().is_some();
        self.created(&persisted.snapshot, (loading, persisted.unchanged), base);
        self.mark_origin(persisted.snapshot.id, job.origin());
        // A base scan is an old state of the project: no alert, no point of a trend (ADR 0305).
        if !base {
            self.check_alerts(&persisted.snapshot, trigger);
        }
        let (snapshot, level2) = self.second_pass(
            principal,
            persisted.clone(),
            (job.token(), job.level2_wanted()),
        );
        if snapshot != persisted.snapshot {
            self.created(&snapshot, (loading, false), base);
        }
        let mut warnings = persisted.warnings;
        if level2.is_some() {
            self.recount_ambiguous(&snapshot, &mut warnings);
        }
        if !base {
            warnings.extend(self.history_steps(
                &job,
                &snapshot,
                level2.as_deref(),
                persisted.unchanged,
            ));
        }
        JobResult::Finished(job.finish(
            snapshot,
            level2.unwrap_or_default(),
            warnings,
            (persisted.paths, persisted.root, persisted.hold),
        ))
    }

    /// The steps after a scan of the history: the point of the trend and the report of the last
    /// scan, which a base scan does not touch (ADR 0305). Returns the warning of the report, if it could not be stored.
    fn history_steps(
        &self,
        job: &Job<Running>,
        snapshot: &Snapshot,
        level2: Option<&[LanguageReport]>,
        unchanged: bool,
    ) -> Option<ScanWarning> {
        self.record_trend(snapshot, unchanged, job.token());
        self.store_report(snapshot, job.origin(), level2, (!unchanged, false))
    }

    /// Level 1 counted the places that match several symbols (`RES-301`); level 2 checked many of
    /// them. The warning of the scan then tells the count of the stored snapshot, as the screens
    /// do, and no longer the one from before level 2. Its detail (share and names) was read from
    /// level 1 and goes. A store that cannot count, or fails to, leaves the warning as it is.
    fn recount_ambiguous(&self, snapshot: &Snapshot, warnings: &mut Vec<ScanWarning>) {
        let Ok(Some(places)) = self.store.ambiguous_places_of(snapshot.id) else {
            return;
        };
        let found = warnings
            .iter()
            .position(|warning| warning.code == ErrorCode::AmbiguousReference);
        let at = found.unwrap_or(0);
        if found.is_some() {
            warnings.remove(at);
        }
        if places > 0 {
            let warning = ScanWarning {
                code: ErrorCode::AmbiguousReference,
                count: places,
                detail: None,
            };
            warnings.insert(at, warning);
        }
    }

    /// Level 2 runs after level 1 is stored, so a cancel or a failure of it leaves level 1 as it
    /// is. Without the pass the snapshot is final and there is no level 2 report (`None`).
    fn second_pass(
        &self,
        principal: Principal,
        persisted: Persisted,
        (cancel, wanted): (&CancelToken, bool),
    ) -> (Snapshot, Option<Vec<LanguageReport>>) {
        match &self.level2 {
            Some(pass) if wanted => {
                let done = pass.run(&principal, &persisted.snapshot, &persisted.root, cancel);
                (done.snapshot, Some(done.reports))
            }
            _ => (persisted.snapshot, None),
        }
    }

    /// Whether `principal` may run the indexers of `project` now, without running anything.
    ///
    /// # Errors
    /// `NotPermitted`, `NotConfirmed`, or `Failed` if the project cannot be read. A scanner
    /// without a second pass cannot run level 2, which is `NotConfirmed`.
    pub fn level2_gate(
        &self,
        principal: &Principal,
        project: ProjectId,
        root: &FolderPath,
    ) -> Result<(), Skipped> {
        let pass = self.level2.as_ref().ok_or(Skipped::NotConfirmed)?;
        let project = self
            .projects
            .project(project)
            .map_err(|cause| Skipped::Failed(cause.code()))?;
        pass.authorize(principal, &project, root)
    }

    /// Runs the second pass on a snapshot that level 1 stored, stores the report and tells the
    /// event bus. It asks for the permission again when each indexer starts, so what the owner
    /// revokes before then holds. Level 1 stays as it is whatever happens.
    #[must_use]
    pub fn run_level2(&self, run: &Level2Run<'_>) -> Vec<LanguageReport> {
        let Some(pass) = &self.level2 else {
            return Vec::new();
        };
        let project = run.snapshot.project;
        let _lock = match self.lock_waiting(project, run.cancel) {
            Ok(lock) => lock,
            Err(cause) => {
                tracing::warn!(event = LOG_SCAN_LOCK_TAKEN, code = cause.code().id());
                return Vec::new();
            }
        };
        self.events
            .publish(&Event::Level2Started(Level2Started { project }));
        if let Err(cause) = self.catch_up(project_of_snapshot(run.snapshot.id)) {
            tracing::warn!(event = LOG_IDS_NOT_CAUGHT_UP, code = cause.code().id());
        }
        let done = pass.run_only(
            run.principal,
            (run.snapshot, run.root),
            run.cancel,
            run.only,
        );
        if done.snapshot != *run.snapshot {
            self.created(&done.snapshot, (Duration::ZERO, false), false);
        }
        // A failure to store is logged by `store_report`; the run itself has ended.
        self.store_report(
            &done.snapshot,
            run.origin,
            Some(&done.reports),
            (false, run.only.is_some()),
        );
        self.finished_level2(
            run.snapshot,
            tally(&done.reports),
            cancelled_reason(&done.reports),
        );
        done.reports
    }

    /// Stores that level 2 did not run for any language, with `outcome` for each (a skip reason
    /// such as `busy` or `paused`, or the code of a failure), and tells the event bus that the
    /// run is over.
    pub fn skip_level2(
        &self,
        snapshot: &Snapshot,
        origin: ScanOrigin,
        outcome: LanguageOutcome,
        only: Option<&LanguageId>,
    ) {
        let Some(pass) = &self.level2 else {
            return;
        };
        let lines: Vec<LanguageLine> = pass
            .languages_in(snapshot.project, only)
            .into_iter()
            .map(|language| LanguageLine {
                language: language.clone(),
                outcome,
                at: None,
            })
            .collect();
        let count = u32::try_from(lines.len()).unwrap_or(u32::MAX);
        let failed = matches!(outcome, LanguageOutcome::Failed(_));
        if let Some(step) = &self.reports
            && let Err(code) =
                step.store_lines(snapshot, origin, Some(lines), (false, only.is_some()))
        {
            tracing::warn!(event = LOG_REPORT_NOT_STORED, code = code.id());
        }
        let counts = if failed { (0, 0, count) } else { (0, count, 0) };
        let reason = match outcome {
            LanguageOutcome::Skipped(reason) => Some(reason),
            _ => None,
        };
        self.finished_level2(snapshot, counts, reason);
    }

    fn finished_level2(
        &self,
        snapshot: &Snapshot,
        (checked, skipped, failed): (u32, u32, u32),
        reason: Option<SkipReason>,
    ) {
        self.events.publish(&Event::Level2Finished(Level2Finished {
            project: snapshot.project,
            snapshot: snapshot.id,
            checked,
            skipped,
            failed,
            reason,
        }));
    }

    /// Stores the report of the scan. `flags` are `(changed, partial)` as `ReportStep::store` takes
    /// them. A failure is a warning of the scan, never the end of it.
    fn store_report(
        &self,
        snapshot: &Snapshot,
        origin: ScanOrigin,
        level2: Option<&[LanguageReport]>,
        flags: (bool, bool),
    ) -> Option<ScanWarning> {
        let step = self.reports.as_ref()?;
        let code = step.store(snapshot, origin, level2, flags).err()?;
        tracing::warn!(event = LOG_REPORT_NOT_STORED, code = code.id());
        Some(ScanWarning {
            code,
            count: 1,
            detail: None,
        })
    }

    /// Records the channel that started the scan next to its version. It is a label, not a
    /// result: if it cannot be stored the scan still stands, so the failure is only logged.
    fn mark_origin(&self, snapshot: SnapshotId, origin: ScanOrigin) {
        if let Err(error) = self.store.label_origin(snapshot, origin) {
            tracing::warn!(snapshot = snapshot.get(), code = error.code().id());
        }
    }

    /// Counts the figures that go into the point of the scan in `trend_points`: the drift (ADR 0219)
    /// and the convention check (issue #1457), for the final snapshot of a scan. A failure is
    /// logged and goes no further: the snapshot is written and the point has its other figures.
    fn record_trend(&self, snapshot: &Snapshot, unchanged: bool, cancel: &CancelToken) {
        if self.drift.is_none() && self.conventions.is_none() {
            return;
        }
        let project = match self.projects.project(snapshot.project) {
            Ok(project) => project,
            Err(error) => {
                tracing::warn!(event = LOG_TREND_NOT_STORED, code = error.code().id());
                return;
            }
        };
        let steps = [
            (
                LOG_DRIFT_NOT_STORED,
                self.drift
                    .as_ref()
                    .map(|step| step.run(&project, snapshot, unchanged).map(drop)),
            ),
            (
                LOG_CONVENTIONS_NOT_STORED,
                self.conventions
                    .as_ref()
                    .map(|step| step.run(&project, snapshot, unchanged, cancel)),
            ),
        ];
        for (event, done) in steps {
            if let Some(Err(error)) = done {
                tracing::warn!(event, code = error.code().id());
            }
        }
    }

    /// Runs the alert step on the snapshot that was just stored. A failure is logged and goes no
    /// further: the snapshot is written, and the next scan checks again.
    fn check_alerts(&self, snapshot: &Snapshot, trigger: AlertTrigger) {
        let Some(step) = &self.alerts else {
            return;
        };
        match step.run(snapshot, trigger) {
            Ok(report) => tracing::info!(
                event = LOG_ALERTS_CHECKED,
                checked = report.checked,
                baselines = report.baselines,
                raised = report.raised
            ),
            Err(error) => tracing::warn!(event = LOG_ALERT_STEP_FAILED, code = error.code().id()),
        }
    }

    /// Tells that a scan or a pass of level 2 ended with `snapshot`; `unchanged` if a scan found
    /// nothing changed and only confirmed it.
    fn created(&self, snapshot: &Snapshot, (pack_load, unchanged): (Duration, bool), base: bool) {
        self.events
            .publish(&Event::SnapshotCreated(SnapshotCreated {
                snapshot: snapshot.clone(),
                pack_load,
                unchanged,
                base,
            }));
    }

    fn fail(&self, job: Job<Failed>, project: ProjectId) -> JobResult {
        self.stopped(project, StopReason::Failed(job.code()));
        JobResult::Failed(job)
    }

    fn stopped(&self, project: ProjectId, reason: StopReason) {
        self.events
            .publish(&Event::ScanStopped(ScanStopped { project, reason }));
    }
}

/// What the second pass needs after level 1 is stored.
#[derive(Debug)]
pub struct Level2Run<'a> {
    /// The caller that asked for level 2.
    pub principal: &'a Principal,
    /// The snapshot level 1 stored.
    pub snapshot: &'a Snapshot,
    /// The folder with its files.
    pub root: &'a FolderPath,
    /// Stops the run.
    pub cancel: &'a CancelToken,
    /// The channel that started the scan.
    pub origin: ScanOrigin,
    /// The one language to check again; `None` checks every language with files.
    pub only: Option<&'a LanguageId>,
}

/// `Cancelled` if the run was cut off before it reached a language, so that the list of jobs
/// ends it as cancelled and not as finished or skipped.
fn cancelled_reason(reports: &[LanguageReport]) -> Option<SkipReason> {
    reports
        .iter()
        .any(|report| matches!(report.outcome, Level2Outcome::Skipped(Skipped::Cancelled)))
        .then_some(SkipReason::Cancelled)
}

/// Languages checked, skipped and failed.
fn tally(reports: &[LanguageReport]) -> (u32, u32, u32) {
    let (mut checked, mut skipped, mut failed) = (0, 0, 0);
    for report in reports {
        match &report.outcome {
            Level2Outcome::Checked { .. } => checked += 1,
            Level2Outcome::Skipped(Skipped::Failed(_)) => failed += 1,
            Level2Outcome::Skipped(_) => skipped += 1,
        }
    }
    (checked, skipped, failed)
}

/// What started the scan: the trigger of the job, but a project that lives in a Git repository
/// only changes through a fetch.
const fn trigger_of(source: &ProjectSource, started_by: AlertTrigger) -> AlertTrigger {
    match source {
        ProjectSource::Git { .. } => AlertTrigger::Fetch,
        ProjectSource::Folder(_) => started_by,
    }
}

impl ProjectScanner for Scanner {
    fn rescan_paths(
        &self,
        principal: &Principal,
        project: ProjectId,
        paths: &[String],
    ) -> Result<Rescanned, CodedError> {
        // A rescan asked for through MCP or the UI is level 1 only: it must not start the build tools
        // of the project. Level 2 runs with the scan of the command line (ADR 0033).
        match self.run(
            principal,
            Job::new(project, ScanMode::Incremental)
                .without_level2()
                .started_from(ScanOrigin::Mcp)
                .with_paths(paths),
        ) {
            JobResult::Finished(job) => Ok(Rescanned {
                snapshot: job.snapshot().clone(),
                paths: job.paths_report().clone(),
            }),
            JobResult::Failed(job) => Err(CodedError::new(job.code())),
            JobResult::Cancelled(_) => Err(CodedError::new(ErrorCode::ScanCancelled)),
        }
    }
}
