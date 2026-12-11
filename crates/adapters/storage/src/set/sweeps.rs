//! The sweep of the hidden snapshots, in the background after a scan (ADR 0179).

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};

use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::ProjectId;

use super::consts::{LOG_SWEEP_FAILED, SWEEP_THREAD_NAME, SWEEP_WATCH_NAME};
use crate::store::ProjectDb;

/// What one sweep of a project does; it looks at the flag between two writes.
type Job = Arc<dyn Fn(&AtomicBool) -> Option<ErrorCode> + Send + Sync>;

/// The state of the sweep of one project: at most one runs.
#[derive(Debug, Default)]
struct Slot {
    /// Ends this project's sweep (it is removed, or the store closes).
    stop: Arc<AtomicBool>,
    /// A scan finished while the sweep ran: it looks again before it ends.
    again: bool,
    running: bool,
}

type Slots = Arc<Mutex<HashMap<ProjectId, Slot>>>;

/// What the observer of the sweeps is told.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SweepEvent {
    /// The sweep of the project started.
    Started,
    /// The sweep ended; the code of the failure that cut it short, if there was one.
    Ended(Option<ErrorCode>),
}

/// Told when the sweep of a project starts and when it ends, so a screen can show that work is
/// going on in the file (ADR 0123). It is called on the thread of the sweep or of the scan that
/// starts it, once the end under a lock of the sweeps: it must not block and must not call the
/// store.
pub type SweepObserver = Arc<dyn Fn(ProjectId, SweepEvent) + Send + Sync>;

/// The observer behind a lock; the closure has no `Debug` of its own.
#[derive(Default)]
struct Watch(Option<SweepObserver>);

impl std::fmt::Debug for Watch {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct(SWEEP_WATCH_NAME)
            .finish_non_exhaustive()
    }
}

type Observer = Arc<Mutex<Watch>>;

fn tell(observer: &Observer, project: ProjectId, event: SweepEvent) {
    let seen = locked(observer).0.clone();
    if let Some(seen) = seen {
        seen(project, event);
    }
}

/// The sweeps of a store: one thread at most for each project.
#[derive(Debug, Default)]
pub(super) struct Sweeps {
    slots: Slots,
    observer: Observer,
    threads: Mutex<Vec<JoinHandle<()>>>,
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Sweeps {
    /// Sets who is told when a sweep starts and ends.
    pub(super) fn observe(&self, observer: SweepObserver) {
        locked(&self.observer).0 = Some(observer);
    }

    /// Starts a sweep of the hidden snapshots of `project` in a thread of its own, so the scan that
    /// hid them is over at once. Where one runs already, it looks again when it is done instead
    /// of a second thread starting. A failure is logged: the next sweep finds the rest.
    pub(super) fn start(&self, db: Arc<ProjectDb>, project: ProjectId) {
        let job: Job = Arc::new(move |stop| {
            db.sweep_expired(project, stop).err().map(|cause| {
                tracing::warn!(event = LOG_SWEEP_FAILED, %cause);
                cause.code()
            })
        });
        self.start_job(project, job);
    }

    /// A sweep that holds `db` until it is stopped, for the test of a removal.
    #[cfg(test)]
    pub(super) fn start_hanging(&self, project: ProjectId, db: Arc<ProjectDb>) {
        self.start_job(
            project,
            Arc::new(move |stop| {
                let _held = &db;
                while !stop.load(Ordering::SeqCst) {
                    thread::sleep(std::time::Duration::from_millis(1));
                }
                None
            }),
        );
    }

    fn start_job(&self, project: ProjectId, job: Job) {
        let stop = {
            let mut slots = locked(&self.slots);
            let slot = slots.entry(project).or_default();
            if slot.running {
                slot.again = true;
                return;
            }
            slot.running = true;
            slot.again = false;
            slot.stop.store(false, Ordering::SeqCst);
            Arc::clone(&slot.stop)
        };
        let slots = Arc::clone(&self.slots);
        let observer = Arc::clone(&self.observer);
        tell(&observer, project, SweepEvent::Started);
        let spawned = thread::Builder::new()
            .name(SWEEP_THREAD_NAME.to_owned())
            .spawn(move || run(&slots, &observer, (project, &stop), &*job));
        let mut threads = locked(&self.threads);
        threads.retain(|handle| !handle.is_finished());
        match spawned {
            Ok(handle) => threads.push(handle),
            Err(cause) => {
                locked(&self.slots).entry(project).or_default().running = false;
                tell(
                    &self.observer,
                    project,
                    SweepEvent::Ended(Some(ErrorCode::UnexpectedInternalError)),
                );
                tracing::warn!(event = LOG_SWEEP_FAILED, %cause);
            }
        }
    }

    /// Ends the sweep of `project` after the write it is in: the project is removed, and a sweep
    /// holds its file.
    pub(super) fn stop_project(&self, project: ProjectId) {
        let mut slots = locked(&self.slots);
        if let Some(slot) = slots.get_mut(&project) {
            slot.again = false;
            slot.stop.store(true, Ordering::SeqCst);
        }
    }

    /// Waits until every started sweep is done: for a program that ends after the scan.
    pub(super) fn finish(&self) {
        let handles: Vec<JoinHandle<()>> = locked(&self.threads).drain(..).collect();
        for handle in handles {
            let _ = handle.join();
        }
    }

    /// Ends the sweeps after the write they are in, so closing the store does not wait for minutes.
    pub(super) fn halt(&self) {
        for slot in locked(&self.slots).values_mut() {
            slot.again = false;
            slot.stop.store(true, Ordering::SeqCst);
        }
        self.finish();
    }
}

/// Ends the sweep of a project when its thread unwinds: without it a job that panics would leave
/// the project marked as sweeping for good and the screen with a row that never ends.
struct EndGuard<'a> {
    slots: &'a Slots,
    observer: &'a Observer,
    project: ProjectId,
    ended: bool,
}

impl Drop for EndGuard<'_> {
    fn drop(&mut self) {
        if !self.ended {
            let mut slots = locked(self.slots);
            if let Some(slot) = slots.get_mut(&self.project) {
                slot.running = false;
            }
            let failure = SweepEvent::Ended(Some(ErrorCode::UnexpectedInternalError));
            tell(self.observer, self.project, failure);
        }
    }
}

/// The thread of one project: sweeps, and sweeps again for each scan that came meanwhile.
fn run(
    slots: &Slots,
    observer: &Observer,
    (project, stop): (ProjectId, &AtomicBool),
    job: &(dyn Fn(&AtomicBool) -> Option<ErrorCode> + Send + Sync),
) {
    let mut guard = EndGuard {
        slots,
        observer,
        project,
        ended: false,
    };
    let mut failure = None;
    loop {
        failure = job(stop).or(failure);
        let mut slots = locked(slots);
        let slot = slots.entry(project).or_default();
        if slot.again && !stop.load(Ordering::SeqCst) {
            slot.again = false;
            continue;
        }
        slot.running = false;
        guard.ended = true;
        // Told under the lock, so a start that follows is told after this end.
        tell(observer, project, SweepEvent::Ended(failure));
        return;
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicUsize;
    use std::time::Duration;

    use super::*;

    fn project() -> ProjectId {
        ProjectId::new(1)
    }

    #[test]
    fn a_second_start_does_not_start_a_second_thread_but_a_second_look() {
        let sweeps = Sweeps::default();
        let release = Arc::new(AtomicBool::new(false));
        let (now, most, runs) = (
            Arc::new(AtomicUsize::new(0)),
            Arc::new(AtomicUsize::new(0)),
            Arc::new(AtomicUsize::new(0)),
        );
        let job: Job = {
            let (release, now, most, runs) =
                (release.clone(), now.clone(), most.clone(), runs.clone());
            Arc::new(move |_| {
                let inside = now.fetch_add(1, Ordering::SeqCst) + 1;
                most.fetch_max(inside, Ordering::SeqCst);
                runs.fetch_add(1, Ordering::SeqCst);
                while !release.load(Ordering::SeqCst) {
                    thread::sleep(Duration::from_millis(1));
                }
                now.fetch_sub(1, Ordering::SeqCst);
                None
            })
        };
        sweeps.start_job(project(), job.clone());
        sweeps.start_job(project(), job.clone());
        sweeps.start_job(project(), job);
        release.store(true, Ordering::SeqCst);
        sweeps.finish();
        assert_eq!(most.load(Ordering::SeqCst), 1, "never two at once");
        assert_eq!(
            runs.load(Ordering::SeqCst),
            2,
            "one look more, not one for each start"
        );
        assert_eq!(locked(&sweeps.threads).len(), 0);
    }

    #[test]
    fn the_observer_hears_the_start_and_the_end_of_a_sweep_in_that_order() {
        let sweeps = Sweeps::default();
        let heard = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&heard);
        sweeps.observe(Arc::new(move |project, event| {
            locked(&sink).push((project, event));
        }));
        sweeps.start_job(project(), Arc::new(|_| None));
        sweeps.finish();
        assert_eq!(
            *locked(&heard),
            [
                (project(), SweepEvent::Started),
                (project(), SweepEvent::Ended(None))
            ]
        );
    }

    type Heard = Arc<Mutex<Vec<SweepEvent>>>;

    /// A set of sweeps and the events its observer hears.
    fn observed() -> (Sweeps, Heard) {
        let sweeps = Sweeps::default();
        let heard: Heard = Arc::default();
        let sink = Arc::clone(&heard);
        sweeps.observe(Arc::new(move |_, event| locked(&sink).push(event)));
        (sweeps, heard)
    }

    fn last_end(heard: &Heard) -> Option<SweepEvent> {
        locked(heard).last().copied()
    }

    #[test]
    fn a_failed_sweep_ends_with_its_code() {
        let (sweeps, heard) = observed();
        let code = Some(ErrorCode::UnexpectedInternalError);
        sweeps.start_job(project(), Arc::new(move |_| code));
        sweeps.finish();
        assert_eq!(last_end(&heard), Some(SweepEvent::Ended(code)));
    }

    #[test]
    fn a_job_that_panics_ends_its_row_and_lets_a_new_sweep_start() {
        let (sweeps, heard) = observed();
        sweeps.start_job(project(), Arc::new(|_| panic!("the sweep broke")));
        sweeps.finish();
        let code = Some(ErrorCode::UnexpectedInternalError);
        assert_eq!(last_end(&heard), Some(SweepEvent::Ended(code)));
        sweeps.start_job(project(), Arc::new(|_| None));
        sweeps.finish();
        assert_eq!(last_end(&heard), Some(SweepEvent::Ended(None)));
        assert_eq!(locked(&heard).len(), 4, "start, end, start, end");
    }

    #[test]
    fn a_stopped_project_ends_its_sweep_without_the_halt_of_the_store() {
        let sweeps = Sweeps::default();
        let job: Job = Arc::new(|stop| {
            while !stop.load(Ordering::SeqCst) {
                thread::sleep(Duration::from_millis(1));
            }
            None
        });
        sweeps.start_job(project(), job);
        sweeps.stop_project(project());
        sweeps.finish();
        assert!(!locked(&sweeps.slots)[&project()].running);
    }
}
