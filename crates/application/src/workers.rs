//! How many threads the passes over all files of a project use.

use std::num::NonZeroUsize;
use std::thread;

use crate::consts::MIN_WORKERS;

/// How many threads the analyze stage uses: one per core the system offers, at least one, and
/// no more than `max_workers` (`scan.max_workers`) when that is not 0.
#[must_use]
pub fn analyze_workers(max_workers: u32) -> usize {
    let cores = thread::available_parallelism().map_or(MIN_WORKERS, NonZeroUsize::get);
    match usize::try_from(max_workers) {
        Ok(limit) if limit > 0 => cores.min(limit),
        _ => cores,
    }
}
