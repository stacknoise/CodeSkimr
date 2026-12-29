//! The list of the jobs of the server process (ADR 0123): scans of the app, runs of stage 2,
//! statistics queries and exports, in memory, with a state, progress and a way to stop them.
//!
//! The scans of other processes are rows of the job register (ADR 0120) and are not in this list;
//! `jobs.list` puts the two together. Nothing here names a path or a project's text.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    JobKind, JobRef, JobStatus, LanguageId, ProjectId, ScanOrigin, SkipReason, SnapshotId,
};

use crate::cancel::CancelToken;
use crate::consts::{JOB_PROGRESS_INTERVAL_MS, JOB_QUICK_MS, JOBS_ENDED_KEEP};
use crate::events::{Event, EventBus, JobChanged, JobProgressed};
use crate::stage::StageKind;

/// One job of the server as the screens see it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityRow {
    /// The number of the row in the list of the server.
    pub id: u64,
    /// What the job does.
    pub kind: JobKind,
    /// The project it works on.
    pub project: ProjectId,
    /// Where it stands.
    pub status: JobStatus,
    /// The stage of a scan that reports.
    pub stage: Option<StageKind>,
    /// The language a stage 2 run works on.
    pub language: Option<LanguageId>,
    /// All languages that the indexer run of a stage 2 row covers (one run, one row).
    pub languages: Vec<LanguageId>,
    /// Units done.
    pub done: u32,
    /// Units in total; zero while that is not known.
    pub total: u32,
    /// When the job started, in milliseconds since the Unix epoch.
    pub started_ms: i64,
    /// When it ended.
    pub ended_ms: Option<i64>,
    /// The code of a failure or of a cancellation.
    pub code: Option<ErrorCode>,
    /// The snapshot a finished scan wrote or confirmed.
    pub snapshot: Option<SnapshotId>,
    /// Whether the job can be asked to stop.
    pub cancelable: bool,
    /// Why a stage 2 run that was refused as a whole did not start.
    pub skip: Option<SkipReason>,
    /// What an AI code review is about (ADR 0257); none for the other jobs.
    pub review: Option<ReviewTag>,
}

/// What a row of an AI code review says about its review: the qualified name of the symbol, the
/// number that `symbols.review_ai_get` takes and, once the review is done, the number of its
/// findings. It holds no code and no text of the answer (ADR 0257 point 7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewTag {
    /// Qualified name of the symbol that is reviewed.
    pub symbol: String,
    /// The label of the kind of the symbol (`class`, `method`, `namespace` …), which the jump to
    /// the symbol needs.
    pub symbol_kind: String,
    /// The number of the review.
    pub review: u64,
    /// How many findings the finished review has.
    pub findings: Option<u32>,
}

#[derive(Debug, Clone)]
struct Slot {
    row: ActivityRow,
    token: Option<CancelToken>,
    announced_ms: i64,
}

#[derive(Debug, Default)]
struct State {
    next: u64,
    slots: BTreeMap<u64, Slot>,
    /// Closed jobs that ended at or before this time are hidden (`jobs.clear`).
    cleared_ms: i64,
    /// The token that stops the scan of a project, kept until its handle ends, so that a stage 2
    /// run that starts after the scan row is closed still gets it.
    scan_tokens: BTreeMap<u64, CancelToken>,
}

/// The list of the jobs of the server. Clones share it.
#[derive(Debug, Clone)]
pub struct Activity {
    state: Arc<Mutex<State>>,
    bus: EventBus,
    clock: fn() -> i64,
}

/// Holds an open job of the list. Ending it with [`JobHandle::finish`] closes the row; dropping
/// it without that closes the row as failed, so that a panic or an early return never leaves a
/// running row behind.
#[derive(Debug)]
pub struct JobHandle {
    activity: Activity,
    id: u64,
    token: Option<CancelToken>,
}

impl Activity {
    /// A list whose changes are announced on `bus`; `clock` gives the time in milliseconds since
    /// the Unix epoch.
    #[must_use]
    pub fn new(bus: EventBus, clock: fn() -> i64) -> Self {
        Self {
            state: Arc::new(Mutex::new(State::default())),
            bus,
            clock,
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Lets the list follow the events of scans and of stage 2, which have their own: it
    /// updates the row of a scan of the app and creates and closes the rows of stage 2.
    pub fn follow(&self, bus: &EventBus) {
        let activity = self.clone();
        bus.tap(move |event| activity.observe(event));
    }

    /// Opens a job. A job with a `token` can be asked to stop.
    #[must_use]
    pub fn begin(
        &self,
        kind: JobKind,
        project: ProjectId,
        token: Option<CancelToken>,
    ) -> JobHandle {
        self.begin_with(kind, project, token, JobStatus::Running)
    }

    /// Opens a job in the state `status`: `Waiting` for a job that waits for its turn (ADR 0223;
    /// `token` stops the wait and [`Activity::promote`] turns the row into a running one).
    #[must_use]
    pub fn begin_with(
        &self,
        kind: JobKind,
        project: ProjectId,
        token: Option<CancelToken>,
        status: JobStatus,
    ) -> JobHandle {
        let announced = {
            let mut state = self.lock();
            state.next += 1;
            let id = state.next;
            let now = (self.clock)();
            let mut row = running_row((id, kind, project), now, token.is_some());
            row.status = status;
            let event = changed(&row);
            if let (JobKind::Scan, Some(token), JobStatus::Running) = (kind, &token, status) {
                state.scan_tokens.insert(project.get(), token.clone());
            }
            state.slots.insert(
                id,
                Slot {
                    row,
                    token: token.clone(),
                    announced_ms: now,
                },
            );
            (id, event)
        };
        self.bus.publish(&announced.1);
        JobHandle {
            activity: self.clone(),
            id: announced.0,
            token,
        }
    }

    /// Turns a waiting row into a running one. With `keep_token` false the row loses the token
    /// that stopped the wait, so that the token of the work itself can be attached.
    pub fn promote(&self, id: u64, keep_token: bool) {
        let event = {
            let mut state = self.lock();
            let Some(slot) = state
                .slots
                .get_mut(&id)
                .filter(|slot| slot.row.status == JobStatus::Waiting)
            else {
                return;
            };
            slot.row.status = JobStatus::Running;
            if !keep_token {
                slot.token = None;
                slot.row.cancelable = false;
            }
            changed(&slot.row)
        };
        self.bus.publish(&event);
    }

    /// Gives the open jobs of `project` the token that stops them, once it exists (a scan has
    /// none when it starts).
    pub fn attach(&self, project: ProjectId, token: &CancelToken) {
        let mut state = self.lock();
        state.scan_tokens.insert(project.get(), token.clone());
        for slot in state.slots.values_mut() {
            let scanning = matches!(slot.row.kind, JobKind::Scan | JobKind::Level2);
            if scanning
                && slot.token.is_none()
                && slot.row.project == project
                && slot.row.status.is_open()
            {
                slot.token = Some(token.clone());
                slot.row.cancelable = true;
            }
        }
    }

    /// Asks the job to stop. `false` if there is no such open job or it cannot be stopped.
    #[must_use]
    pub fn cancel(&self, id: u64) -> bool {
        self.lock()
            .slots
            .get(&id)
            .filter(|slot| slot.row.status.is_open())
            .and_then(|slot| slot.token.as_ref())
            .is_some_and(|token| {
                token.cancel();
                true
            })
    }

    /// The open jobs and the closed ones that are still kept, newest first.
    #[must_use]
    pub fn list(&self) -> Vec<ActivityRow> {
        let state = self.lock();
        let mut rows: Vec<ActivityRow> = state
            .slots
            .values()
            .map(|slot| slot.row.clone())
            .filter(|row| row.ended_ms.is_none_or(|ended| ended > state.cleared_ms))
            .collect();
        rows.sort_by_key(|row| std::cmp::Reverse(row.id));
        rows
    }

    /// Forgets the closed jobs and hides the closed rows of the register that exist now.
    #[must_use]
    pub fn clear(&self) -> i64 {
        let now = (self.clock)();
        let mut state = self.lock();
        state.slots.retain(|_, slot| slot.row.status.is_open());
        state.cleared_ms = now;
        now
    }

    /// When the list was cleared last; closed rows that ended at or before it are hidden.
    #[must_use]
    pub fn cleared_ms(&self) -> i64 {
        self.lock().cleared_ms
    }

    /// Forgets the token of the scan of a row that is a scan; its stage 2 is over with it.
    fn release(&self, id: u64) {
        let mut state = self.lock();
        let scan = state
            .slots
            .get(&id)
            .filter(|slot| slot.row.kind == JobKind::Scan)
            .map(|slot| slot.row.project.get());
        if let Some(project) = scan {
            state.scan_tokens.remove(&project);
        }
    }

    fn update(&self, id: u64, change: impl FnOnce(&mut ActivityRow)) {
        let mut announce = None;
        {
            let mut state = self.lock();
            if let Some(slot) = state
                .slots
                .get_mut(&id)
                .filter(|slot| slot.row.status.is_open())
            {
                change(&mut slot.row);
                let now = (self.clock)();
                if now - slot.announced_ms >= JOB_PROGRESS_INTERVAL_MS {
                    slot.announced_ms = now;
                    announce = Some(Event::JobProgressed(JobProgressed {
                        job: JobRef::Server(id),
                        done: slot.row.done,
                        total: slot.row.total,
                    }));
                }
            }
        }
        if let Some(event) = announce {
            self.bus.publish(&event);
        }
    }

    fn close(
        &self,
        id: u64,
        status: JobStatus,
        code: Option<ErrorCode>,
        snapshot: Option<SnapshotId>,
    ) {
        let event = {
            let mut state = self.lock();
            let now = (self.clock)();
            let Some(slot) = state
                .slots
                .get_mut(&id)
                .filter(|slot| slot.row.status.is_open())
            else {
                return;
            };
            slot.row.status = status;
            slot.row.ended_ms = Some(now);
            slot.row.code = code;
            slot.row.snapshot = snapshot;
            slot.row.cancelable = false;
            slot.token = None;
            let event = changed(&slot.row);
            if is_quick(&slot.row) {
                state.slots.remove(&id);
            }
            forget_oldest(&mut state);
            event
        };
        self.bus.publish(&event);
    }

    /// The id of the open job of `kind` for `project`.
    fn open_of(&self, kind: JobKind, project: ProjectId) -> Option<u64> {
        self.lock()
            .slots
            .values()
            .find(|slot| {
                slot.row.kind == kind && slot.row.project == project && slot.row.status.is_open()
            })
            .map(|slot| slot.row.id)
    }

    /// Follows the events of scans and of stage 2 (see [`Activity::follow`]).
    fn observe(&self, event: &Event) {
        match event {
            Event::ScanProgressed(report) => {
                if let Some(id) = self.open_of(JobKind::Scan, report.project) {
                    self.update(id, |row| {
                        row.stage = Some(report.stage);
                        row.done = report.done;
                        row.total = report.total;
                    });
                }
            }
            Event::SnapshotCreated(created) => {
                if let Some(id) = self.open_of(JobKind::Scan, created.snapshot.project) {
                    self.close(id, JobStatus::Finished, None, Some(created.snapshot.id));
                }
            }
            Event::ScanStopped(stopped) => self.scan_stopped(stopped),
            Event::Level2Started(started) => {
                let id = self.level2_row(started.project);
                self.promote(id, true);
            }
            Event::Level2Progressed(progress) => self.level2_progressed(progress),
            Event::Level2Finished(done) => self.level2_finished(done),
            _ => {}
        }
    }

    /// A stopped scan ends its stage 2 row too: a run that was cut off has no `Level2Finished`.
    fn scan_stopped(&self, stopped: &crate::events::ScanStopped) {
        let (status, code) = match stopped.reason {
            crate::events::StopReason::Cancelled => (JobStatus::Cancelled, None),
            crate::events::StopReason::Failed(code) => (JobStatus::Failed, Some(code)),
        };
        for kind in [JobKind::Scan, JobKind::Level2] {
            if let Some(id) = self.open_of(kind, stopped.project) {
                self.close(id, status, code, None);
            }
        }
    }

    /// The open stage 2 row of `project`; one is opened if there is none, with the token of the
    /// scan that the run follows.
    fn level2_row(&self, project: ProjectId) -> u64 {
        self.open_of(JobKind::Level2, project).unwrap_or_else(|| {
            let token = self.lock().scan_tokens.get(&project.get()).cloned();
            let handle = self.begin(JobKind::Level2, project, token);
            let id = handle.id;
            handle.leave_open();
            id
        })
    }

    /// One run of an indexer is one row: a run for other languages than those of the open row
    /// ends that row (the indexer before it finished) and opens the next.
    /// The groups are compared as lists: the pass builds the group of a run in the same order for
    /// every message of that run, so equal runs compare equal.
    fn level2_progressed(&self, progress: &crate::events::Level2Progressed) {
        let mut id = self.level2_row(progress.project);
        let known = self.languages_of(id);
        if !known.is_empty() && known != progress.group {
            self.close(id, JobStatus::Finished, None, None);
            id = self.level2_row(progress.project);
        }
        self.update(id, |row| {
            row.language = Some(progress.language.clone());
            row.languages.clone_from(&progress.group);
        });
    }

    fn languages_of(&self, id: u64) -> Vec<LanguageId> {
        self.lock()
            .slots
            .get(&id)
            .map(|slot| slot.row.languages.clone())
            .unwrap_or_default()
    }

    /// Closes the row of a run that ended. A run that was refused as a whole has no row yet: it
    /// gets one that is closed at once, so the panel says that stage 2 did not run, and why.
    /// A project whose stage 2 is not active (not confirmed or not permitted) gets no row: there
    /// is nothing to report about a run that nobody wanted.
    fn level2_finished(&self, done: &crate::events::Level2Finished) {
        if self.open_of(JobKind::Level2, done.project).is_none()
            && matches!(
                done.reason,
                Some(SkipReason::NotConfirmed | SkipReason::NotPermitted)
            )
        {
            return;
        }
        let status = if done.reason == Some(SkipReason::Cancelled) {
            JobStatus::Cancelled
        } else if done.failed > 0 && done.checked == 0 {
            JobStatus::Failed
        } else if done.checked == 0 {
            JobStatus::Skipped
        } else {
            JobStatus::Finished
        };
        let id = self.level2_row(done.project);
        self.update(id, |row| row.skip = done.reason);
        self.close(id, status, None, Some(done.snapshot));
    }
}

/// Keeps at most `JOBS_ENDED_KEEP` closed jobs: the oldest ones go.
fn forget_oldest(state: &mut State) {
    let mut closed: Vec<u64> = state
        .slots
        .values()
        .filter(|slot| !slot.row.status.is_open())
        .map(|slot| slot.row.id)
        .collect();
    if closed.len() > JOBS_ENDED_KEEP {
        closed.sort_unstable();
        let surplus = closed.len() - JOBS_ENDED_KEEP;
        for id in closed.iter().take(surplus) {
            state.slots.remove(id);
        }
    }
}

/// The row of a job that has just started.
fn running_row(
    (id, kind, project): (u64, JobKind, ProjectId),
    now: i64,
    cancelable: bool,
) -> ActivityRow {
    ActivityRow {
        id,
        kind,
        project,
        status: JobStatus::Running,
        stage: None,
        language: None,
        languages: Vec::new(),
        done: 0,
        total: 0,
        started_ms: now,
        ended_ms: None,
        code: None,
        snapshot: None,
        cancelable,
        skip: None,
        review: None,
    }
}

/// A statistics query or an export that ended well, and fast: nothing to look at afterwards.
fn is_quick(row: &ActivityRow) -> bool {
    matches!(
        row.kind,
        JobKind::Stats | JobKind::Export | JobKind::Rules | JobKind::Sweep
    ) && row.status == JobStatus::Finished
        && row
            .ended_ms
            .is_some_and(|ended| ended - row.started_ms < JOB_QUICK_MS)
}

fn changed(row: &ActivityRow) -> Event {
    Event::JobChanged(JobChanged {
        job: JobRef::Server(row.id),
        kind: row.kind,
        project: row.project,
        origin: ScanOrigin::Browser,
        status: row.status,
        code: row.code,
        snapshot: row.snapshot,
    })
}

impl JobHandle {
    /// The number of the row.
    #[must_use]
    pub fn id(&self) -> u64 {
        self.id
    }

    /// Lets the handle go without closing the row: the events of the job close it.
    pub fn hand_over(self) {
        self.leave_open();
    }

    /// The waiting row starts to work (see [`Activity::promote`]).
    pub fn promote(&self, keep_token: bool) {
        self.activity.promote(self.id, keep_token);
    }

    /// Names the review that an AI review job is about.
    pub fn tag_review(&self, (symbol, kind): (&str, &str), review: u64) {
        self.activity.update(self.id, |row| {
            row.review = Some(ReviewTag {
                symbol: symbol.to_owned(),
                symbol_kind: kind.to_owned(),
                review,
                findings: None,
            });
        });
    }

    /// Reports how many findings the review has; call it before closing the job.
    pub fn set_findings(&self, findings: u32) {
        self.activity.update(self.id, |row| {
            if let Some(tag) = row.review.as_mut() {
                tag.findings = Some(findings);
            }
        });
    }

    /// Reports how far the job is; `total` 0 says that the amount is not known.
    pub fn step(&self, done: u32, total: u32) {
        self.activity.update(self.id, |row| {
            row.done = done;
            row.total = total;
        });
    }

    /// Whether the job was asked to stop. A job without a token cannot be.
    #[must_use]
    pub fn cancelled(&self) -> bool {
        self.token.as_ref().is_some_and(CancelToken::is_cancelled)
    }

    /// Closes the row: finished, or with the code that says why not; a cancellation is
    /// `JOB-102` (statistics, export) or `PRJ-303` (a scan).
    pub fn finish(self, outcome: Result<(), ErrorCode>) {
        let (status, code) = match outcome {
            Ok(()) => (JobStatus::Finished, None),
            Err(ErrorCode::JobCancelled | ErrorCode::ScanCancelled) => (JobStatus::Cancelled, None),
            Err(code) => (JobStatus::Failed, Some(code)),
        };
        self.activity.release(self.id);
        self.activity.close(self.id, status, code, None);
        self.leave_open();
    }

    /// Lets the handle go without closing the row: the events of the job close it.
    fn leave_open(mut self) {
        self.id = 0;
    }
}

impl Drop for JobHandle {
    fn drop(&mut self) {
        if self.id != 0 {
            self.activity.release(self.id);
            self.activity.close(
                self.id,
                JobStatus::Failed,
                Some(ErrorCode::UnexpectedInternalError),
                None,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use codeskimr_domain::{Level2Stage, ScanMode, SkipReason, Snapshot, SnapshotStats, Timestamp};

    use super::*;
    use crate::events::{
        Level2Finished, Level2Progressed, ScanProgressed, ScanStopped, StopReason,
    };

    thread_local! {
        static NOW: Cell<i64> = const { Cell::new(1_000) };
    }

    fn now() -> i64 {
        NOW.with(Cell::get)
    }

    fn advance(ms: i64) {
        NOW.with(|time| time.set(time.get() + ms));
    }

    fn project() -> ProjectId {
        ProjectId::new(3)
    }

    fn list() -> (Activity, EventBus) {
        let bus = EventBus::new();
        let activity = Activity::new(bus.clone(), now);
        activity.follow(&bus);
        (activity, bus)
    }

    fn progress(done: u32) -> Event {
        Event::ScanProgressed(ScanProgressed {
            project: project(),
            stage: StageKind::Analyze,
            done,
            total: 10,
            elapsed_ms: 1,
            step: None,
        })
    }

    #[test]
    fn a_scan_of_the_app_follows_its_events_and_ends_with_the_snapshot() {
        let (activity, bus) = list();
        let token = CancelToken::new();
        let handle = activity.begin(JobKind::Scan, project(), Some(token));
        bus.publish(&progress(4));
        let row = &activity.list()[0];
        assert_eq!(
            (row.status, row.done, row.total),
            (JobStatus::Running, 4, 10)
        );
        assert_eq!(row.stage, Some(StageKind::Analyze));
        assert!(row.cancelable);

        let snapshot = Snapshot {
            id: SnapshotId::new(9),
            project: project(),
            commit: None,
            created: Timestamp(1000),
            mode: ScanMode::Full,
            stats: SnapshotStats::default(),
        };
        bus.publish(&Event::SnapshotCreated(crate::events::SnapshotCreated {
            snapshot,
            pack_load: std::time::Duration::ZERO,
            unchanged: false,
            base: false,
        }));
        drop(handle);
        let row = &activity.list()[0];
        assert_eq!(row.status, JobStatus::Finished);
        assert_eq!(row.snapshot, Some(SnapshotId::new(9)));
        assert!(!row.cancelable);
    }

    #[test]
    fn a_cancelled_or_failed_scan_ends_as_the_stop_event_says() {
        let (activity, bus) = list();
        let first = activity.begin(JobKind::Scan, project(), None);
        bus.publish(&Event::ScanStopped(ScanStopped {
            project: project(),
            reason: StopReason::Cancelled,
        }));
        drop(first);
        let second = activity.begin(JobKind::Scan, project(), None);
        bus.publish(&Event::ScanStopped(ScanStopped {
            project: project(),
            reason: StopReason::Failed(ErrorCode::ParseTimeout),
        }));
        drop(second);
        let rows = activity.list();
        assert_eq!(rows[0].status, JobStatus::Failed);
        assert_eq!(rows[0].code, Some(ErrorCode::ParseTimeout));
        assert_eq!(rows[1].status, JobStatus::Cancelled);
    }

    #[test]
    fn a_handle_that_goes_without_a_result_closes_its_row_as_failed() {
        let (activity, _bus) = list();
        drop(activity.begin(JobKind::Stats, project(), None));
        let row = &activity.list()[0];
        assert_eq!(row.status, JobStatus::Failed);
        assert_eq!(row.code, Some(ErrorCode::UnexpectedInternalError));
    }

    #[test]
    fn a_finished_job_is_finished_and_a_cancellation_is_quiet() {
        let (activity, _bus) = list();
        activity
            .begin(JobKind::Scan, project(), None)
            .finish(Ok(()));
        activity
            .begin(JobKind::Stats, project(), None)
            .finish(Err(ErrorCode::JobCancelled));
        let rows = activity.list();
        assert_eq!((rows[0].status, rows[0].code), (JobStatus::Cancelled, None));
        assert_eq!(rows[1].status, JobStatus::Finished);
    }

    fn progressed_for(language: &str, group: &[&str]) -> Event {
        Event::Level2Progressed(Level2Progressed {
            project: project(),
            language: LanguageId::new(language).unwrap(),
            group: group
                .iter()
                .map(|id| LanguageId::new(*id).unwrap())
                .collect(),
            stage: Level2Stage::Running,
        })
    }

    #[test]
    fn every_indexer_run_is_its_own_stage_2_row_with_all_its_languages() {
        let (activity, bus) = list();
        let shared = ["typescript", "javascript", "tsx"];
        bus.publish(&progressed_for("rust", &["rust"]));
        bus.publish(&progressed_for("typescript", &shared));
        bus.publish(&progressed_for("typescript", &shared));
        let rows = activity.list();
        let level2: Vec<&ActivityRow> = rows
            .iter()
            .filter(|row| row.kind == JobKind::Level2)
            .collect();
        assert_eq!(level2.len(), 2, "one row for each run");
        let ids = |row: &ActivityRow| -> Vec<String> {
            row.languages.iter().map(ToString::to_string).collect()
        };
        let (first, second) = (level2[1], level2[0]);
        assert_eq!(first.status, JobStatus::Finished);
        assert_eq!(ids(first), vec!["rust"]);
        assert_eq!(second.status, JobStatus::Running);
        assert_eq!(ids(second), shared);
    }

    #[test]
    fn a_waiting_row_is_open_and_runs_after_its_promotion() {
        let (activity, _bus) = list();
        let token = CancelToken::new();
        let handle = activity.begin_with(
            JobKind::Scan,
            project(),
            Some(token.clone()),
            JobStatus::Waiting,
        );
        assert_eq!(activity.list()[0].status, JobStatus::Waiting);
        assert!(activity.cancel(handle.id()), "a waiting row can be stopped");
        assert!(token.is_cancelled());
        handle.promote(false);
        let row = &activity.list()[0];
        assert_eq!(row.status, JobStatus::Running);
        assert!(!row.cancelable, "the token of the work is attached later");
    }

    #[test]
    fn stage_2_gets_a_row_when_it_reports_and_closes_it_when_it_ends() {
        let (activity, bus) = list();
        let scan = activity.begin(JobKind::Scan, project(), Some(CancelToken::new()));
        bus.publish(&level2_progressed());
        let rows = activity.list();
        let level2 = rows.iter().find(|row| row.kind == JobKind::Level2).unwrap();
        assert_eq!(level2.status, JobStatus::Running);
        assert_eq!(
            level2.language.as_ref().map(ToString::to_string),
            Some(String::from("rust"))
        );
        assert!(
            level2.cancelable,
            "it is stopped with the token of the scan"
        );

        bus.publish(&Event::Level2Finished(Level2Finished {
            project: project(),
            snapshot: SnapshotId::new(2),
            checked: 1,
            skipped: 0,
            failed: 0,
            reason: None,
        }));
        drop(scan);
        let rows = activity.list();
        let level2 = rows.iter().find(|row| row.kind == JobKind::Level2).unwrap();
        assert_eq!(level2.status, JobStatus::Finished);
    }

    fn finished(checked: u32, skipped: u32, reason: Option<SkipReason>) -> Event {
        Event::Level2Finished(Level2Finished {
            project: project(),
            snapshot: SnapshotId::new(2),
            checked,
            skipped,
            failed: 0,
            reason,
        })
    }

    #[test]
    fn stage_2_shows_as_running_from_its_start_before_it_names_a_language() {
        let (activity, bus) = list();
        bus.publish(&Event::Level2Started(crate::events::Level2Started {
            project: project(),
        }));
        let rows = activity.list();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].kind, JobKind::Level2);
        assert_eq!(rows[0].status, JobStatus::Running);
        assert_eq!(rows[0].language, None);
        bus.publish(&finished(1, 0, None));
        assert_eq!(activity.list()[0].status, JobStatus::Finished);
    }

    #[test]
    fn a_refused_stage_2_run_shows_as_skipped_with_its_reason() {
        let (activity, bus) = list();
        bus.publish(&finished(0, 2, Some(SkipReason::Paused)));
        let rows = activity.list();
        assert_eq!(rows.len(), 1, "a run that never started still has a row");
        assert_eq!(rows[0].kind, JobKind::Level2);
        assert_eq!(rows[0].status, JobStatus::Skipped);
        assert_eq!(rows[0].skip, Some(SkipReason::Paused));
        assert!(rows[0].ended_ms.is_some());
        assert!(!rows[0].cancelable);
    }

    #[test]
    fn a_run_refused_because_stage_2_is_not_active_leaves_no_row() {
        for reason in [SkipReason::NotConfirmed, SkipReason::NotPermitted] {
            let (activity, bus) = list();
            bus.publish(&finished(0, 2, Some(reason)));
            assert_eq!(activity.list().len(), 0);
        }
    }

    #[test]
    fn a_stage_2_run_that_was_cut_off_ends_as_cancelled_not_as_skipped() {
        for checked in [0, 1] {
            let (activity, bus) = list();
            bus.publish(&Event::Level2Started(crate::events::Level2Started {
                project: project(),
            }));
            bus.publish(&finished(checked, 1, Some(SkipReason::Cancelled)));
            let row = &activity.list()[0];
            assert_eq!(row.status, JobStatus::Cancelled);
            assert_eq!(row.skip, Some(SkipReason::Cancelled));
        }
    }

    #[test]
    fn a_started_run_that_checked_nothing_ends_as_skipped() {
        let (activity, bus) = list();
        bus.publish(&Event::Level2Started(crate::events::Level2Started {
            project: project(),
        }));
        bus.publish(&finished(0, 1, None));
        assert_eq!(activity.list()[0].status, JobStatus::Skipped);
    }

    #[test]
    fn only_a_job_with_a_token_can_be_asked_to_stop_and_only_while_it_is_open() {
        let (activity, _bus) = list();
        let token = CancelToken::new();
        let stoppable = activity.begin(JobKind::Export, project(), Some(token.clone()));
        let fixed = activity.begin(JobKind::Stats, project(), None);
        assert!(activity.cancel(stoppable.id()));
        assert!(token.is_cancelled());
        assert!(stoppable.cancelled());
        assert!(!activity.cancel(fixed.id()));
        assert!(!activity.cancel(999));
        stoppable.finish(Err(ErrorCode::JobCancelled));
        assert!(!activity.cancel(1));
    }

    #[test]
    fn the_token_that_comes_later_is_given_to_the_open_jobs_of_the_project() {
        let (activity, _bus) = list();
        let scan = activity.begin(JobKind::Scan, project(), None);
        assert!(!activity.list()[0].cancelable);
        let token = CancelToken::new();
        activity.attach(project(), &token);
        assert!(activity.list()[0].cancelable);
        assert!(activity.cancel(scan.id()));
        assert!(token.is_cancelled());
    }

    #[test]
    fn progress_is_announced_at_most_every_interval() {
        let (activity, bus) = list();
        let seen = bus.subscribe();
        let handle = activity.begin(JobKind::Stats, project(), None);
        handle.step(1, 12);
        advance(JOB_PROGRESS_INTERVAL_MS);
        handle.step(2, 12);
        handle.step(3, 12);
        let announced: Vec<(u32, u32)> = seen
            .try_iter()
            .filter_map(|event| match event {
                Event::JobProgressed(progressed) => Some((progressed.done, progressed.total)),
                _ => None,
            })
            .collect();
        assert_eq!(announced, vec![(2, 12)]);
        assert_eq!(activity.list()[0].done, 3, "every step is kept");
        handle.finish(Ok(()));
    }

    #[test]
    fn only_the_newest_closed_jobs_stay_and_clearing_forgets_the_closed_ones() {
        let (activity, _bus) = list();
        for _ in 0..(JOBS_ENDED_KEEP + 5) {
            activity
                .begin(JobKind::Scan, project(), None)
                .finish(Ok(()));
        }
        let open = activity.begin(JobKind::Scan, project(), None);
        assert_eq!(activity.list().len(), JOBS_ENDED_KEEP + 1);
        assert_eq!(activity.list().last().unwrap().id, 6, "the oldest went");
        advance(5);
        let at = activity.clear();
        assert_eq!(activity.list().len(), 1, "the open one stays");
        assert_eq!(activity.cleared_ms(), at);
        advance(1);
        open.finish(Ok(()));
        assert_eq!(
            activity.list().len(),
            1,
            "a job that ends after the clearing is shown"
        );
    }

    #[test]
    fn the_changes_of_the_state_are_announced_with_the_id_of_the_server() {
        let (activity, bus) = list();
        let seen = bus.subscribe();
        activity
            .begin(JobKind::Export, project(), None)
            .finish(Ok(()));
        let states: Vec<(JobRef, JobStatus)> = seen
            .try_iter()
            .filter_map(|event| match event {
                Event::JobChanged(changed) => Some((changed.job, changed.status)),
                _ => None,
            })
            .collect();
        assert_eq!(
            states,
            vec![
                (JobRef::Server(1), JobStatus::Running),
                (JobRef::Server(1), JobStatus::Finished)
            ]
        );
    }

    #[test]
    fn a_quick_statistics_query_or_export_leaves_no_closed_row() {
        let (activity, _bus) = list();
        activity
            .begin(JobKind::Stats, project(), None)
            .finish(Ok(()));
        assert_eq!(activity.list().len(), 0);
        let slow = activity.begin(JobKind::Export, project(), None);
        advance(JOB_QUICK_MS);
        slow.finish(Ok(()));
        assert_eq!(activity.list().len(), 1);
        activity
            .begin(JobKind::Stats, project(), None)
            .finish(Err(ErrorCode::UnexpectedInternalError));
        assert_eq!(activity.list().len(), 2, "a failure is always kept");
    }

    #[test]
    fn a_quick_judgement_of_the_rules_leaves_no_closed_row_and_a_slow_one_stays() {
        let (activity, _bus) = list();
        activity
            .begin(JobKind::Rules, project(), None)
            .finish(Ok(()));
        assert_eq!(activity.list().len(), 0);
        let slow = activity.begin(JobKind::Rules, project(), None);
        advance(JOB_QUICK_MS);
        slow.finish(Ok(()));
        assert_eq!(activity.list().len(), 1);
    }

    fn snapshot_created() -> Event {
        Event::SnapshotCreated(crate::events::SnapshotCreated {
            snapshot: Snapshot {
                id: SnapshotId::new(9),
                project: project(),
                commit: None,
                created: Timestamp(1000),
                mode: ScanMode::Full,
                stats: SnapshotStats::default(),
            },
            pack_load: std::time::Duration::ZERO,
            unchanged: false,
            base: false,
        })
    }

    fn level2_progressed() -> Event {
        progressed_for("rust", &["rust"])
    }

    #[test]
    fn stage_2_after_the_snapshot_still_stops_with_the_token_of_the_scan() {
        let (activity, bus) = list();
        let token = CancelToken::new();
        let scan = activity.begin(JobKind::Scan, project(), Some(token.clone()));
        bus.publish(&snapshot_created());
        bus.publish(&level2_progressed());
        let level2 = activity
            .list()
            .into_iter()
            .find(|row| row.kind == JobKind::Level2)
            .unwrap();
        assert!(level2.cancelable);
        assert!(activity.cancel(level2.id));
        assert!(token.is_cancelled());
        // The cut-off run has no `Level2Finished`; the stop of the scan ends its row.
        bus.publish(&Event::ScanStopped(ScanStopped {
            project: project(),
            reason: StopReason::Cancelled,
        }));
        assert!(activity.list().iter().all(|row| !row.status.is_open()));
        drop(scan);
    }

    #[test]
    fn attaching_a_scan_token_leaves_the_tokens_of_other_jobs_alone() {
        let (activity, _bus) = list();
        let export_token = CancelToken::new();
        let export = activity.begin(JobKind::Export, project(), Some(export_token.clone()));
        let scan = activity.begin(JobKind::Scan, project(), None);
        let scan_token = CancelToken::new();
        activity.attach(project(), &scan_token);
        assert!(activity.cancel(export.id()));
        assert!(export_token.is_cancelled() && !scan_token.is_cancelled());
        assert!(activity.cancel(scan.id()));
        assert!(scan_token.is_cancelled());
    }

    #[test]
    fn the_token_of_a_scan_is_forgotten_when_its_handle_ends_either_way() {
        let (activity, _bus) = list();
        let finished = activity.begin(JobKind::Scan, project(), Some(CancelToken::new()));
        finished.finish(Ok(()));
        assert_eq!(activity.lock().scan_tokens.len(), 0);
        let dropped = activity.begin(JobKind::Scan, project(), Some(CancelToken::new()));
        drop(dropped);
        assert_eq!(activity.lock().scan_tokens.len(), 0);
    }
}
