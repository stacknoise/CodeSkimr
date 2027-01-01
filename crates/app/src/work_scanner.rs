//! The scan of a fetched branch tip in the running program (ADR 0315): the tree of the commit is
//! scanned like the base of a comparison (ADR 0305), within the budget of scans per hour of the
//! project and of the machine.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::compare::{BaseKind, BaseRequest};
use codeskimr_application::config::Work;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::WorkScanner;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{ProjectId, SnapshotId};
use codeskimr_screens::ports::BaseScans;

use crate::consts::WORK_SCAN_WINDOW;
use crate::principal;

/// The scans of the last hour, per project and for the machine.
#[derive(Debug)]
pub(crate) struct ScanBudget {
    per_project: u32,
    machine: u32,
    window: Duration,
    seen: Mutex<HashMap<Option<ProjectId>, VecDeque<Instant>>>,
}

impl ScanBudget {
    /// The budget of `work.scans_per_hour` per project and `work.machine_scans_per_hour` overall.
    pub(crate) fn new(config: &Work) -> Self {
        Self {
            per_project: config.scans_per_hour,
            machine: config.machine_scans_per_hour,
            window: WORK_SCAN_WINDOW,
            seen: Mutex::default(),
        }
    }

    /// Counts a scan of `project` at `now`, or refuses it when either budget is used up. A budget
    /// that cannot be read refuses.
    pub(crate) fn admit(&self, project: ProjectId, now: Instant) -> bool {
        let Ok(mut seen) = self.seen.lock() else {
            return false;
        };
        let window = self.window;
        let used = |key: Option<ProjectId>,
                    seen: &mut HashMap<Option<ProjectId>, VecDeque<Instant>>| {
            let times = seen.entry(key).or_default();
            while times
                .front()
                .is_some_and(|at| now.duration_since(*at) >= window)
            {
                times.pop_front();
            }
            u32::try_from(times.len()).unwrap_or(u32::MAX)
        };
        if used(Some(project), &mut seen) >= self.per_project
            || used(None, &mut seen) >= self.machine
        {
            return false;
        }
        for key in [Some(project), None] {
            seen.entry(key).or_default().push_back(now);
        }
        true
    }
}

/// Scans the tip commits of works over the scans of bases of the browser.
pub(crate) struct BaseWorkScanner {
    scans: Arc<dyn BaseScans>,
    budget: ScanBudget,
}

impl BaseWorkScanner {
    /// A scanner over `scans`, within the budget of `config`.
    pub(crate) fn new(scans: Arc<dyn BaseScans>, config: &Work) -> Self {
        Self {
            scans,
            budget: ScanBudget::new(config),
        }
    }
}

impl WorkScanner for BaseWorkScanner {
    fn scan_commit(
        &self,
        project: ProjectId,
        commit: &str,
        cancel: &CancelToken,
    ) -> Result<SnapshotId, CodedError> {
        let request = BaseRequest::parse(BaseKind::Commit, commit)?;
        if !self.budget.admit(project, Instant::now()) {
            return Err(CodedError::new(ErrorCode::BaseScanRateLimited));
        }
        let done = self
            .scans
            .scan(principal::remote_client(), project, &request, cancel)?;
        Ok(SnapshotId::new(done.snapshot))
    }
}

#[cfg(test)]
#[path = "work_scanner_tests.rs"]
mod tests;
