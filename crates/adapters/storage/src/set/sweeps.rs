//! The sweep of the hidden snapshots, in the background after a scan (ADR 0179).

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};

use codeskimr_domain::ProjectId;

use super::consts::{LOG_SWEEP_FAILED, SWEEP_THREAD_NAME};
use crate::store::ProjectDb;

/// What one sweep of a project does; it looks at the flag between two writes.
type Job = Arc<dyn Fn(&AtomicBool) + Send + Sync>;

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

/// The sweeps of a store: one thread at most for each project.
#[derive(Debug, Default)]
pub(super) struct Sweeps {
    slots: Slots,
    threads: Mutex<Vec<JoinHandle<()>>>,
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Sweeps {
    /// Starts a sweep of the hidden snapshots of `project` in a thread of its own, so the scan that
    /// hid them is over at once. Where one runs already, it looks again when it is done instead
    /// of a second thread starting. A failure is logged: the next sweep finds the rest.
    pub(super) fn start(&self, db: Arc<ProjectDb>, project: ProjectId) {
        let job: Job = Arc::new(move |stop| {
            if let Err(cause) = db.sweep_expired(project, stop) {
                tracing::warn!(event = LOG_SWEEP_FAILED, %cause);
            }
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
        let spawned = thread::Builder::new()
            .name(SWEEP_THREAD_NAME.to_owned())
            .spawn(move || run(&slots, project, &stop, &*job));
        let mut threads = locked(&self.threads);
        threads.retain(|handle| !handle.is_finished());
        match spawned {
            Ok(handle) => threads.push(handle),
            Err(cause) => {
                locked(&self.slots).entry(project).or_default().running = false;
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

/// The thread of one project: sweeps, and sweeps again for each scan that came meanwhile.
fn run(
    slots: &Slots,
    project: ProjectId,
    stop: &AtomicBool,
    job: &(dyn Fn(&AtomicBool) + Send + Sync),
) {
    loop {
        job(stop);
        let mut slots = locked(slots);
        let Some(slot) = slots.get_mut(&project) else {
            return;
        };
        if slot.again && !stop.load(Ordering::SeqCst) {
            slot.again = false;
            continue;
        }
        slot.running = false;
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
    fn a_stopped_project_ends_its_sweep_without_the_halt_of_the_store() {
        let sweeps = Sweeps::default();
        let job: Job = Arc::new(|stop| {
            while !stop.load(Ordering::SeqCst) {
                thread::sleep(Duration::from_millis(1));
            }
        });
        sweeps.start_job(project(), job);
        sweeps.stop_project(project());
        sweeps.finish();
        assert!(!locked(&sweeps.slots)[&project()].running);
    }
}
