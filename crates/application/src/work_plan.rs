//! The plan an agent hands in and the answer of the person (ADR 0317). One desk serves the two
//! MCP tools and the commands of the interface, so both see the same rules: the text of the plan
//! is foreign, it is cleaned and limited here and never goes into a log or an error.

use std::sync::Arc;

use codeskimr_domain::{
    MAX_WORK_NAME_CHARS, ProjectId, Work, WorkId, WorkKind, WorkName, WorkPhase, is_hidden,
};

use crate::consts::{WORK_PLAN_LINE_BREAK, WORK_PLAN_MAX_COMMENT_CHARS};
use crate::error::CodedError;
use crate::ports::{
    Clock, PlanDecision, PlanState, ReviewObjections, ScanEntry, WorkPlan, WorkPlans, WorkSignals,
    WorkStore,
};
use crate::review::objection::views;
use crate::review::{ReviewReaders, ReviewReads};
use crate::work_copy::{CopyItem, CopyLimits, copy_text};
use codeskimr_codes::ErrorCode;

/// The limits of the plans (`work.plan_*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlanLimits {
    /// Most characters of a plan.
    pub chars: usize,
    /// Most plans handed in per work and hour.
    pub writes_per_hour: u32,
}

/// Everything the plan of a work needs: the works, their plans, the switch per project and what
/// the review of the work holds.
pub struct WorkPlanDesk {
    /// The works of a project.
    pub works: Arc<dyn WorkStore>,
    /// Whether a project follows its branches (ADR 0316).
    pub signals: Arc<dyn WorkSignals>,
    /// The plans.
    pub plans: Arc<dyn WorkPlans>,
    /// The time.
    pub clock: Arc<dyn Clock>,
    /// The review of a work, for the objections that go back to the agent.
    pub reviews: ReviewReaders,
    /// The objections of the reviews.
    pub objections: Arc<dyn ReviewObjections>,
    /// The limits of the plans.
    pub limits: PlanLimits,
    /// The limits of the text to copy, which the objections are put into.
    pub copy: CopyLimits,
}

/// What an agent is told after it handed in a plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlanReceipt {
    /// The version of the plan that was stored.
    pub version: u32,
    /// Where it stands, always waiting for the person.
    pub state: PlanState,
}

/// What an agent reads of the decision of the person.
#[derive(Clone, PartialEq, Eq)]
pub struct Feedback {
    /// The branch the answer is for.
    pub branch: String,
    /// The plan, `None` if none was handed in.
    pub plan: Option<WorkPlan>,
    /// The open objections of the review of the work as the text to copy, empty if none.
    pub objections_text: String,
    /// How many objections there are.
    pub objections: usize,
}

impl std::fmt::Debug for Feedback {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.debug_struct(crate::consts::WORK_PLAN_FEEDBACK_DEBUG_NAME)
            .field(
                crate::consts::WORK_PLAN_DEBUG_STATE,
                &self.plan.as_ref().map(|plan| plan.state),
            )
            .field(
                crate::consts::WORK_PLAN_FEEDBACK_DEBUG_OBJECTIONS,
                &self.objections,
            )
            .finish_non_exhaustive()
    }
}

/// The text without control and invisible characters, except the line break; trimmed.
#[must_use]
pub fn clean_plan(text: &str) -> String {
    text.lines()
        .map(|line| {
            line.chars()
                .filter(|each| !is_hidden(*each))
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join(WORK_PLAN_LINE_BREAK)
        .trim()
        .to_owned()
}

/// A work that an agent may hand a plan in for: a running branch in the phase plan or work.
fn takes_plan(work: &Work) -> bool {
    work.kind == WorkKind::Branch && matches!(work.phase, WorkPhase::Plan | WorkPhase::Work)
}

/// The newest state of a work that is not its fork state.
fn newest_state(
    scans: &[ScanEntry],
    fork: Option<&codeskimr_domain::CommitHash>,
) -> Option<codeskimr_domain::SnapshotId> {
    scans
        .iter()
        .find(|entry| entry.commit.as_ref() != fork)
        .map(|entry| entry.snapshot)
}

impl WorkPlanDesk {
    fn require_followed(&self, project: ProjectId) -> Result<(), CodedError> {
        if self.signals.is_followed(project)? {
            Ok(())
        } else {
            Err(CodedError::new(ErrorCode::WorkNotFollowed))
        }
    }

    /// The running work of the branch `branch`; without a branch the one running work of the
    /// project that has a plan (it waits in the phase plan, or the person approved it and it works).
    fn find(&self, project: ProjectId, branch: Option<&str>) -> Result<Work, CodedError> {
        let running = self
            .works
            .works(project)?
            .into_iter()
            .filter(|work| work.kind == WorkKind::Branch && !work.phase.is_ended());
        let mut found = Vec::new();
        for work in running {
            let wanted = match branch {
                Some(name) => work.name == checked_branch(name)?,
                None => {
                    work.phase == WorkPhase::Plan || self.plans.plan(project, work.id)?.is_some()
                }
            };
            if wanted {
                found.push(work);
            }
        }
        match (found.pop(), found.is_empty()) {
            (Some(work), true) => Ok(work),
            _ => Err(CodedError::new(ErrorCode::WorkForBranchNotFound)),
        }
    }

    /// Stores the plan of an agent for the work of `branch` and waits for the person.
    ///
    /// # Errors
    /// `WRK-401` if the project does not follow its branches, `WRK-101` for an empty or too long
    /// plan or a bad branch name, `WRK-202` if no work fits, `WRK-505` over the limit per hour, or
    /// a coded failure of the store.
    pub fn submit(
        &self,
        project: ProjectId,
        (branch, plan): (Option<&str>, &str),
    ) -> Result<PlanReceipt, CodedError> {
        self.require_followed(project)?;
        let text = clean_plan(plan);
        if text.is_empty() || text.chars().count() > self.limits.chars {
            return Err(CodedError::new(ErrorCode::WorkPlanInvalid));
        }
        let work = self.find(project, branch)?;
        if !takes_plan(&work) {
            return Err(CodedError::new(ErrorCode::WorkForBranchNotFound));
        }
        let now = self.clock.now();
        self.plans
            .count_plan_write(project, work.id, (now, self.limits.writes_per_hour))?;
        let stored = self.plans.put_plan(project, work.id, &text, now)?;
        self.works
            .set_phase(project, work.id, WorkPhase::Plan, now)?;
        Ok(PlanReceipt {
            version: stored.version,
            state: stored.state,
        })
    }

    /// The decision of the person on the plan and the open objections of the review of the work.
    ///
    /// # Errors
    /// `WRK-401`, `WRK-101` for a bad branch name, `WRK-202`, or a coded failure of a store.
    pub fn feedback(
        &self,
        project: ProjectId,
        branch: Option<&str>,
    ) -> Result<Feedback, CodedError> {
        self.require_followed(project)?;
        let work = self.find(project, branch)?;
        let plan = self.plans.plan(project, work.id)?;
        let (objections_text, objections) = self.objections_of(project, &work)?;
        Ok(Feedback {
            branch: work.name.as_str().to_owned(),
            plan,
            objections_text,
            objections,
        })
    }

    /// The text to copy of the open objections of the review that follows the work, and their number.
    fn objections_of(
        &self,
        project: ProjectId,
        work: &Work,
    ) -> Result<(String, usize), CodedError> {
        let review = self
            .reviews
            .store
            .reviews(project)?
            .into_iter()
            .find(|one| {
                one.work
                    .as_ref()
                    .is_some_and(|followed| followed.follows && followed.work == work.id)
            });
        let scans = self.works.work_scans(project, work.id)?;
        let (Some(review), Some(snapshot)) =
            (review, newest_state(&scans, work.fork_commit.as_ref()))
        else {
            return Ok((String::new(), usize::MIN));
        };
        let reads = ReviewReads {
            states: self.reviews.states.as_ref(),
            digest: self.reviews.digest.as_ref(),
            files: self.reviews.files.as_ref(),
        };
        let found = views(
            reads,
            self.objections.as_ref(),
            (project, review.id),
            snapshot,
        )?;
        let items: Vec<CopyItem<'_>> = found
            .iter()
            .map(|view| CopyItem {
                kind: view.objection.kind,
                reason: &view.objection.reason,
                target: &view.target,
            })
            .collect();
        Ok((copy_text(&items, &self.copy), items.len()))
    }

    /// The plan of a work for the person, with no rule of the agent side (the tab "Plan").
    ///
    /// # Errors
    /// `WRK-201` if the project has no such work, or a coded failure of the store.
    pub fn plan_of(
        &self,
        project: ProjectId,
        work: WorkId,
    ) -> Result<Option<WorkPlan>, CodedError> {
        self.works.work(project, work)?;
        self.plans.plan(project, work)
    }

    /// Records the decision of the person on the plan of `version`. An approval moves a work that
    /// waits in the phase plan on to the phase work.
    ///
    /// # Errors
    /// `WRK-201`, `WRK-203` without a plan, `WRK-303` if the plan is of another version now,
    /// `WRK-101` for a comment that is too long, or a coded failure of the store.
    pub fn decide(
        &self,
        project: ProjectId,
        work: WorkId,
        (version, state, comment): (u32, PlanState, Option<&str>),
    ) -> Result<WorkPlan, CodedError> {
        if !state.is_decided() {
            return Err(CodedError::new(ErrorCode::RequestInvalid));
        }
        let kept = self.works.work(project, work)?;
        let comment = comment.map(clean_plan).filter(|text| !text.is_empty());
        if comment
            .as_deref()
            .is_some_and(|text| text.chars().count() > WORK_PLAN_MAX_COMMENT_CHARS)
        {
            return Err(CodedError::new(ErrorCode::WorkPlanInvalid));
        }
        let decided = self.plans.decide_plan(
            project,
            work,
            PlanDecision {
                version,
                state,
                comment: comment.as_deref(),
            },
        )?;
        if state == PlanState::Approved && kept.phase == WorkPhase::Plan {
            self.works
                .set_phase(project, work, WorkPhase::Work, self.clock.now())?;
        }
        Ok(decided)
    }
}

/// The branch name as given by an agent: one line of at most [`MAX_WORK_NAME_CHARS`] characters.
fn checked_branch(name: &str) -> Result<WorkName, CodedError> {
    if name.chars().count() > MAX_WORK_NAME_CHARS {
        return Err(CodedError::new(ErrorCode::WorkPlanInvalid));
    }
    WorkName::new(name).map_err(|_| CodedError::new(ErrorCode::WorkPlanInvalid))
}
