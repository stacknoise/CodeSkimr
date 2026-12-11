//! Which level 2 runs are going on, and the two limits of ADR 0072: at most
//! `level2.max_parallel_runs` runs at the same time over all projects, and a pause after a run
//! that the browser started has ended, before the same project may start another one.

use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use codeskimr_application::cancel::CancelToken;
use codeskimr_domain::{ProjectId, SkipReason};

use crate::consts::QUEUE_FIRST_TURN;
use crate::running::queue_sleep;

/// The two limits, from the user configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunLimits {
    /// Runs that may go on at the same time.
    pub max_parallel: u32,
    /// Pause after a run that the browser started has ended.
    pub cooldown: Duration,
}

#[derive(Debug, Default)]
struct State {
    active: u32,
    ended: BTreeMap<u64, Instant>,
    /// The runs that wait for a place, oldest first (ADR 0223), and the next ticket.
    queue: VecDeque<u64>,
    next_ticket: u64,
}

/// The registry of level 2 runs, shared by every command of the UI.
#[derive(Debug, Clone, Default)]
pub struct Level2Runs(Arc<Mutex<State>>);

/// Holds a place for one run until it is dropped; dropping it, whatever the run did, starts the
/// pause of the project.
#[derive(Debug)]
pub struct RunSlot {
    runs: Level2Runs,
    project: ProjectId,
}

impl Level2Runs {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Takes a place for a run of `project` at the time `now`.
    ///
    /// # Errors
    /// `paused` if a run of the project ended less than the pause ago, `busy` if the places are
    /// taken. Neither is an error of the scan: it stores level 1 and says why.
    pub fn begin(
        &self,
        project: ProjectId,
        limits: RunLimits,
        now: Instant,
    ) -> Result<RunSlot, SkipReason> {
        let mut state = self.lock();
        // A run that comes later does not pass the ones that wait.
        if !state.queue.is_empty() {
            return Err(SkipReason::Busy);
        }
        self.take(&mut state, project, limits, now)
    }

    fn take(
        &self,
        state: &mut State,
        project: ProjectId,
        limits: RunLimits,
        now: Instant,
    ) -> Result<RunSlot, SkipReason> {
        let paused = state
            .ended
            .get(&project.get())
            .is_some_and(|ended| now.saturating_duration_since(*ended) < limits.cooldown);
        if paused {
            return Err(SkipReason::Paused);
        }
        if state.active >= limits.max_parallel {
            return Err(SkipReason::Busy);
        }
        state.active += 1;
        Ok(RunSlot {
            runs: self.clone(),
            project,
        })
    }

    /// Waits in the queue for a place, oldest first, until one is free (ADR 0223). `ticking`
    /// is called on every turn of the wait.
    ///
    /// # Errors
    /// `paused` if the pause of the project holds when its turn comes; `busy` if `cancel` was
    /// raised while it waited.
    pub fn wait_for_place(
        &self,
        project: ProjectId,
        limits: RunLimits,
        cancel: &CancelToken,
    ) -> Result<RunSlot, SkipReason> {
        let ticket = {
            let mut state = self.lock();
            state.next_ticket += 1;
            let ticket = state.next_ticket;
            state.queue.push_back(ticket);
            ticket
        };
        let mut turn = QUEUE_FIRST_TURN;
        loop {
            {
                let mut state = self.lock();
                let cancelled = cancel.is_cancelled();
                if cancelled || state.queue.front() == Some(&ticket) {
                    let taken = if cancelled {
                        Err(SkipReason::Busy)
                    } else {
                        self.take(&mut state, project, limits, Instant::now())
                    };
                    if !matches!(taken, Err(SkipReason::Busy)) || cancelled {
                        state.queue.retain(|queued| *queued != ticket);
                        return taken;
                    }
                }
            }
            std::thread::sleep(queue_sleep(turn));
            turn = turn.saturating_add(1);
        }
    }
}

impl Drop for RunSlot {
    fn drop(&mut self) {
        let mut state = self.runs.lock();
        state.active = state.active.saturating_sub(1);
        state.ended.insert(self.project.get(), Instant::now());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limits(cooldown: u64) -> RunLimits {
        RunLimits {
            max_parallel: 1,
            cooldown: Duration::from_secs(cooldown),
        }
    }

    #[test]
    fn a_second_run_finds_the_place_taken_whatever_the_project() {
        let runs = Level2Runs::default();
        let first = runs
            .begin(ProjectId::new(1), limits(0), Instant::now())
            .unwrap();
        assert_eq!(
            runs.begin(ProjectId::new(2), limits(0), Instant::now())
                .unwrap_err(),
            SkipReason::Busy
        );
        drop(first);
        assert!(
            runs.begin(ProjectId::new(2), limits(0), Instant::now())
                .is_ok()
        );
    }

    #[test]
    fn the_same_project_waits_after_a_run_but_another_one_does_not() {
        let runs = Level2Runs::default();
        drop(
            runs.begin(ProjectId::new(1), limits(60), Instant::now())
                .unwrap(),
        );
        assert_eq!(
            runs.begin(ProjectId::new(1), limits(60), Instant::now())
                .unwrap_err(),
            SkipReason::Paused
        );
        assert!(
            runs.begin(ProjectId::new(2), limits(60), Instant::now())
                .is_ok()
        );
    }

    #[test]
    fn the_pause_is_over_after_the_cooldown() {
        let runs = Level2Runs::default();
        drop(
            runs.begin(ProjectId::new(1), limits(60), Instant::now())
                .unwrap(),
        );
        let later = Instant::now() + Duration::from_secs(61);
        assert!(runs.begin(ProjectId::new(1), limits(60), later).is_ok());
    }

    #[test]
    fn a_run_that_ended_in_any_way_starts_the_pause() {
        let runs = Level2Runs::default();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _slot = runs
                .begin(ProjectId::new(1), limits(60), Instant::now())
                .unwrap();
            panic!("the run broke");
        }));
        assert!(result.is_err());
        assert_eq!(
            runs.begin(ProjectId::new(1), limits(60), Instant::now())
                .unwrap_err(),
            SkipReason::Paused
        );
    }

    #[test]
    fn a_run_waits_for_a_place_and_a_cancel_ends_the_wait() {
        let runs = Level2Runs::default();
        let held = runs
            .begin(ProjectId::new(1), limits(0), Instant::now())
            .unwrap();
        let cancel = CancelToken::new();
        let (waiting, token) = (runs.clone(), cancel.clone());
        let waiter = std::thread::spawn(move || {
            waiting
                .wait_for_place(ProjectId::new(2), limits(0), &token)
                .map(drop)
        });
        std::thread::sleep(Duration::from_millis(150));
        assert!(!waiter.is_finished());
        // A run that comes later does not pass the one that waits.
        assert!(
            runs.begin(ProjectId::new(3), limits(0), Instant::now())
                .is_err()
        );
        cancel.cancel();
        assert_eq!(waiter.join().unwrap(), Err(SkipReason::Busy));
        drop(held);
        let (again, token) = (runs.clone(), CancelToken::new());
        assert!(
            again
                .wait_for_place(ProjectId::new(2), limits(0), &token)
                .is_ok()
        );
    }
}
