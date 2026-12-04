//! The sweep of the hidden snapshots, in the background after a scan (ADR 0179).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};

use codeskimr_domain::ProjectId;

use super::consts::{LOG_SWEEP_FAILED, SWEEP_THREAD_NAME};
use crate::store::ProjectDb;

/// The running sweeps of a store and the flag that ends them.
#[derive(Debug, Default)]
pub(super) struct Sweeps {
    stop: Arc<AtomicBool>,
    running: Mutex<Vec<JoinHandle<()>>>,
}

impl Sweeps {
    /// Starts a sweep of the hidden snapshots of `project` in a thread of its own, so the scan that
    /// hid them is over at once. A failure is logged: the next sweep finds the rest.
    pub(super) fn start(&self, db: Arc<ProjectDb>, project: ProjectId) {
        let stop = Arc::clone(&self.stop);
        let spawned = thread::Builder::new()
            .name(SWEEP_THREAD_NAME.to_owned())
            .spawn(move || {
                if let Err(cause) = db.sweep_expired(project, &stop) {
                    tracing::warn!(event = LOG_SWEEP_FAILED, %cause);
                }
            });
        let mut running = self.running.lock().unwrap_or_else(PoisonError::into_inner);
        running.retain(|handle| !handle.is_finished());
        match spawned {
            Ok(handle) => running.push(handle),
            Err(cause) => tracing::warn!(event = LOG_SWEEP_FAILED, %cause),
        }
    }

    /// Waits until every started sweep is done: for a program that ends after the scan.
    pub(super) fn finish(&self) {
        let handles: Vec<JoinHandle<()>> = self
            .running
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .drain(..)
            .collect();
        for handle in handles {
            let _ = handle.join();
        }
    }

    /// Ends the sweeps after the write they are in, so closing the store does not wait for minutes.
    pub(super) fn halt(&self) {
        self.stop.store(true, Ordering::SeqCst);
        self.finish();
    }
}
