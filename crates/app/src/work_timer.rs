//! The timer behind the polling of the remotes of the projects for the work of agents (ADR 0315).
//!
//! The timer starts only if `work.enabled` is on; with the area off no thread runs and nothing is
//! asked. A round looks at every Git project that already has its clone (before the first scan
//! there is nothing to ask), polls the sources that are due and sets the next time from the plan of
//! the source.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::config::Work;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    Clock, ForkPoint, WorkNotable, WorkNotables, WorkRemote, WorkScanner, WorkSignals, WorkStore,
};
use codeskimr_application::work_gate::PollGate;
use codeskimr_application::work_scan::{StateReader, with_waiting};
use codeskimr_application::work_source::{FetchedTip, PollPorts, WorkSource};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{BranchPattern, CommitHash, ProjectId, ProjectSource, Timestamp, WorkId};
use codeskimr_screens::work_changes::newest_commit;

use crate::clock::SystemClock;
use crate::consts::{
    WORK_BRANCH_PATTERN, WORK_NOTABLES_PER_ROUND, WORK_SCAN_ATTEMPTS, WORK_SECONDS_PER_DAY,
    WORK_TIMER_THREAD_NAME, WORK_TIMER_TICK,
};

/// What a round of the timer asks of the world around it.
pub(crate) trait WorkWorld: Send + Sync {
    /// The projects with their sources.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn projects(&self) -> Result<Vec<(ProjectId, ProjectSource)>, CodedError>;

    /// Whether the source has its clone on this machine; only then there is something to ask.
    fn has_clone(&self, source: &ProjectSource) -> bool;

    /// The remote of a source with a clone.
    fn remote<'a>(&'a self, source: &'a ProjectSource) -> Box<dyn WorkRemote + 'a>;
}

/// The ports the timer works with besides the world around it.
pub(crate) struct TimerPorts {
    pub store: Arc<dyn WorkStore>,
    pub scanner: Arc<dyn WorkScanner>,
    pub signals: Arc<dyn WorkSignals>,
    pub notables: Arc<dyn WorkNotables>,
}

impl TimerPorts {
    /// A round over these ports, the `world`, the settings and the gate of the machine.
    fn round<'a>(
        &'a self,
        world: &'a dyn WorkWorld,
        (config, pattern): (&'a Work, &'a BranchPattern),
        gate: &'a PollGate,
    ) -> Round<'a> {
        Round {
            world,
            store: &*self.store,
            scanner: &*self.scanner,
            signals: &*self.signals,
            notables: &*self.notables,
            clock: &SystemClock,
            config,
            pattern,
            gate,
        }
    }
}

/// What one round needs besides the state of the sources.
pub(crate) struct Round<'a> {
    pub world: &'a dyn WorkWorld,
    pub store: &'a dyn WorkStore,
    pub scanner: &'a dyn WorkScanner,
    pub signals: &'a dyn WorkSignals,
    pub notables: &'a dyn WorkNotables,
    pub clock: &'a dyn Clock,
    pub config: &'a Work,
    pub pattern: &'a BranchPattern,
    pub gate: &'a PollGate,
}

/// The plan of one source and when it is due next.
struct Slot {
    source: WorkSource,
    due: Instant,
    /// The tips that were fetched but not yet made a state (ADR 0315).
    waiting: Vec<FetchedTip>,
    /// How often the scan of the tip of a work failed, with the commit it was about.
    tries: HashMap<WorkId, (String, u32)>,
    /// Whether the source stopped polling after a refused login, as last told to the signals.
    stopped: bool,
    /// The ended works whose refs were removed from the clone.
    forgotten: HashSet<WorkId>,
    /// The ended works whose marks were deleted. Kept in memory only: after a restart the delete
    /// runs once more, which does no harm.
    marks_gone: HashSet<WorkId>,
    /// How often the scan of the fork commit of a work failed; at `WORK_SCAN_ATTEMPTS` it is not
    /// tried again. Kept in memory only: a restart gives a work new tries.
    fork_tries: HashMap<WorkId, u32>,
    /// The commit of the state whose count of what stands out failed, per work: it is not tried
    /// again until the work has a newer state.
    notable_failed: HashMap<WorkId, CommitHash>,
}

impl Slot {
    /// Counts a failed scan for each broken tip and drops the ones that failed
    /// `WORK_SCAN_ATTEMPTS` times for the same commit; the others are tried again.
    fn give_up_on(&mut self, broken: &[FetchedTip]) {
        self.tries
            .retain(|work, _| broken.iter().any(|tip| tip.work == *work));
        for tip in broken {
            let tries = self.tries.entry(tip.work).or_default();
            if tries.0 == tip.commit {
                tries.1 = tries.1.saturating_add(1);
            } else {
                *tries = (tip.commit.clone(), 1);
            }
            if tries.1 >= WORK_SCAN_ATTEMPTS {
                self.waiting.retain(|waiting| waiting.work != tip.work);
                self.tries.remove(&tip.work);
            }
        }
    }
}

/// The state of the sources between two rounds.
#[derive(Default)]
pub(crate) struct Slots(HashMap<ProjectId, Slot>);

impl Round<'_> {
    /// Polls every source of `projects` that has a clone and is due at `now`.
    pub(crate) fn run(
        &self,
        slots: &mut Slots,
        (projects, now): (&[(ProjectId, ProjectSource)], Instant),
        cancel: &CancelToken,
    ) {
        for (project, source) in projects {
            if cancel.is_cancelled() {
                break;
            }
            if !self.world.has_clone(source) {
                continue;
            }
            let slot = slots
                .0
                .entry(*project)
                .or_insert_with(|| self.new_slot(*project, now));
            self.resume_if_asked(slot, *project, now);
            if now >= slot.due {
                self.poll_one(slot, (*project, source), (now, cancel));
            }
        }
    }

    /// Makes states of the tips of a poll and of the ones that still wait; what fails or does not
    /// fit into the hour waits for the next poll.
    fn read_states(
        &self,
        slot: &mut Slot,
        (project, fresh): (ProjectId, &[FetchedTip]),
        cancel: &CancelToken,
    ) {
        let tips = with_waiting(fresh, std::mem::take(&mut slot.waiting));
        if tips.is_empty() {
            return;
        }
        let reader = StateReader {
            scanner: self.scanner,
            store: self.store,
            keep: self.config.states_kept,
        };
        let read = reader.read(project, &tips, cancel);
        tracing::debug!(
            scanned = read.scanned,
            failed = read.failed,
            expire_failed = read.expire_failed,
            thread = WORK_TIMER_THREAD_NAME
        );
        slot.waiting = read.waiting;
        slot.give_up_on(&read.broken);
    }

    /// A source that has not polled yet. What the signals still say about the project is from an
    /// earlier run of the program (a stop, a request to resume), so it is cleared: this source
    /// starts polling, and the next stop is reported anew.
    fn new_slot(&self, project: ProjectId, now: Instant) -> Slot {
        let cleared = self.signals.set_stopped(project, false).is_ok();
        let forgotten = self.signals.take_resume(project).is_ok();
        if !(cleared && forgotten) {
            tracing::warn!(thread = WORK_TIMER_THREAD_NAME, signals_cleared = false);
        }
        Slot {
            source: WorkSource::new(self.config),
            due: now,
            waiting: Vec::new(),
            tries: HashMap::new(),
            stopped: false,
            forgotten: HashSet::new(),
            marks_gone: HashSet::new(),
            fork_tries: HashMap::new(),
            notable_failed: HashMap::new(),
        }
    }

    /// Takes up a stopped source again when a command asked for it.
    fn resume_if_asked(&self, slot: &mut Slot, project: ProjectId, now: Instant) {
        if slot.stopped && self.signals.take_resume(project).unwrap_or(false) {
            slot.source.resume();
            slot.due = now;
        }
    }

    /// Tells the signals when the source stopped or started polling again.
    fn report_stopped(&self, slot: &mut Slot, project: ProjectId) {
        let stopped = slot.source.is_stopped();
        if stopped != slot.stopped && self.signals.set_stopped(project, stopped).is_ok() {
            slot.stopped = stopped;
        }
    }

    /// Keeps the fork point of a work and whether it is an approximation. A failure is logged; the
    /// work is asked again at its next tip unless its commit was kept together with the mark. It
    /// answers whether everything was kept. The
    /// order keeps a failure harmless: an approximation is marked before its commit is kept, a real
    /// fork point is kept before the mark goes, so no commit is left that looks real and is not.
    fn save_fork_point(&self, project: ProjectId, work: WorkId, point: &ForkPoint) -> bool {
        let mark = || {
            self.signals
                .set_fork_approximate(project, work, point.approximate)
        };
        let keep = || {
            self.store
                .set_fork_commit(project, work, &point.commit, self.clock.now())
        };
        let saved = if point.approximate {
            mark().and_then(|()| keep())
        } else {
            keep().and_then(|()| mark())
        };
        if let Err(error) = &saved {
            tracing::warn!(code = error.code().id(), thread = WORK_TIMER_THREAD_NAME);
        }
        saved.is_ok()
    }

    /// Gives each work of the fetched tips that has no fork point yet its fork point. A work
    /// that cannot be read, or whose fork point cannot be found, is tried again at its next tip,
    /// and so is a work whose fork point is only an approximation, until the remote finds the real
    /// one. The state of the approximate fork point then stays among the states of the work, where
    /// the retention of its states lets it age out.
    fn set_fork_points(
        &self,
        slot: &mut Slot,
        tips: &[FetchedTip],
        (project, remote): (ProjectId, &dyn WorkRemote),
        cancel: &CancelToken,
    ) {
        for tip in tips {
            let Ok(work) = self.store.work(project, tip.work) else {
                continue;
            };
            let improving = work.fork_commit.is_some()
                && self
                    .signals
                    .fork_approximate(project, tip.work)
                    .unwrap_or(false);
            if work.fork_commit.is_some() && !improving {
                continue;
            }
            let found = remote.fork_point(project, tip.work, &tip.name, cancel);
            match found {
                // A fork point that is still an approximation is left as it is.
                Ok(Some(point)) if !(improving && point.approximate) => {
                    let saved = self.save_fork_point(project, tip.work, &point);
                    if improving && saved {
                        // The new fork state has not failed yet: it gets all its attempts.
                        slot.fork_tries.remove(&tip.work);
                    }
                }
                _ => {}
            }
        }
    }

    /// Reads the state of the fork commit of each work of the fetched tips that has none yet. A
    /// work whose fork state cannot be read is tried again at its next tip, but only
    /// `WORK_SCAN_ATTEMPTS` times: a fork commit that cannot be scanned would use up the scans of
    /// the others. A refusal by the budget is not a failure of the work and is not counted.
    fn read_fork_states(
        &self,
        slot: &mut Slot,
        tips: &[FetchedTip],
        (project, cancel): (ProjectId, &CancelToken),
    ) {
        let reader = StateReader {
            scanner: self.scanner,
            store: self.store,
            keep: self.config.states_kept,
        };
        for tip in tips {
            let tries = slot.fork_tries.entry(tip.work).or_default();
            if *tries >= WORK_SCAN_ATTEMPTS {
                continue;
            }
            match reader.read_fork_state(project, tip.work, cancel) {
                Ok(()) => {
                    slot.fork_tries.remove(&tip.work);
                }
                Err(error) => {
                    if error.code() != ErrorCode::BaseScanRateLimited {
                        *tries = tries.saturating_add(1);
                    }
                    tracing::debug!(code = error.code().id(), thread = WORK_TIMER_THREAD_NAME);
                }
            }
        }
    }

    /// Counts what stands out in the newest state of the works that have a state the count does
    /// not know yet: at most `WORK_NOTABLES_PER_ROUND` works, one comparison each. A work whose
    /// count failed is not tried again for the same state. The comparison runs in the thread of the
    /// timer, so the round takes as long as it does.
    fn refresh_notables(&self, slot: &mut Slot, project: ProjectId, cancel: &CancelToken) {
        let Ok(works) = self.store.works(project) else {
            return;
        };
        let mut left = WORK_NOTABLES_PER_ROUND;
        for work in works.iter().filter(|work| !work.phase.is_ended()) {
            if left == 0 || cancel.is_cancelled() {
                break;
            }
            let Ok(scans) = self.store.work_scans(project, work.id) else {
                continue;
            };
            let Some(newest) = newest_commit(&scans, work.fork_commit.as_ref()) else {
                continue;
            };
            let known = self.signals.notable(project, work.id).ok().flatten();
            if !needs_count(known.as_ref(), slot.notable_failed.get(&work.id), &newest) {
                continue;
            }
            let outcome = self.notables.refresh(project, work.id, cancel);
            if let Err(error) = &outcome {
                slot.notable_failed.insert(work.id, newest);
                tracing::debug!(code = error.code().id(), thread = WORK_TIMER_THREAD_NAME);
            }
            if costs_a_place(&outcome) {
                left -= 1;
            }
        }
    }

    /// Cleans up after the works that ended: their states are hidden once `work.keep_days_after_merge`
    /// have passed, their refs leave the clone, and a tip of theirs that still waits is dropped.
    fn sweep_ended(
        &self,
        slot: &mut Slot,
        (project, remote): (ProjectId, &dyn WorkRemote),
        cancel: &CancelToken,
    ) {
        let days = i64::from(self.config.keep_days_after_merge);
        let horizon = Timestamp(
            self.clock
                .now()
                .0
                .saturating_sub(days.saturating_mul(WORK_SECONDS_PER_DAY)),
        );
        if let Err(error) = self.store.expire_ended_work_states(project, horizon) {
            tracing::warn!(code = error.code().id(), thread = WORK_TIMER_THREAD_NAME);
        }
        let Ok(works) = self.store.works(project) else {
            return;
        };
        for work in works.iter().filter(|work| work.phase.is_ended()) {
            self.forget_marks_after(slot, project, work, horizon);
            slot.waiting.retain(|tip| tip.work != work.id);
            if !slot.forgotten.contains(&work.id)
                && remote.forget_work(project, work.id, cancel).is_ok()
            {
                slot.forgotten.insert(work.id);
            }
        }
    }

    /// Deletes the marks of a work (seen state, what stands out) once its states are hidden: they
    /// end with the states they belong to. It happens once per work and run of the program; a work
    /// that ended but has not expired keeps its marks.
    fn forget_marks_after(
        &self,
        slot: &mut Slot,
        project: ProjectId,
        work: &codeskimr_domain::Work,
        horizon: Timestamp,
    ) {
        let expired = work.ended.is_some_and(|ended| ended.0 < horizon.0);
        if !expired || slot.marks_gone.contains(&work.id) {
            return;
        }
        match self.signals.forget_marks(project, work.id) {
            Ok(()) => {
                slot.marks_gone.insert(work.id);
            }
            Err(error) => {
                tracing::warn!(code = error.code().id(), thread = WORK_TIMER_THREAD_NAME);
            }
        }
    }

    fn poll_one(
        &self,
        slot: &mut Slot,
        (project, source): (ProjectId, &ProjectSource),
        (now, cancel): (Instant, &CancelToken),
    ) {
        let Some(_pass) = self.gate.enter(project) else {
            return;
        };
        let remote = self.world.remote(source);
        let ports = PollPorts {
            remote: &*remote,
            store: self.store,
        };
        let outcome = slot.source.poll(
            ports,
            (self.config, self.pattern),
            (project, self.clock.now(), cancel),
        );
        slot.due = now + slot.source.delay();
        match outcome {
            Ok(report) => {
                let fresh = report.map(|report| report.tips).unwrap_or_default();
                self.read_states(slot, (project, &fresh), cancel);
                self.sweep_ended(slot, (project, &*remote), cancel);
                self.set_fork_points(slot, &fresh, (project, &*remote), cancel);
                self.read_fork_states(slot, &fresh, (project, cancel));
                self.refresh_notables(slot, project, cancel);
            }
            Err(error) => {
                tracing::warn!(code = error.code().id(), thread = WORK_TIMER_THREAD_NAME);
            }
        }
        self.report_stopped(slot, project);
    }
}

/// Whether the state at `newest` still needs its count of what stands out: no count was made for
/// it (`known`) and none failed for it (`failed`).
fn needs_count(
    known: Option<&WorkNotable>,
    failed: Option<&CommitHash>,
    newest: &CommitHash,
) -> bool {
    known.is_none_or(|notable| notable.commit != *newest) && failed != Some(newest)
}

/// Whether an attempt at a count used one of the places of the round: one that compared (or failed
/// in the comparison) did, a work with nothing to compare yet (no fork state, say) did not, so it
/// cannot keep the works behind it from their count.
fn costs_a_place(outcome: &Result<bool, CodedError>) -> bool {
    !matches!(outcome, Ok(false))
}

/// The timer; its thread ends when this value is dropped.
#[derive(Debug)]
pub(crate) struct WorkTimer {
    _stop: Sender<()>,
    cancel: CancelToken,
}

impl Drop for WorkTimer {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}

impl WorkTimer {
    /// Starts the timer, or returns `None` if the area is off or the thread cannot start.
    pub(crate) fn start(
        world: Arc<dyn WorkWorld>,
        ports: TimerPorts,
        config: Work,
    ) -> Option<Self> {
        if !config.enabled {
            return None;
        }
        let pattern = BranchPattern::new(WORK_BRANCH_PATTERN).ok()?;
        let (stop, stopped) = mpsc::channel::<()>();
        let cancel = CancelToken::new();
        let token = cancel.clone();
        let started = std::thread::Builder::new()
            .name(WORK_TIMER_THREAD_NAME.to_owned())
            .spawn(move || {
                let gate = PollGate::new(config.machine_polls_parallel);
                let round = ports.round(&*world, (&config, &pattern), &gate);
                keep_polling(&round, &stopped, &token);
            });
        if started.is_err() {
            tracing::warn!(thread = WORK_TIMER_THREAD_NAME, started = false);
            return None;
        }
        Some(Self {
            _stop: stop,
            cancel,
        })
    }
}

/// Runs a round every tick until the timer is dropped. One thread asks the sources one after the
/// other, so a slow remote holds the others back; the limits of the seconds of a poll keep that
/// short. The list of projects is read again after every `work.poll_seconds`.
fn keep_polling(round: &Round<'_>, stopped: &mpsc::Receiver<()>, cancel: &CancelToken) {
    let refresh = Duration::from_secs(u64::from(round.config.poll_seconds));
    let mut slots = Slots::default();
    let mut projects = Vec::new();
    let mut read_at: Option<Instant> = None;
    loop {
        let now = Instant::now();
        if read_at.is_none_or(|at| now.duration_since(at) >= refresh) {
            projects = round.world.projects().unwrap_or_else(|error| {
                tracing::warn!(code = error.code().id(), thread = WORK_TIMER_THREAD_NAME);
                Vec::new()
            });
            read_at = Some(now);
        }
        round.run(&mut slots, (&projects, now), cancel);
        if !matches!(
            stopped.recv_timeout(WORK_TIMER_TICK),
            Err(RecvTimeoutError::Timeout)
        ) {
            break;
        }
    }
}

#[cfg(test)]
#[path = "work_timer_tests.rs"]
mod tests;
