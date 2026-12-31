//! `codeskimr scan`: registers the source as a project and runs one full scan. The [`Session`] is
//! what watch mode scans again and again.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use crate::project_roots::ProjectRoots;
use codeskimr_application::access;
use codeskimr_application::cancel::CancelToken;
use codeskimr_application::config::Config;
use codeskimr_application::error::CodedError;
use codeskimr_application::events::{Event, EventBus};
use codeskimr_application::level2::{LanguageReport, Level2Outcome, Skipped};
use codeskimr_application::pipeline::Level2Run;
use codeskimr_application::pipeline::{Job, JobResult, Queued, Scanner};
use codeskimr_application::ports::{
    CodeStatistics, FileAnalyzer, JobRegister, LanguageOutcome, PathsReport, ProjectRepository,
    ProjectToolCheck, ScanWarning, SourceHold, StatisticsSetup,
};
use codeskimr_application::stage::StageKind;
use codeskimr_application::tools::ToolsView;
use codeskimr_cli::{
    GlobalOptions, LeftOutView, Level2Line, Level2Reason, ScanArgs, ScanSummary, StageLine,
    WarningLine,
};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{
    FolderPath, LanguageId, Permission, Principal, Project, ProjectId, ProjectSource, ScanMode,
    ScanOrigin, SkipReason, Snapshot,
};
use codeskimr_storage::SqliteStore;

use crate::config_files;
use crate::consts::{
    BASE_RATE_FILE_PREFIX, LEVEL2_THREAD_NAME, LOG_STATISTICS_FAILED, LOG_TOOL_CHECK_FAILED,
    STATISTICS_THREAD_NAME, WATCH_COUNT_IDLE_MS, WORK_RATE_FILE_PREFIX,
};
use crate::cpu_time::{process_cpu_time, seconds_since};
use crate::job_mirror::JobMirror;
use crate::level2_runs::{Level2Runs, RunLimits, RunSlot};
use crate::locations::Locations;
use crate::principal;
use crate::running::ScanGuard;
use crate::source_arg::{SourceError, SourceSpec, classify};
use crate::wiring::{
    Analysis, Secrets, build_analysis, index_runner, open_store, scanner_over, tool_checker,
};

/// Checks the source argument before anything is scanned or printed.
///
/// # Errors
/// [`SourceError`] (`PRJ-101`) if the argument is neither a folder nor a Git URL without secrets,
/// or if a credential is named for a folder; `PRJ-102` if the display name is invalid.
pub fn prepare(args: &ScanArgs) -> Result<SourceSpec, SourceError> {
    let spec = classify(&args.source, args.branch.as_deref())?;
    let spec = match &args.credential {
        Some(name) => spec.with_credential(name)?,
        None => spec,
    };
    match &args.name {
        Some(name) => spec.with_name(name),
        None => Ok(spec),
    }
}

/// A registered project with everything needed to scan it again and again.
pub struct Session {
    /// How many rescans of the watch mode have ended; a count that waits for quiet only runs if
    /// no newer rescan has ended.
    watch_scans: Arc<AtomicU64>,
    scanner: Scanner,
    analyzer: Arc<dyn FileAnalyzer>,
    tools: Arc<dyn ProjectToolCheck>,
    statistics: Arc<dyn CodeStatistics>,
    /// The store, to wait for the deletion of the snapshots a scan hid (ADR 0179).
    store: Arc<SqliteStore>,
    principal: Principal,
    project: Project,
    config: Config,
    events: EventBus,
    jobs: Arc<dyn JobRegister>,
    /// The folders of the project that the indexer of a language writes into, by language.
    build_folders: Vec<(LanguageId, Vec<String>)>,
    /// The secrets, for the fetch of a base that the clone lacks (ADR 0305).
    secrets: Arc<Secrets>,
    /// The file that counts the base scans of this session (ADR 0305, ADR 0315).
    rate_ledger: &'static str,
}

impl Session {
    /// The project that is scanned.
    #[must_use]
    pub const fn project(&self) -> &Project {
        &self.project
    }

    /// The configuration of this run.
    #[must_use]
    pub const fn config(&self) -> &Config {
        &self.config
    }

    /// The bus the scanner publishes on; whoever subscribes sees every scan of this session.
    #[must_use]
    pub const fn events(&self) -> &EventBus {
        &self.events
    }

    /// Checks the tools with `tools` instead of the ones this session was wired with.
    #[must_use]
    pub fn with_tools(mut self, tools: Arc<dyn ProjectToolCheck>) -> Self {
        self.tools = tools;
        self
    }

    /// Makes the base scans of this session scans of work states (ADR 0315): they count against
    /// `work.scans_per_hour` in a file of their own, so they never use up the base scans of the
    /// user, and they hide no base of the user, because the state is marked as work afterwards.
    #[must_use]
    pub fn for_work_states(mut self) -> Self {
        self.config.compare.base_scan_per_hour = self.config.work.scans_per_hour;
        self.config.compare.base_snapshots_kept = u32::MAX;
        self.rate_ledger = WORK_RATE_FILE_PREFIX;
        self
    }

    /// Checks the tools of the languages the new snapshot holds (ADR 0033, decision 8). A failure
    /// of the check never fails the scan: it is logged and the summary says nothing was checked.
    /// An incremental scan does not check (the tools do not change when a file is saved, and
    /// watch mode times the rescan, blueprint 16.1), the stored report of the last full scan stays.
    fn check_tools(&self, mode: ScanMode, base: bool) -> ToolsView {
        // A base scan checks nothing and stores no report: the report shows the project, not the
        // state of an earlier commit (ADR 0305).
        if mode == ScanMode::Incremental || base {
            return ToolsView::unchecked();
        }
        match self.tools.check(self.project.id) {
            Ok(report) => ToolsView::of(&report),
            Err(error) => {
                tracing::warn!(event = LOG_TOOL_CHECK_FAILED, code = error.code().id());
                ToolsView::unchecked()
            }
        }
    }

    /// Runs one scan in `mode` and reports what it found, with what the check of the tools found.
    ///
    /// # Errors
    /// The code of the failed stage, or `PRJ-303` if the scan was cancelled (nothing cancels it
    /// here).
    pub fn scan(&self, mode: ScanMode) -> Result<ScanSummary, CodedError> {
        let ran = self.run_registered(Job::new(self.project.id, mode).with_level2())?;
        // The program ends after this scan, so the numbers are counted before it does: otherwise
        // the first question of the statistics screen counts and stores them, which collides
        // with a scan that runs then (`STO-302`).
        self.count_statistics_now(&ran.snapshot);
        // The same for the snapshots that this scan hid: their deletion runs in the background and
        // would end with the program, so the file would keep their rows until the next scan.
        self.store.finish_sweeps();
        Ok(ran.summary)
    }

    /// Like [`Session::scan`], but level 1 only: no indexer starts.
    ///
    /// # Errors
    /// The same as [`Session::scan`].
    #[cfg(test)]
    pub fn scan_quick(&self, mode: ScanMode) -> Result<ScanSummary, CodedError> {
        self.run_job(
            Job::new(self.project.id, mode)
                .without_level2()
                .from_watcher(),
        )
    }

    /// A scan of level 1 only (no indexer starts), for the scans that watch mode repeats. Once
    /// the watch has been quiet for a while, the numbers of the statistics screen are counted in
    /// a thread of their own, so that the next question finds them without writing while a scan
    /// of another program runs. Counting right after each rescan would slow the next rescan down,
    /// so a newer rescan cancels the count that waits.
    ///
    /// # Errors
    /// The same as [`Session::scan`].
    pub fn scan_watched(&self, mode: ScanMode) -> Result<ScanSummary, CodedError> {
        let ran = self.run_registered(
            Job::new(self.project.id, mode)
                .without_level2()
                .from_watcher(),
        )?;
        let mine = self.watch_scans.fetch_add(1, Ordering::SeqCst) + 1;
        let pause = Duration::from_millis(WATCH_COUNT_IDLE_MS);
        self.count_statistics_after(&ran.snapshot, Some((pause, mine)));
        Ok(ran.summary)
    }

    /// An incremental scan of level 1 that looks for changes only in `paths` (the way MCP
    /// `rescan` with `paths` does), for the tests.
    ///
    /// # Errors
    /// The same as [`Session::scan`].
    #[cfg(test)]
    pub fn scan_paths(&self, paths: &[String]) -> Result<ScanSummary, CodedError> {
        self.run_job(
            Job::new(self.project.id, ScanMode::Incremental)
                .without_level2()
                .with_paths(paths),
        )
    }

    /// Like [`Session::scan`], but level 1 only, and it hands the token that cancels this scan to
    /// `on_token` before the scan starts, for the tests of the UI commands.
    ///
    /// # Errors
    /// The same as [`Session::scan`].
    #[cfg(test)]
    pub fn scan_with(
        &self,
        mode: ScanMode,
        on_token: impl FnOnce(CancelToken),
    ) -> Result<ScanSummary, CodedError> {
        let job = Job::new(self.project.id, mode).started_from(ScanOrigin::Browser);
        on_token(job.cancel_token());
        self.run_job(job)
    }

    /// Counts the numbers of the statistics screen for `snapshot` and waits for them. It runs
    /// after level 2, which the console scan runs inside the job and which changes the
    /// references. A failure is logged: the question that needs the numbers then counts them
    /// itself.
    fn count_statistics_now(&self, snapshot: &Snapshot) {
        let setup = StatisticsSetup {
            test_names: &self.config.conventions.test_folders,
            approximate: &self.config.ui.approximate_languages,
        };
        if let Err(error) = self.statistics.prepare(snapshot.id, setup) {
            tracing::warn!(event = LOG_STATISTICS_FAILED, code = error.code().id());
        }
    }

    /// Counts the numbers of the statistics screen for `snapshot` in a thread of their own, so
    /// that they are there when the screen opens (ADR 0091). The scan does not wait for them; a
    /// question that comes earlier waits for the same count. A failure is logged: the question
    /// then counts them itself and reports the failure.
    fn count_statistics(&self, snapshot: &Snapshot) {
        self.count_statistics_after(snapshot, None);
    }

    /// Like [`Session::count_statistics`]; with `idle` (the pause and the number of the watch
    /// rescan) the thread counts only if no newer rescan has ended after the pause.
    fn count_statistics_after(&self, snapshot: &Snapshot, idle: Option<(Duration, u64)>) {
        let statistics = Arc::clone(&self.statistics);
        let names = self.config.conventions.test_folders.clone();
        let approximate = self.config.ui.approximate_languages.clone();
        let id = snapshot.id;
        let scans = Arc::clone(&self.watch_scans);
        let spawned = std::thread::Builder::new()
            .name(STATISTICS_THREAD_NAME.to_owned())
            .spawn(move || {
                if let Some((pause, mine)) = idle {
                    std::thread::sleep(pause);
                    if scans.load(Ordering::SeqCst) != mine {
                        return;
                    }
                }
                let setup = StatisticsSetup {
                    test_names: &names,
                    approximate: &approximate,
                };
                if let Err(error) = statistics.prepare(id, setup) {
                    tracing::warn!(event = LOG_STATISTICS_FAILED, code = error.code().id());
                }
            });
        if spawned.is_err() {
            tracing::warn!(event = LOG_STATISTICS_FAILED);
        }
    }

    #[cfg(test)]
    fn run_job(&self, job: Job<Queued>) -> Result<ScanSummary, CodedError> {
        self.run_registered(job).map(|ran| ran.summary)
    }

    /// Runs the job and writes it into the job register meanwhile, so that the UI of another
    /// process shows it (ADR 0120). A scan of the browser is not written: the server that runs it
    /// shows it from memory.
    fn run_registered(&self, job: Job<Queued>) -> Result<Ran, CodedError> {
        let origin = job.origin();
        let mirror = (origin != ScanOrigin::Browser)
            .then(|| {
                JobMirror::begin(
                    &self.jobs,
                    &self.events,
                    (self.project.id, origin, job.mode()),
                    Some(job.cancel_token()),
                )
            })
            .flatten();
        let ran = self.run_ran(job);
        if let Some(mirror) = mirror {
            mirror.end(match &ran {
                Ok(done) => Ok(done.snapshot.id),
                Err(error) => Err(error.code()),
            });
        }
        ran
    }

    /// Runs a scan for the browser (`projects.add`, `projects.rescan`): level 1 now, and, if
    /// `run.level2` is set, level 2 in a background task after it (ADR 0072). The command returns
    /// with the summary of level 1; the guard of `running` stays until the task has ended, so
    /// the project counts as scanning until then.
    ///
    /// # Errors
    /// The same as [`Session::scan`], for level 1. Level 2 never fails the call.
    pub fn scan_in_browser(
        self,
        mode: ScanMode,
        run: BrowserRun,
    ) -> Result<BrowserScan, CodedError> {
        let job = Job::new(self.project.id, mode).started_from(ScanOrigin::Browser);
        let cancel = job.cancel_token();
        (run.on_token)(cancel.clone());
        let ran = self.run_ran(job)?;
        self.count_statistics(&ran.snapshot);
        let level2 = if run.level2 {
            self.start_level2(
                Level2Handoff {
                    snapshot: ran.snapshot,
                    root: ran.root,
                    _hold: ran.hold,
                    cancel,
                    only: run.language,
                },
                (run.guard, run.runs),
            )
        } else {
            Level2Start::NotRequested
        };
        Ok(BrowserScan {
            summary: ran.summary,
            level2,
        })
    }

    /// Asks for the permission, takes a place and continues in a task. Whatever stops it is stored
    /// as the report of the run: level 1 stays.
    fn start_level2(
        self,
        handoff: Level2Handoff,
        (guard, runs): (ScanGuard, Level2Runs),
    ) -> Level2Start {
        let origin = ScanOrigin::Browser;
        match self.take_place(&handoff, &runs) {
            Ok(slot) => self.spawn_level2(handoff, (guard, Place::Held(slot))),
            // No place is free now: the run waits for one in the queue (ADR 0223).
            Err(SkipReason::Busy) => {
                let waiting = Place::Queued(runs, self.level2_limits());
                self.spawn_level2(handoff, (guard, waiting))
            }
            Err(reason) => {
                self.scanner.skip_level2(
                    &handoff.snapshot,
                    origin,
                    LanguageOutcome::Skipped(reason),
                    handoff.only.as_ref(),
                );
                Level2Start::NotStarted(reason)
            }
        }
    }

    /// The checks before a run from the browser: the right and the consent (as `authorize_run`
    /// asks them), the master switch of the user configuration, then the place and the pause.
    fn take_place(
        &self,
        handoff: &Level2Handoff,
        runs: &Level2Runs,
    ) -> Result<RunSlot, SkipReason> {
        let gate = self
            .scanner
            .level2_gate(&self.principal, self.project.id, &handoff.root)
            .err()
            .map(|skipped| skipped.reason().unwrap_or(SkipReason::NotConfirmed));
        // The switch is read from the user configuration of this command, which the project file
        // cannot set; a confirmation alone does not start a run from the browser (ADR 0071,
        // decision 8).
        let switched_off = (!self.config.level2.enabled).then_some(SkipReason::NotConfirmed);
        if let Some(reason) = gate.or(switched_off) {
            return Err(reason);
        }
        runs.begin(self.project.id, self.level2_limits(), Instant::now())
    }

    fn level2_limits(&self) -> RunLimits {
        RunLimits {
            max_parallel: self.config.level2.max_parallel_runs,
            cooldown: Duration::from_secs(u64::from(self.config.level2.ui_cooldown_seconds)),
        }
    }

    fn spawn_level2(
        self,
        handoff: Level2Handoff,
        (guard, place): (ScanGuard, Place),
    ) -> Level2Start {
        let snapshot = handoff.snapshot.clone();
        let only = handoff.only.clone();
        let session = Arc::new(self);
        let worker = Arc::clone(&session);
        let spawned = std::thread::Builder::new()
            .name(LEVEL2_THREAD_NAME.to_owned())
            .spawn(move || {
                let Some(_slot) = worker.await_place(place, &guard, &handoff) else {
                    return;
                };
                let _guard = guard;
                let _ = worker.scanner.run_level2(&Level2Run {
                    principal: &worker.principal,
                    snapshot: &handoff.snapshot,
                    root: &handoff.root,
                    cancel: &handoff.cancel,
                    origin: ScanOrigin::Browser,
                    only: handoff.only.as_ref(),
                });
                // Level 2 replaced references, so the numbers are counted again (ADR 0091).
                worker.count_statistics(&handoff.snapshot);
            });
        if spawned.is_ok() {
            return Level2Start::Started;
        }
        // The thread did not start, so the report says that the run failed.
        session.scanner.skip_level2(
            &snapshot,
            ScanOrigin::Browser,
            LanguageOutcome::Failed(ErrorCode::UnexpectedInternalError),
            only.as_ref(),
        );
        Level2Start::NotStarted(SkipReason::Busy)
    }

    /// The place of a run of level 2: held already, or waited for in the queue. A wait that is
    /// cancelled stores the report "not run" and gives `None`.
    fn await_place(
        &self,
        place: Place,
        guard: &ScanGuard,
        handoff: &Level2Handoff,
    ) -> Option<RunSlot> {
        let (runs, limits) = match place {
            Place::Held(slot) => return Some(slot),
            Place::Queued(runs, limits) => (runs, limits),
        };
        let row = guard.show_level2_waiting(handoff.cancel.clone());
        let waited = runs.wait_for_place(self.project.id, limits, &handoff.cancel);
        match waited {
            Ok(slot) => {
                // The events of the run take the row over when it starts.
                if let Some(row) = row {
                    row.hand_over();
                }
                Some(slot)
            }
            Err(reason) => {
                if let Some(row) = row {
                    row.finish(Err(ErrorCode::ScanCancelled));
                }
                self.scanner.skip_level2(
                    &handoff.snapshot,
                    ScanOrigin::Browser,
                    LanguageOutcome::Skipped(reason),
                    handoff.only.as_ref(),
                );
                None
            }
        }
    }

    /// The folders that the indexer of `language` writes into; none if the pack names none.
    fn build_folders_of(&self, language: &LanguageId) -> &[String] {
        self.build_folders
            .iter()
            .find(|(id, _)| id == language)
            .map_or(&[], |(_, folders)| folders.as_slice())
    }

    /// The lines of the summary for the languages of the second pass.
    fn level2_lines(&self, reports: &[LanguageReport]) -> Vec<Level2Line> {
        reports
            .iter()
            .map(|report| level2_line(report, self.build_folders_of(&report.language)))
            .collect()
    }

    fn run_ran(&self, job: Job<Queued>) -> Result<Ran, CodedError> {
        let started = Instant::now();
        let progress = self.events.subscribe();
        let loading_before = self.analyzer.pack_load_time();
        let cpu_start = process_cpu_time();
        let mode = job.mode();
        let base = job.base().is_some();
        match self.scanner.run(&self.principal, job) {
            JobResult::Finished(job) => {
                let snapshot = job.snapshot();
                let loading = self.analyzer.pack_load_time_since(loading_before);
                let seconds = without_loading(started.elapsed(), loading);
                let summary = ScanSummary {
                    project: self.project.name.to_string(),
                    snapshot: snapshot.id.get(),
                    files: snapshot.stats.files,
                    symbols: snapshot.stats.symbols,
                    references: snapshot.stats.references,
                    seconds,
                    cpu_seconds: seconds_since(cpu_start),
                    pack_load_seconds: loading.as_secs_f64(),
                    stages: stage_lines(progress.try_iter(), self.project.id),
                    level2: self.level2_lines(job.level2()),
                    warnings: job.warnings().iter().map(warning_line).collect(),
                    left_out: left_out_view(job.paths_report()),
                    tools: self.check_tools(mode, base),
                };
                Ok(Ran {
                    summary,
                    snapshot: snapshot.clone(),
                    root: job.root().clone(),
                    hold: job.hold().clone(),
                })
            }
            JobResult::Failed(job) => Err(CodedError::new(job.code())),
            JobResult::Cancelled(_) => Err(CodedError::new(ErrorCode::ScanCancelled)),
        }
    }
}

/// Where the run of level 2 of a scan gets its place.
enum Place {
    /// A place that is taken already.
    Held(RunSlot),
    /// No place was free; the run waits for one, under these limits (ADR 0223).
    Queued(Level2Runs, RunLimits),
}

/// The time each stage of the scan of `project` took, in the order the stages run: the last report
/// of a stage carries its whole time. The bus carries the scans of every project, so the reports
/// of others are left out; a stage that did not report is left out too.
pub(crate) fn stage_lines(
    events: impl IntoIterator<Item = Event>,
    project: ProjectId,
) -> Vec<StageLine> {
    let mut last: BTreeMap<StageKind, u64> = BTreeMap::new();
    for event in events {
        if let Event::ScanProgressed(report) = event
            && report.project == project
        {
            last.insert(report.stage, report.elapsed_ms);
        }
    }
    last.into_iter()
        .map(|(stage, millis)| StageLine {
            stage: stage.label().to_owned(),
            seconds: Duration::from_millis(millis).as_secs_f64(),
        })
        .collect()
}

/// What a finished scan leaves for the caller.
struct Ran {
    summary: ScanSummary,
    snapshot: Snapshot,
    root: FolderPath,
    hold: SourceHold,
}

/// What the background task of level 2 works on.
struct Level2Handoff {
    snapshot: Snapshot,
    root: FolderPath,
    /// Keeps the shared clone in place until the task of level 2 has ended (issue #1985).
    _hold: SourceHold,
    cancel: CancelToken,
    /// The one language to check, `None` for all.
    only: Option<LanguageId>,
}

/// What the browser hands to a scan: the registry places and what the caller wants.
pub struct BrowserRun {
    /// Whether level 2 should follow level 1 (the command input `level2`).
    pub level2: bool,
    /// Limits level 2 to this language (the command input `language`).
    pub language: Option<LanguageId>,
    /// Receives the token that cancels the scan, and level 2 after it.
    pub on_token: Box<dyn FnOnce(CancelToken)>,
    /// Marks the project as scanning; it moves into the task of level 2.
    pub guard: ScanGuard,
    /// The registry of level 2 runs.
    pub runs: Level2Runs,
}

/// Whether level 2 follows a scan from the browser.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level2Start {
    /// A task runs the second pass now.
    Started,
    /// The caller asked for level 1 only.
    NotRequested,
    /// Level 2 did not start, for this reason; level 1 is stored.
    NotStarted(SkipReason),
}

/// The result of a scan from the browser.
#[derive(Debug)]
pub struct BrowserScan {
    /// What level 1 found.
    pub summary: ScanSummary,
    /// What became of level 2.
    pub level2: Level2Start,
}

/// The time of a scan without loading language packs (ADR 0059), so that it stays comparable
/// between runs that load different packs. Not below zero.
fn without_loading(elapsed: Duration, loading: Duration) -> f64 {
    elapsed.saturating_sub(loading).as_secs_f64()
}

/// The files the scan left out, as the summary shows them.
fn left_out_view(paths: &PathsReport) -> LeftOutView {
    LeftOutView::of(&paths.left_out, paths.left_out_more)
}

/// The line of the summary for one warning of the scan.
fn warning_line(warning: &ScanWarning) -> WarningLine {
    WarningLine {
        code: warning.code.id().to_owned(),
        count: warning.count,
        share_per_mille: warning.detail.as_ref().map(|detail| detail.share_per_mille),
        names: warning
            .detail
            .as_ref()
            .map(|detail| detail.names.clone())
            .unwrap_or_default(),
    }
}

/// The line of the summary for one language of the second pass.
fn level2_line(report: &LanguageReport, build_folders: &[String]) -> Level2Line {
    let language = report.language.to_string();
    match &report.outcome {
        Level2Outcome::Checked {
            files,
            stale,
            outside_scan,
            failed_workspaces,
            ..
        } => Level2Line {
            language,
            files: *files,
            stale: *stale,
            outside_scan: *outside_scan,
            failed_workspaces: *failed_workspaces,
            build_folders: build_folders.to_vec(),
            reason: None,
        },
        Level2Outcome::Skipped(why) => Level2Line {
            language,
            files: u64::default(),
            stale: u64::default(),
            outside_scan: u64::default(),
            failed_workspaces: u64::default(),
            build_folders: Vec::new(),
            reason: Some(reason_of(why)),
        },
    }
}

fn reason_of(skipped: &Skipped) -> Level2Reason {
    match skipped {
        Skipped::NotPermitted => Level2Reason::NotPermitted,
        Skipped::NotConfirmed => Level2Reason::NotConfirmed,
        Skipped::Unavailable(_) => Level2Reason::Unavailable,
        Skipped::NoProjectFile => Level2Reason::NoProjectFile,
        Skipped::Stale => Level2Reason::Stale,
        Skipped::Cancelled => Level2Reason::Cancelled,
        Skipped::TooLittleMaterial => Level2Reason::TooLittleMaterial,
        Skipped::Failed(code) => Level2Reason::Failed(code.id().to_owned()),
    }
}

/// Registers the source as a project and wires everything a scan needs.
///
/// # Errors
/// Any coded failure of the permission check, the configuration, the storage or the language packs.
pub fn open(
    spec: SourceSpec,
    global: &GlobalOptions,
    locations: &Locations,
    secrets: &Arc<Secrets>,
) -> Result<Session, CodedError> {
    open_on(
        principal::resolve(),
        spec,
        global,
        locations,
        (EventBus::new(), secrets),
    )
}

/// Like [`open`], but the scanner publishes on `events`, so that whoever listens to that bus (the
/// server's WebSocket) sees the progress.
///
/// # Errors
/// The same as [`open`].
pub fn open_on(
    principal: Principal,
    spec: SourceSpec,
    global: &GlobalOptions,
    locations: &Locations,
    (events, secrets): (EventBus, &Arc<Secrets>),
) -> Result<Session, CodedError> {
    access::require(&principal, Permission::RegisterProject)?;
    access::require(&principal, Permission::Scan)?;
    let defaults = config_files::load(locations, global, spec_folder(&spec.source))?;
    let store = open_store(locations, &defaults)?;
    let project = register(&store, spec)?;
    started(
        (principal, project),
        (&store, global, locations),
        (events, secrets),
    )
}

/// The session of a project that is already registered.
///
/// # Errors
/// `PRJ-201` if there is no such project, otherwise the same as [`open`].
pub fn reopen(
    principal: Principal,
    project: ProjectId,
    global: &GlobalOptions,
    locations: &Locations,
    (events, secrets): (EventBus, &Arc<Secrets>),
) -> Result<Session, CodedError> {
    let defaults = config_files::load(locations, global, None)?;
    let store = open_store(locations, &defaults)?;
    let project = store.project(project)?;
    started(
        (principal, project),
        (&store, global, locations),
        (events, secrets),
    )
}

/// The session of `project` over its own configuration (ADR 0255: for a Git project the local
/// project file), with the layers of that configuration stored.
fn started(
    (principal, project): (Principal, Project),
    (store, global, locations): (&Arc<SqliteStore>, &GlobalOptions, &Locations),
    (events, secrets): (EventBus, &Arc<Secrets>),
) -> Result<Session, CodedError> {
    let config = project_config(&project, global, locations)?;
    let project = with_layers(store, project, &config)?;
    session(
        principal,
        project,
        config,
        Wiring {
            store,
            locations,
            events,
            secrets,
        },
    )
}

/// The folder of a source that is not registered yet, whose `.codeskimr.toml` counts for the
/// settings the store is opened with: a folder source has one, a Git source none (its project
/// file is local and belongs to the project number it gets, ADR 0255).
fn spec_folder(source: &ProjectSource) -> Option<&std::path::Path> {
    match source {
        ProjectSource::Folder(folder) => Some(std::path::Path::new(folder.as_str())),
        ProjectSource::Git { .. } => None,
    }
}

/// The configuration a scan of `project` reads: its own `.codeskimr.toml`, for a Git project the
/// local file of the program in the data folder and never a file of the repository (ADR 0255).
pub(crate) fn project_config(
    project: &Project,
    global: &GlobalOptions,
    locations: &Locations,
) -> Result<Config, CodedError> {
    let dir = ProjectRoots::new(locations).file_dir(project);
    config_files::load(locations, global, Some(&dir))
}

/// What a session is built on.
struct Wiring<'a> {
    store: &'a std::sync::Arc<SqliteStore>,
    locations: &'a Locations,
    events: EventBus,
    secrets: &'a Arc<Secrets>,
}

fn session(
    principal: Principal,
    project: Project,
    config: Config,
    wiring: Wiring<'_>,
) -> Result<Session, CodedError> {
    access::require(&principal, Permission::Scan)?;
    let Wiring {
        store,
        locations,
        events,
        secrets,
    } = wiring;
    let analysis = build_analysis(&config, locations)?;
    let scanner = scanner_over(
        &analysis,
        (store, &config, locations),
        (events.clone(), secrets),
        None,
    );
    let tools = tool_checker(store, (locations, index_runner(locations, &config.level2)))?;
    let build_folders = writes_folders(&analysis);
    Ok(Session {
        build_folders,
        watch_scans: Arc::default(),
        scanner,
        analyzer: analysis.analyzer,
        tools,
        statistics: store.clone(),
        store: Arc::clone(store),
        jobs: store.clone(),
        principal,
        project,
        config,
        events,
        secrets: Arc::clone(secrets),
        rate_ledger: BASE_RATE_FILE_PREFIX,
    })
}

/// The folders that the indexer of each language writes into.
fn writes_folders(analysis: &Analysis) -> Vec<(LanguageId, Vec<String>)> {
    analysis
        .indexers
        .iter()
        .map(|(id, spec)| (id.clone(), spec.writes_folders.clone()))
        .collect()
}

/// Registers the source and runs one full scan.
///
/// The mode is always full: this is the first scan of a run. Watch mode continues from here with
/// incremental scans (`watch.rs`).
///
/// # Errors
/// Any coded failure of [`open`] or of the scan.
pub fn run(
    spec: SourceSpec,
    global: &GlobalOptions,
    locations: &Locations,
    secrets: &Arc<Secrets>,
) -> Result<ScanSummary, CodedError> {
    open(spec, global, locations, secrets)?.scan(ScanMode::Full)
}

/// The project with the layers of the configuration (ADR 0031); saved when they changed, so that
/// the read models of the next scan are built with them.
fn with_layers(
    store: &SqliteStore,
    mut project: Project,
    config: &Config,
) -> Result<Project, CodedError> {
    let layers = config.project_layers();
    if project.layers != layers {
        project.layers = layers;
        store.save_project(&project)?;
    }
    Ok(project)
}

/// The project of this source: the registered one, or a new one (one transaction in the store,
/// so concurrent scans of different sources never share an id).
///
/// A name the user chose (`--name`) also renames a project that is registered already.
fn register(store: &SqliteStore, spec: SourceSpec) -> Result<Project, CodedError> {
    let (name, named) = (spec.name.clone(), spec.named);
    let project = store.register_project(spec.name, spec.source)?;
    if named && project.name != name {
        return store.rename_project(project.id, name);
    }
    Ok(project)
}

#[cfg(test)]
mod stage_time_tests {
    use codeskimr_application::events::{Event, ScanProgressed};
    use codeskimr_application::stage::StageKind;
    use codeskimr_domain::ProjectId;

    use super::stage_lines;

    fn report(project: u64, stage: StageKind, elapsed_ms: u64) -> Event {
        Event::ScanProgressed(ScanProgressed {
            project: ProjectId::new(project),
            stage,
            done: 1,
            total: 1,
            elapsed_ms,
            step: None,
        })
    }

    fn seen(lines: &[codeskimr_cli::StageLine]) -> Vec<(&str, f64)> {
        lines
            .iter()
            .map(|line| (line.stage.as_str(), line.seconds))
            .collect()
    }

    #[test]
    fn the_last_report_of_a_stage_gives_its_time_in_the_order_of_the_stages() {
        let events = [
            report(1, StageKind::Persist, 4000),
            report(1, StageKind::Discover, 100),
            report(1, StageKind::Discover, 1500),
            report(1, StageKind::Analyze, 250),
        ];
        let lines = stage_lines(events, ProjectId::new(1));
        assert_eq!(
            seen(&lines),
            [("discover", 1.5), ("analyze", 0.25), ("persist", 4.0)]
        );
    }

    #[test]
    fn the_reports_of_another_project_and_other_events_are_left_out() {
        let events = [
            report(2, StageKind::Resolve, 9000),
            report(1, StageKind::Measure, 70),
        ];
        let lines = stage_lines(events, ProjectId::new(1));
        assert_eq!(seen(&lines), [("measure", 0.07)]);
        assert_eq!(
            stage_lines([], ProjectId::new(1)),
            Vec::<codeskimr_cli::StageLine>::new()
        );
    }
}

#[cfg(test)]
mod load_time_tests {
    use super::*;

    #[test]
    fn the_load_time_is_taken_out_of_the_scan_time_and_never_goes_below_zero() {
        let second = Duration::from_secs(1);
        assert!((without_loading(second * 3, second) - 2.0).abs() < f64::EPSILON);
        assert!(without_loading(second, second * 2).abs() < f64::EPSILON);
    }
}

#[path = "scan_base.rs"]
mod base;
pub(crate) use base::run_base;

#[cfg(test)]
#[path = "scan_base_tests.rs"]
mod base_tests;

#[cfg(test)]
#[path = "scan_hold_tests.rs"]
mod hold_tests;

#[cfg(test)]
#[path = "scan_statistics_tests.rs"]
mod statistics_tests;

#[cfg(test)]
#[path = "scan_project_config_tests.rs"]
mod project_config_tests;

#[cfg(test)]
mod build_folder_tests {
    use codeskimr_application::level2::{LanguageReport, Level2Outcome, Skipped};
    use codeskimr_domain::LanguageId;

    use super::level2_line;

    fn report(outcome: Level2Outcome) -> LanguageReport {
        LanguageReport {
            language: LanguageId::new("csharp").unwrap(),
            outcome,
        }
    }

    #[test]
    fn a_checked_language_carries_the_build_folders_and_a_skipped_one_does_not() {
        let folders = vec!["obj".to_owned(), "bin".to_owned()];
        let checked = report(Level2Outcome::Checked {
            files: 3,
            stale: 0,
            mapped: 10,
            dropped: 0,
            outside_scan: 0,
            failed_workspaces: 0,
        });
        assert_eq!(level2_line(&checked, &folders).build_folders, folders);
        let skipped = report(Level2Outcome::Skipped(Skipped::NotConfirmed));
        assert_eq!(
            level2_line(&skipped, &folders).build_folders,
            Vec::<String>::new()
        );
    }
}
