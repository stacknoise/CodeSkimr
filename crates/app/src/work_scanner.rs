//! The scan of a fetched branch tip in the running program (ADR 0315): the tree of the commit is
//! scanned like the base of a comparison (ADR 0305), within the budget of scans per hour of the
//! project and of the machine.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::compare::{BaseKind, BaseRequest};
use codeskimr_application::config::Work;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::WorkScanner;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{ProjectId, SnapshotId};
use codeskimr_screens::ports::BaseScans;

use crate::base_rate;
use crate::consts::{WORK_MACHINE_RATE_LEDGER, WORK_SCAN_WINDOW};
use crate::locations::Locations;
use crate::principal;

/// The scans of the last hour, per project. The scan service keeps the same count in a file of the
/// project; this one refuses early, without queueing the scan first.
#[derive(Debug)]
pub(crate) struct ScanBudget {
    per_project: u32,
    window: Duration,
    seen: Mutex<HashMap<ProjectId, VecDeque<Instant>>>,
}

impl ScanBudget {
    /// The budget of `work.scans_per_hour` per project.
    pub(crate) fn new(config: &Work) -> Self {
        Self {
            per_project: config.scans_per_hour,
            window: WORK_SCAN_WINDOW,
            seen: Mutex::default(),
        }
    }

    /// Counts a scan of `project` at `now`, or refuses it when the budget is used up. A budget
    /// that cannot be read refuses.
    pub(crate) fn admit(&self, project: ProjectId, now: Instant) -> bool {
        let Ok(mut seen) = self.seen.lock() else {
            return false;
        };
        let window = self.window;
        let times = seen.entry(project).or_default();
        while times
            .front()
            .is_some_and(|at| now.duration_since(*at) >= window)
        {
            times.pop_front();
        }
        if u32::try_from(times.len()).unwrap_or(u32::MAX) >= self.per_project {
            return false;
        }
        times.push_back(now);
        true
    }
}

/// The budget of scans of work states of the whole machine (`work.machine_scans_per_hour`), kept in
/// a file of the data folder like the count of a project, so a restart does not free it again.
pub(crate) struct MachineBudget {
    locations: Locations,
    per_hour: u32,
}

impl MachineBudget {
    /// The budget of `config` over the data folder of `locations`.
    pub(crate) fn new(locations: &Locations, config: &Work) -> Self {
        Self {
            locations: locations.clone(),
            per_hour: config.machine_scans_per_hour,
        }
    }

    /// Counts a scan at `now` (seconds since the Unix epoch), or refuses it.
    pub(crate) fn admit(&self, now: u64) -> Result<(), CodedError> {
        base_rate::admit(
            &self.locations,
            (WORK_MACHINE_RATE_LEDGER, ProjectId::new(u64::MIN)),
            self.per_hour,
            now,
        )
    }
}

/// Scans the tip commits of works over the scans of bases of the browser.
pub(crate) struct BaseWorkScanner {
    scans: Arc<dyn BaseScans>,
    budget: ScanBudget,
    machine: MachineBudget,
}

impl BaseWorkScanner {
    /// A scanner over `scans`, within the budget of `config`; the scans of the machine are counted
    /// in the data folder of `locations`.
    pub(crate) fn new(scans: Arc<dyn BaseScans>, config: &Work, locations: &Locations) -> Self {
        Self {
            scans,
            budget: ScanBudget::new(config),
            machine: MachineBudget::new(locations, config),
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
        self.machine.admit(unix_seconds())?;
        let done = self
            .scans
            .scan(principal::remote_client(), project, &request, cancel)?;
        Ok(SnapshotId::new(done.snapshot))
    }
}

/// The time in seconds since the Unix epoch; 0 for a clock before it.
fn unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(u64::MIN, |since| since.as_secs())
}

#[cfg(test)]
#[path = "work_scanner_tests.rs"]
mod tests;
