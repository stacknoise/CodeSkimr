//! The states of a work (ADR 0315): a tip that a poll fetched is scanned at once, its snapshot is
//! made a state of the work and the states beyond the newest `work.states_kept` are hidden.

use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::ProjectId;

use crate::cancel::CancelToken;
use crate::error::CodedError;
use crate::ports::{WorkScanner, WorkStore};
use crate::work_source::FetchedTip;

/// What reading the states of the fetched tips did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScanReport {
    /// How many tips became a state of their work.
    pub scanned: u32,
    /// How many tips failed alone; the others went on.
    pub failed: u32,
    /// Whether the scans of the hour are used up, so the rest waits for the next poll.
    pub rate_stopped: bool,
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
        for tip in tips {
            if cancel.is_cancelled() {
                break;
            }
            match self.read_one(project, tip, cancel) {
                Ok(()) => report.scanned = report.scanned.saturating_add(1),
                Err(failure) if failure.code() == ErrorCode::BaseScanRateLimited => {
                    report.rate_stopped = true;
                    break;
                }
                Err(_) => report.failed = report.failed.saturating_add(1),
            }
        }
        report
    }

    fn read_one(
        &self,
        project: ProjectId,
        tip: &FetchedTip,
        cancel: &CancelToken,
    ) -> Result<(), CodedError> {
        let snapshot = self.scanner.scan_commit(project, &tip.commit, cancel)?;
        self.store.mark_work_state(project, snapshot, tip.work)?;
        self.store
            .expire_work_states(project, tip.work, self.keep)?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "work_scan_tests.rs"]
mod tests;
