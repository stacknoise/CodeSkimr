//! The commands `work.plan` and `work.plan_decide` (ADR 0317): the person reads the plan an agent
//! handed in and decides on it. Handing in a plan is an MCP tool, deciding is only this command,
//! and the decision names the version of the plan the person was shown. The text of a plan is
//! foreign text: the answer carries it as text, it is never executed and never part of an AI
//! prompt, a log or an error.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{PlanState, WorkPlan};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Registry, Request};
use codeskimr_application::work_plan::WorkPlanDesk;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Permission, ProjectId, WorkId};
use serde::{Deserialize, Serialize};

use crate::consts::{
    WORK_PLAN, WORK_PLAN_DECIDE, WORK_PLAN_DECIDE_DESCRIPTION, WORK_PLAN_DECIDE_TITLE,
    WORK_PLAN_DESCRIPTION, WORK_PLAN_OUT_DEBUG_NAME, WORK_PLAN_OUT_DEBUG_STATE,
    WORK_PLAN_OUT_DEBUG_VERSION, WORK_PLAN_TITLE,
};

/// The input of `work.plan`: the project and the work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkPlanInput {
    /// Id of the project.
    pub project: u64,
    /// Id of the work.
    pub work: u64,
}

/// The plan of a work as the person reads it. `text` and `comment` are untrusted text.
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct PlanOut {
    /// The cleaned text of the plan.
    pub text: String,
    /// The version of the plan; a decision names it.
    pub version: u32,
    /// `waiting`, `changed_after_approval`, `approved` or `changes_requested`.
    pub state: &'static str,
    /// What the person wrote with their decision.
    pub comment: Option<String>,
    /// When the plan was handed in, in seconds since the epoch.
    pub written: i64,
}

impl From<WorkPlan> for PlanOut {
    fn from(plan: WorkPlan) -> Self {
        Self {
            text: plan.text,
            version: plan.version,
            state: plan.state.label(),
            comment: plan.comment,
            written: plan.written.0,
        }
    }
}

/// The answer of both commands: the plan, `None` while no agent handed one in.
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct WorkPlanOut {
    /// The plan of the work.
    pub plan: Option<PlanOut>,
}

/// The answer holds the text of an agent: `Debug` shows only the version and the state.
impl std::fmt::Debug for WorkPlanOut {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct(WORK_PLAN_OUT_DEBUG_NAME)
            .field(
                WORK_PLAN_OUT_DEBUG_VERSION,
                &self.plan.as_ref().map(|plan| plan.version),
            )
            .field(
                WORK_PLAN_OUT_DEBUG_STATE,
                &self.plan.as_ref().map(|plan| plan.state),
            )
            .finish_non_exhaustive()
    }
}

/// Reads the plan of a work.
pub struct WorkPlanRead {
    /// The desk of the plans.
    pub desk: Arc<WorkPlanDesk>,
}

impl Command for WorkPlanRead {
    type Input = WorkPlanInput;
    type Output = WorkPlanOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(WORK_PLAN),
        title_key: WORK_PLAN_TITLE,
        description_key: WORK_PLAN_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project, `WRK-201` if the
    /// project has no such work.
    fn execute(&self, request: Request<'_, Self>) -> Result<WorkPlanOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let plan = self.desk.plan_of(
            ProjectId::new(request.input.project),
            WorkId::new(request.input.work),
        )?;
        Ok(WorkPlanOut {
            plan: plan.map(PlanOut::from),
        })
    }
}

/// The input of `work.plan_decide`: the work, the version the person was shown and the decision.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkPlanDecideInput {
    /// Id of the project.
    pub project: u64,
    /// Id of the work.
    pub work: u64,
    /// The version of the plan the person was shown.
    pub version: u32,
    /// `approved` or `changes_requested`.
    pub decision: String,
    /// What the person writes with it.
    #[serde(default)]
    pub comment: Option<String>,
}

/// Records the decision of the person on a plan.
pub struct WorkPlanDecide {
    /// The desk of the plans.
    pub desk: Arc<WorkPlanDesk>,
}

impl Command for WorkPlanDecide {
    type Input = WorkPlanDecideInput;
    type Output = WorkPlanOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(WORK_PLAN_DECIDE),
        title_key: WORK_PLAN_DECIDE_TITLE,
        description_key: WORK_PLAN_DECIDE_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::Annotate,
    };

    /// # Errors
    /// `AUTH-401` without the right to annotate, `REQ-` for a decision that is neither of the two,
    /// `WRK-201` for an unknown work, `WRK-203` without a plan, `WRK-303` if the plan is of
    /// another version now.
    fn execute(&self, request: Request<'_, Self>) -> Result<WorkPlanOut, CodedError> {
        access::require(request.principal, Permission::Annotate)?;
        let input = &request.input;
        let state = input
            .decision
            .parse::<PlanState>()
            .ok()
            .filter(|state| state.is_decided())
            .ok_or_else(|| CodedError::new(ErrorCode::RequestInvalid))?;
        let plan = self.desk.decide(
            ProjectId::new(input.project),
            WorkId::new(input.work),
            (input.version, state, input.comment.as_deref()),
        )?;
        Ok(WorkPlanOut {
            plan: Some(plan.into()),
        })
    }
}

/// Registers the two commands.
///
/// # Errors
/// A coded error if the registry refuses a command (registered twice).
pub fn register_plan(registry: &mut Registry, desk: &Arc<WorkPlanDesk>) -> Result<(), CodedError> {
    registry
        .register(WorkPlanRead { desk: desk.clone() })
        .map_err(CodedError::caused_by)?;
    registry
        .register(WorkPlanDecide { desk: desk.clone() })
        .map_err(CodedError::caused_by)
}
