//! The plan an agent hands in before it works and the answer of the person (ADR 0317; adapter:
//! `codeskimr_storage`).

use std::fmt;

use codeskimr_domain::{ProjectId, Timestamp, WorkId};

use crate::consts::{
    PLAN_STATE_APPROVED, PLAN_STATE_CHANGES_REQUESTED, PLAN_STATE_WAITING,
    PLAN_STATE_WAITING_AFTER_APPROVAL,
};
use crate::error::CodedError;

/// Where a plan stands: it waits for the person, they approved it, or they asked for changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanState {
    /// The person has not decided on this version.
    Waiting,
    /// The person has not decided on this version, but approved an earlier one: the plan changed
    /// after an approval, so the approval does not hold.
    WaitingAfterApproval,
    /// The person approved this version.
    Approved,
    /// The person asked for changes to this version.
    ChangesRequested,
}

impl PlanState {
    /// The word that is stored and shown.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Waiting => PLAN_STATE_WAITING,
            Self::WaitingAfterApproval => PLAN_STATE_WAITING_AFTER_APPROVAL,
            Self::Approved => PLAN_STATE_APPROVED,
            Self::ChangesRequested => PLAN_STATE_CHANGES_REQUESTED,
        }
    }

    /// The state a stored or received word means, `None` for an unknown word.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        [
            Self::Waiting,
            Self::WaitingAfterApproval,
            Self::Approved,
            Self::ChangesRequested,
        ]
        .into_iter()
        .find(|state| state.label() == word)
    }

    /// Whether the person has decided (approved or asked for changes).
    #[must_use]
    pub const fn is_decided(self) -> bool {
        matches!(self, Self::Approved | Self::ChangesRequested)
    }
}

/// The plan of a work. The text and the comment are foreign or typed text: `Debug` shows only
/// their lengths, so they never reach a log.
#[derive(Clone, PartialEq, Eq)]
pub struct WorkPlan {
    /// The cleaned text of the plan.
    pub text: String,
    /// Counts up with every plan that is handed in; the person decides on one version.
    pub version: u32,
    /// Where the plan stands.
    pub state: PlanState,
    /// What the person wrote with their decision.
    pub comment: Option<String>,
    /// When the plan was handed in.
    pub written: Timestamp,
}

impl fmt::Debug for WorkPlan {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct(crate::consts::WORK_PLAN_DEBUG_NAME)
            .field(crate::consts::WORK_PLAN_DEBUG_TEXT, &self.text.len())
            .field(crate::consts::WORK_PLAN_DEBUG_VERSION, &self.version)
            .field(crate::consts::WORK_PLAN_DEBUG_STATE, &self.state)
            .field(
                crate::consts::WORK_PLAN_DEBUG_COMMENT,
                &self.comment.as_ref().map(String::len),
            )
            .finish()
    }
}

/// What the store keeps of the plans of the works of a project.
pub trait WorkPlans: Send + Sync {
    /// The plan of a work, `None` if no plan was handed in.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn plan(&self, project: ProjectId, work: WorkId) -> Result<Option<WorkPlan>, CodedError>;

    /// Stores `text` as the new plan of the work: the version counts up and the state is waiting,
    /// also after an approval (then `WaitingAfterApproval`); the comment is cleared.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn put_plan(
        &self,
        project: ProjectId,
        work: WorkId,
        text: &str,
        now: Timestamp,
    ) -> Result<WorkPlan, CodedError>;

    /// Records the decision of the person on the plan of `version`.
    ///
    /// # Errors
    /// `WRK-203` if the work has no plan, `WRK-303` if the plan is of another version now, or a
    /// coded failure of the `STO` group.
    fn decide_plan(
        &self,
        project: ProjectId,
        work: WorkId,
        decision: PlanDecision<'_>,
    ) -> Result<WorkPlan, CodedError>;

    /// Counts one plan handed in for the work in the hour of `window.0`; `window.1` is the limit.
    ///
    /// # Errors
    /// `WRK-505` if `window.1` plans were handed in already in this hour, or a coded failure of the
    /// `STO` group.
    fn count_plan_write(
        &self,
        project: ProjectId,
        work: WorkId,
        window: (Timestamp, u32),
    ) -> Result<(), CodedError>;
}

/// The decision of the person: on which version, what they decided and what they wrote.
#[derive(Clone, Copy)]
pub struct PlanDecision<'a> {
    /// The version of the plan the person was shown.
    pub version: u32,
    /// `Approved` or `ChangesRequested`.
    pub state: PlanState,
    /// The comment of the person, cleaned.
    pub comment: Option<&'a str>,
}

impl fmt::Debug for PlanDecision<'_> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct(crate::consts::WORK_PLAN_DECISION_DEBUG_NAME)
            .field(crate::consts::WORK_PLAN_DEBUG_VERSION, &self.version)
            .field(crate::consts::WORK_PLAN_DEBUG_STATE, &self.state)
            .finish()
    }
}
