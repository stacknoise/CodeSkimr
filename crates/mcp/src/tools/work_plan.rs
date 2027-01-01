//! `submit_plan` and `get_work_feedback` (ADR 0317): an agent hands in the plan of its work and
//! reads what the person answered.
//!
//! The plan and the branch name are foreign input: they are cleaned and capped by the desk, never
//! logged and never part of an error. The project must follow its branches (`work.follow`); a
//! client without the right `annotate` does not see the tools.

use codeskimr_application::access;
use codeskimr_application::ports::WorkPlan;
use codeskimr_application::work_plan::{Feedback, PlanReceipt};
use codeskimr_domain::Principal;
use serde::Serialize;
use serde_json::Value;

use super::{Tools, to_json};
use crate::args::{SubmitPlanArgs, WorkFeedbackArgs};
use crate::consts::{
    GET_WORK_FEEDBACK_PERMISSION, SUBMIT_PLAN_NOTE, SUBMIT_PLAN_PERMISSION, WORK_FEEDBACK_FRAME,
};
use crate::error::McpError;

/// What `submit_plan` answers.
#[derive(Serialize)]
struct ReceiptAnswer {
    /// The version of the stored plan.
    version: u32,
    /// `waiting`, or `changed_after_approval` if an approved plan was replaced.
    state: &'static str,
    note: &'static str,
}

/// The plan as the agent reads it back.
#[derive(Serialize)]
struct PlanAnswer {
    version: u32,
    /// `waiting`, `changed_after_approval`, `approved` or `changes_requested`.
    state: &'static str,
    /// What the person wrote with the decision.
    comment: Option<String>,
    /// The plan of the last version, so an agent that lost it can read it.
    text: String,
}

impl PlanAnswer {
    fn of(plan: WorkPlan) -> Self {
        Self {
            version: plan.version,
            state: plan.state.label(),
            comment: plan.comment,
            text: plan.text,
        }
    }
}

/// What `get_work_feedback` answers.
#[derive(Serialize)]
struct FeedbackAnswer {
    frame: &'static str,
    branch: String,
    /// `None` if no plan was handed in.
    plan: Option<PlanAnswer>,
    /// How many open objections the review of the work holds.
    objections: usize,
    /// The open objections as the text to copy; empty if there are none.
    objections_text: String,
}

impl FeedbackAnswer {
    fn of(feedback: Feedback) -> Self {
        Self {
            frame: WORK_FEEDBACK_FRAME,
            branch: feedback.branch,
            plan: feedback.plan.map(PlanAnswer::of),
            objections: feedback.objections,
            objections_text: feedback.objections_text,
        }
    }
}

impl Tools {
    /// Hands in the plan of the work of a branch; the person decides on it in the tab "Plan".
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not annotate, `MCP-201` for the project, `WRK-401` if the
    /// project does not follow its branches, `WRK-101` for an empty or too long plan or a bad
    /// branch name, `WRK-202` if no work fits and `WRK-505` over the limit per hour.
    pub fn submit_plan(
        &self,
        principal: &Principal,
        args: &SubmitPlanArgs,
    ) -> Result<Value, McpError> {
        access::require(principal, SUBMIT_PLAN_PERMISSION)?;
        let project = self.project(args.project)?.id;
        let receipt: PlanReceipt = self
            .work_plans()
            .submit(project, (args.branch.as_deref(), &args.plan))?;
        to_json(&ReceiptAnswer {
            version: receipt.version,
            state: receipt.state.label(),
            note: SUBMIT_PLAN_NOTE,
        })
    }

    /// The decision of the person on the plan and the open objections of the review of the work.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not annotate, `MCP-201` for the project, `WRK-401`,
    /// `WRK-101` for a bad branch name and `WRK-202` if no work fits.
    pub fn get_work_feedback(
        &self,
        principal: &Principal,
        args: &WorkFeedbackArgs,
    ) -> Result<Value, McpError> {
        access::require(principal, GET_WORK_FEEDBACK_PERMISSION)?;
        let project = self.project(args.project)?.id;
        let feedback = self
            .work_plans()
            .feedback(project, args.branch.as_deref())?;
        to_json(&FeedbackAnswer::of(feedback))
    }
}
