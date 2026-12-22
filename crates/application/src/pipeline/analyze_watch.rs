//! What the analysis workers report about themselves: slow files, waits for the progress lock and
//! a stall, in the log. A scan that hangs or is stopped by hand leaves no other trace.

use std::sync::atomic::{AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use crate::consts::{
    IDLE_SLOT, LOG_ANALYZE_SLOW_FILE, LOG_ANALYZE_STALLED, LOG_ANALYZE_SUMMARY, MICROS_PER_MS,
    SLOT_OFFSET, SLOW_FILE_MS, STALL_CHECK_MS, WAIT_WARN_MS,
};

/// The file one worker is analysing and since when.
#[derive(Default)]
struct Flight {
    /// Index of the file plus `SLOT_OFFSET`, `IDLE_SLOT` between two files.
    slot: AtomicUsize,
    /// Milliseconds after the start of the watch at which the file was taken.
    since_ms: AtomicU64,
}

/// The numbers of one analysis: what each worker is doing and how long the workers waited.
pub(super) struct Watch {
    started: Instant,
    flights: Vec<Flight>,
    done: AtomicU32,
    busy_micros: AtomicU64,
    wait_micros: AtomicU64,
}

/// A file that has been in work for a long time.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Lingering {
    /// Index of the file in the list of due files.
    pub index: usize,
    /// Milliseconds it has been in work.
    pub millis: u64,
}

impl Watch {
    /// A watch for `workers` workers, started now.
    pub(super) fn new(workers: usize) -> Self {
        Self {
            started: Instant::now(),
            flights: (0..workers).map(|_| Flight::default()).collect(),
            done: AtomicU32::default(),
            busy_micros: AtomicU64::default(),
            wait_micros: AtomicU64::default(),
        }
    }

    fn elapsed_ms(&self) -> u64 {
        millis(self.started.elapsed())
    }

    /// `worker` takes the file at `index`.
    pub(super) fn begin(&self, worker: usize, index: usize) {
        if let Some(flight) = self.flights.get(worker) {
            flight.since_ms.store(self.elapsed_ms(), Ordering::Relaxed);
            flight.slot.store(index + SLOT_OFFSET, Ordering::Release);
        }
    }

    /// `worker` is done with its file, which took `took`. Returns whether that was slow.
    pub(super) fn end(&self, worker: usize, took: Duration) -> bool {
        if let Some(flight) = self.flights.get(worker) {
            flight.slot.store(IDLE_SLOT, Ordering::Release);
        }
        self.busy_micros.fetch_add(micros(took), Ordering::Relaxed);
        millis(took) >= SLOW_FILE_MS
    }

    /// A worker waited `waited` for the progress lock and the report.
    pub(super) fn waited(&self, waited: Duration, done: u32) {
        self.wait_micros
            .fetch_add(micros(waited), Ordering::Relaxed);
        self.done.fetch_max(done, Ordering::Relaxed);
    }

    /// The files that have been in work for at least `limit_ms`, longest first.
    pub(super) fn lingering(&self, limit_ms: u64) -> Vec<Lingering> {
        let now = self.elapsed_ms();
        let mut found: Vec<Lingering> = self
            .flights
            .iter()
            .filter_map(|flight| {
                let slot = flight.slot.load(Ordering::Acquire);
                let since = flight.since_ms.load(Ordering::Relaxed);
                let index = slot.checked_sub(SLOT_OFFSET)?;
                let millis = now.saturating_sub(since);
                (millis >= limit_ms).then_some(Lingering { index, millis })
            })
            .collect();
        found.sort_by_key(|file| std::cmp::Reverse(file.millis));
        found
    }

    /// Logs the summary of the analysis; a warning if it was stopped or waited long.
    pub(super) fn summary(&self, total: usize, cancelled: bool) {
        let waited_ms = self.wait_micros.load(Ordering::Relaxed) / MICROS_PER_MS;
        let busy_ms = self.busy_micros.load(Ordering::Relaxed) / MICROS_PER_MS;
        let done = self.done.load(Ordering::Relaxed);
        let wall_ms = self.elapsed_ms();
        if cancelled || waited_ms >= WAIT_WARN_MS {
            tracing::warn!(
                event = LOG_ANALYZE_SUMMARY,
                cancelled,
                done,
                total,
                wall_ms,
                busy_ms,
                waited_ms
            );
        } else {
            tracing::info!(
                event = LOG_ANALYZE_SUMMARY,
                cancelled,
                done,
                total,
                wall_ms,
                busy_ms,
                waited_ms
            );
        }
    }

    /// Looks at the workers every `STALL_CHECK_MS` until `finished` is dropped or gets a message,
    /// and logs the files that stay in work for long and the count when it stands still.
    pub(super) fn watch(
        &self,
        total: usize,
        finished: &Receiver<()>,
        name_of: impl Fn(usize) -> String,
    ) {
        let mut last_done = u32::MAX;
        loop {
            match finished.recv_timeout(Duration::from_millis(STALL_CHECK_MS)) {
                Err(RecvTimeoutError::Timeout) => {}
                Ok(()) | Err(RecvTimeoutError::Disconnected) => return,
            }
            let done = self.done.load(Ordering::Relaxed);
            let standing = done == last_done;
            last_done = done;
            for file in self.lingering(SLOW_FILE_MS) {
                tracing::warn!(
                    event = LOG_ANALYZE_STALLED,
                    standing,
                    done,
                    total,
                    file = name_of(file.index),
                    in_work_ms = file.millis
                );
            }
            if standing && self.lingering(SLOW_FILE_MS).is_empty() {
                tracing::warn!(event = LOG_ANALYZE_STALLED, standing, done, total);
            }
        }
    }
}

/// Logs a file that took long.
pub(super) fn log_slow(path: &str, took: Duration) {
    tracing::warn!(
        event = LOG_ANALYZE_SLOW_FILE,
        file = path,
        took_ms = millis(took)
    );
}

fn millis(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

fn micros(duration: Duration) -> u64 {
    u64::try_from(duration.as_micros()).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;
    use std::time::Duration;

    use super::Watch;

    #[test]
    fn a_file_in_work_is_lingering_and_one_that_ended_is_not() {
        let watch = Watch::new(2);
        watch.begin(0, 4);
        watch.begin(1, 7);
        let _ = watch.end(1, Duration::ZERO);
        let found = watch.lingering(0);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].index, 4);
    }

    #[test]
    fn a_file_is_slow_from_the_limit_on() {
        let watch = Watch::new(1);
        assert!(!watch.end(0, Duration::from_millis(1)));
        assert!(watch.end(0, Duration::from_secs(60)));
    }

    #[test]
    fn the_watch_ends_when_the_analysis_is_finished() {
        let watch = Watch::new(1);
        let (sender, receiver) = channel();
        drop(sender);
        watch.watch(1, &receiver, |_| String::new());
    }
}
