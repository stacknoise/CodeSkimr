//! The states of a work (ADR 0315): a tip that a poll fetched is scanned at once, its snapshot is
//! made a state of the work and the states beyond the newest `work.states_kept` are hidden.

use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{ProjectId, WorkId};

use crate::cancel::CancelToken;
use crate::error::CodedError;
use crate::ports::{WorkScanner, WorkStore};
use crate::work_source::FetchedTip;

/// What reading the states of the fetched tips did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScanReport {
    /// How many tips became a state of their work.
    pub scanned: u32,
    /// How many tips failed alone; the others went on.
    pub failed: u32,
    /// Whether the scans of the hour are used up, so the rest waits for the next poll.
    pub rate_stopped: bool,
    /// How many states were made, but the hiding of the oldest ones failed; the next state of
    /// the same work hides them.
    pub expire_failed: u32,
    /// The tips that were not made a state (failed, or left over when the hour ran out or the poll
    /// was cancelled). A tip that did not move is not fetched again, so they are offered again
    /// with the next poll through [`with_waiting`].
    pub waiting: Vec<FetchedTip>,
    /// The tips whose scan failed (a part of `waiting`), so that a caller can stop trying a tip
    /// that fails again and again.
    pub broken: Vec<FetchedTip>,
}

/// The tips of a poll and the ones that still wait for their state: the newest tip of a work wins.
#[must_use]
pub fn with_waiting(fresh: &[FetchedTip], waiting: Vec<FetchedTip>) -> Vec<FetchedTip> {
    let mut all = fresh.to_vec();
    all.extend(
        waiting
            .into_iter()
            .filter(|old| fresh.iter().all(|new| new.work != old.work)),
    );
    all
}

/// The ports and settings of the reading of the states.
#[derive(Clone, Copy)]
pub struct StateReader<'a> {
    /// Scans the tree of a commit.
    pub scanner: &'a dyn WorkScanner,
    /// The store of the works.
    pub store: &'a dyn WorkStore,
    /// How many states of one work are kept (`work.states_kept`).
    pub keep: u32,
}

impl StateReader<'_> {
    /// Reads the state of each tip: scan, mark as a state of the work, hide the oldest beyond
    /// `keep`. A tip that fails does not stop the others, except that a used-up hour stops all.
    #[must_use]
    pub fn read(
        &self,
        project: ProjectId,
        tips: &[FetchedTip],
        cancel: &CancelToken,
    ) -> ScanReport {
        let mut report = ScanReport::default();
        for (at, tip) in tips.iter().enumerate() {
            if cancel.is_cancelled() {
                report.waiting.extend(tips.iter().skip(at).cloned());
                break;
            }
            match self.read_one(project, tip, cancel) {
                Ok(expired) => {
                    report.scanned = report.scanned.saturating_add(1);
                    if !expired {
                        report.expire_failed = report.expire_failed.saturating_add(1);
                    }
                }
                Err(failure) if failure.code() == ErrorCode::BaseScanRateLimited => {
                    report.rate_stopped = true;
                    report.waiting.extend(tips.iter().skip(at).cloned());
                    break;
                }
                Err(_) => {
                    report.failed = report.failed.saturating_add(1);
                    report.waiting.push(tip.clone());
                    report.broken.push(tip.clone());
                }
            }
        }
        report
    }

    /// Makes the state of the fork commit of `work` once: the state a work is compared with. Done
    /// if the work has no fork commit yet, or already has its state.
    ///
    /// # Errors
    /// `WRK-201` for an unknown work, `CMP-406` if the scans of the hour are used up, otherwise
    /// the failure of the scan or of the marking (a snapshot that another work already owns, if two
    /// works fork from the same commit).
    pub fn read_fork_state(
        &self,
        project: ProjectId,
        work: WorkId,
        cancel: &CancelToken,
    ) -> Result<(), CodedError> {
        let Some(fork) = self.store.work(project, work)?.fork_commit else {
            return Ok(());
        };
        let scans = self.store.work_scans(project, work)?;
        if scans
            .iter()
            .any(|entry| entry.commit.as_ref() == Some(&fork))
        {
            return Ok(());
        }
        let snapshot = self.scanner.scan_commit(project, fork.as_str(), cancel)?;
        self.store.mark_work_state(project, snapshot, work)
    }

    /// Scans and marks the tip; whether the hiding of the oldest states worked.
    fn read_one(
        &self,
        project: ProjectId,
        tip: &FetchedTip,
        cancel: &CancelToken,
    ) -> Result<bool, CodedError> {
        let snapshot = self.scanner.scan_commit(project, &tip.commit, cancel)?;
        self.store.mark_work_state(project, snapshot, tip.work)?;
        let expired = self
            .store
            .expire_work_states(project, tip.work, self.keep)
            .is_ok();
        Ok(expired)
    }
}

#[cfg(test)]
#[path = "work_scan_tests.rs"]
mod tests;
