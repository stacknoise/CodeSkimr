//! The command `work.review` (ADR 0315, package 5): starts the review of a work, or brings it up to
//! date. The items are the symbols and files that the work changed since its fork point; the review
//! follows the work, so it is compared with the newest state of the work (`ReviewPorts::snapshot_for`).
//! The states of a work are no part of the history of the project, so the comparison chooses from
//! the scans that the store lists for the work.

use std::sync::Arc;

use codeskimr_application::compare::{
    CompareInput, ComparisonRequest, MetricComparison, MetricsRequest, ScanComparer,
    ScanComparison, ScanDiffs,
};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{NewReview, ScanEntry, ScopeChange, WorkStore};
use codeskimr_application::registry::Registry;
use codeskimr_application::review::start::{Started, collect};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Permission, ProjectId, ReviewId, ReviewName, ReviewWork, Work, WorkId};
use serde::Deserialize;

use crate::consts::{
    WORK_REVIEW, WORK_REVIEW_DESCRIPTION, WORK_REVIEW_NAME_PREFIX, WORK_REVIEW_TITLE,
};
use crate::project_command::project_command;
use crate::review::{ReviewAnswer, ReviewPorts};
use crate::work_changes::in_order;

/// The ports of `work.review`.
pub struct WorkReviewPorts {
    /// The works and the scans of their states.
    pub works: Arc<dyn WorkStore>,
    /// The comparison of two scans.
    pub comparer: Arc<ScanComparer>,
    /// The reviews.
    pub review: Arc<ReviewPorts>,
}

impl WorkReviewPorts {
    fn project(&self, id: u64) -> Result<ProjectId, CodedError> {
        self.review.project(id)
    }
}

/// The input of `work.review`: the project and the work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkReviewInput {
    /// Id of the project.
    pub project: u64,
    /// Id of the work.
    pub work: u64,
}

/// The comparison of a work, held to the scans of its states.
struct WorkDiffs<'a> {
    ports: &'a WorkReviewPorts,
    project: ProjectId,
    work: WorkId,
    history: Vec<ScanEntry>,
}

impl ScanDiffs for WorkDiffs<'_> {
    fn compare(&self, request: &ComparisonRequest) -> Result<ScanComparison, CodedError> {
        self.ports
            .comparer
            .compare_among(request, &self.history, &|| {
                self.ports.works.work_scans(self.project, self.work)
            })
    }

    fn compare_metrics(&self, _: &MetricsRequest) -> Result<MetricComparison, CodedError> {
        Err(CodedError::new(ErrorCode::RequestInvalid))
    }
}

/// The name of the review of a work: the name of the work, or its id if that is no name.
fn review_name(work: &Work) -> Result<ReviewName, CodedError> {
    ReviewName::new(format!("{WORK_REVIEW_NAME_PREFIX}{}", work.name))
        .or_else(|_| ReviewName::new(format!("{WORK_REVIEW_NAME_PREFIX}{}", work.id.get())))
        .map_err(|_| CodedError::new(ErrorCode::RequestInvalid))
}

/// Makes the review of the work from the comparison, or gives the review that exists the new
/// scope: what it has stays, the new items come in open.
fn save(
    ports: &WorkReviewPorts,
    (project, work): (ProjectId, &Work),
    started: Started,
) -> Result<ReviewId, CodedError> {
    let review = &ports.review;
    let now = review.clock.now();
    let existing = review
        .store
        .reviews(project)?
        .into_iter()
        .find(|one| one.work.is_some_and(|link| link.work == work.id));
    if let Some(found) = existing {
        let change = ScopeChange {
            scope: started.scope,
            items: started.items,
            now,
        };
        review.store.change_scope(project, found.id, &change)?;
        return Ok(found.id);
    }
    let made = review.store.create_review(&NewReview {
        project,
        name: review_name(work)?,
        scope: started.scope,
        author: review.author.clone(),
        work: Some(ReviewWork {
            work: work.id,
            follows: true,
        }),
        items: started.items,
        now,
    })?;
    Ok(made.review.id)
}

fn start(
    ports: &WorkReviewPorts,
    project: ProjectId,
    input: &WorkReviewInput,
) -> Result<ReviewAnswer, CodedError> {
    let review = &ports.review;
    let id = WorkId::new(input.work);
    let work = ports.works.work(project, id)?;
    let fork = work.fork_commit.as_ref();
    let scans = ports.works.work_scans(project, id)?;
    let (history, base) =
        in_order(fork, fork, scans).ok_or_else(|| CodedError::new(ErrorCode::SnapshotNotFound))?;
    let newest = history.first().map(|entry| entry.snapshot.get());
    let request =
        CompareInput::between(project.get(), (Some(base), newest), Vec::new()).request(true)?;
    let diffs = WorkDiffs {
        ports,
        project,
        work: id,
        history,
    };
    let started = collect(&diffs, &request, review.window)?;
    let review_id = save(ports, (project, &work), started)?;
    review.answered(project, review_id)
}

project_command!(
    WorkReviewPorts,
    WorkReview,
    WorkReviewInput,
    ReviewAnswer,
    (
        WORK_REVIEW,
        WORK_REVIEW_TITLE,
        WORK_REVIEW_DESCRIPTION,
        false,
        Permission::Annotate
    ),
    |ports, project, input| start(ports, project, input)
);

/// Registers `work.review`.
///
/// # Errors
/// A coded error if the registry refuses the command (registered twice).
pub fn register_work_review(
    registry: &mut Registry,
    ports: &Arc<WorkReviewPorts>,
) -> Result<(), CodedError> {
    registry
        .register(WorkReview {
            ports: ports.clone(),
        })
        .map_err(CodedError::caused_by)
}
