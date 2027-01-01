//! The comparison of the states of a work (ADR 0315). The states of a work are no part of the
//! history of the project, so a comparison that involves them chooses from the scans that the
//! store lists for the work. `work.review` and the commands of a review that follows a work
//! (`review.levels`, `review.change_scope`) share this.

use std::sync::Arc;

use codeskimr_application::compare::{
    ComparisonRequest, MetricComparison, MetricsRequest, ScanComparer, ScanComparison, ScanDiffs,
};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{ScanEntry, WorkStore};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{CommitHash, ProjectId, WorkId};

/// The comparison of a work, held to the scans of its states.
pub struct WorkHistoryDiffs {
    /// The comparison of two scans.
    pub comparer: Arc<ScanComparer>,
    /// The scans of the states of the work.
    pub works: Arc<dyn WorkStore>,
    /// The project.
    pub project: ProjectId,
    /// The work.
    pub work: WorkId,
    /// The scans to choose from, in the order of the comparison.
    pub history: Vec<ScanEntry>,
}

impl ScanDiffs for WorkHistoryDiffs {
    fn compare(&self, request: &ComparisonRequest) -> Result<ScanComparison, CodedError> {
        self.comparer.compare_among(request, &self.history, &|| {
            self.works.work_scans(self.project, self.work)
        })
    }

    fn compare_metrics(&self, _: &MetricsRequest) -> Result<MetricComparison, CodedError> {
        Err(CodedError::new(ErrorCode::RequestInvalid))
    }
}

/// The states of a work in the order of the comparison: the newest first, the fork state after
/// the others whatever the time it was scanned.
#[must_use]
pub fn history_of(scans: Vec<ScanEntry>, fork: Option<&CommitHash>) -> Vec<ScanEntry> {
    let is_fork = |entry: &ScanEntry| fork.is_some() && entry.commit.as_ref() == fork;
    let (forks, mut others): (Vec<ScanEntry>, Vec<ScanEntry>) =
        scans.into_iter().partition(is_fork);
    others.extend(forks);
    others
}
