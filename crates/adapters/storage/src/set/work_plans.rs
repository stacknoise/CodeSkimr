//! The plans that agents hand in for a work and the decisions of the person (ADR 0317), kept in
//! `instruction_state` of the catalog like the other marks of a work.

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{PlanDecision, PlanState, WorkPlan, WorkPlans};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{ProjectId, Timestamp, WorkId};

use super::SqliteStore;
use super::consts::{
    WORK_KEY_PLAN, WORK_KEY_PLAN_COMMENT, WORK_KEY_PLAN_STATE, WORK_KEY_PLAN_VERSION,
    WORK_KEY_PLAN_WRITES, WORK_KEY_PLAN_WRITTEN, WORK_PLAN_WRITES_SEPARATOR,
    WORK_PLAN_WRITES_WINDOW_SECONDS,
};

/// The version of a plan that was handed in first.
const FIRST_VERSION: u32 = 1;

impl SqliteStore {
    fn plan_text(
        &self,
        project: ProjectId,
        prefix: &str,
        work: WorkId,
    ) -> Result<Option<String>, CodedError> {
        self.registry
            .state_label(project, &format!("{prefix}{work}"))
            .map_err(CodedError::from)
    }

    fn set_plan_text(
        &self,
        project: ProjectId,
        prefix: &str,
        (work, text): (WorkId, &str),
    ) -> Result<(), CodedError> {
        self.registry
            .set_state_label(project, &format!("{prefix}{work}"), text)
            .map_err(CodedError::from)
    }

    fn plan_state_of(&self, project: ProjectId, work: WorkId) -> Result<PlanState, CodedError> {
        let stored = self.plan_text(project, WORK_KEY_PLAN_STATE, work)?;
        Ok(stored
            .as_deref()
            .and_then(|word| word.parse::<PlanState>().ok())
            .unwrap_or(PlanState::Waiting))
    }

    fn plan_version_of(&self, project: ProjectId, work: WorkId) -> Result<u32, CodedError> {
        let stored = self.plan_text(project, WORK_KEY_PLAN_VERSION, work)?;
        Ok(stored
            .and_then(|text| text.parse().ok())
            .unwrap_or_default())
    }

    fn read_plan(&self, project: ProjectId, work: WorkId) -> Result<Option<WorkPlan>, CodedError> {
        let Some(text) = self.plan_text(project, WORK_KEY_PLAN, work)? else {
            return Ok(None);
        };
        let written = self
            .plan_text(project, WORK_KEY_PLAN_WRITTEN, work)?
            .and_then(|stored| stored.parse().ok())
            .unwrap_or_default();
        Ok(Some(WorkPlan {
            text,
            version: self.plan_version_of(project, work)?,
            state: self.plan_state_of(project, work)?,
            comment: self
                .plan_text(project, WORK_KEY_PLAN_COMMENT, work)?
                .filter(|comment| !comment.is_empty()),
            written: Timestamp(written),
        }))
    }
}

impl WorkPlans for SqliteStore {
    fn plan(&self, project: ProjectId, work: WorkId) -> Result<Option<WorkPlan>, CodedError> {
        self.read_plan(project, work)
    }

    fn put_plan(
        &self,
        project: ProjectId,
        work: WorkId,
        text: &str,
        now: Timestamp,
    ) -> Result<WorkPlan, CodedError> {
        let before = self.read_plan(project, work)?;
        let version = before
            .as_ref()
            .map_or(FIRST_VERSION, |kept| kept.version.saturating_add(1));
        let state = match before.map(|kept| kept.state) {
            Some(PlanState::Approved | PlanState::WaitingAfterApproval) => {
                PlanState::WaitingAfterApproval
            }
            _ => PlanState::Waiting,
        };
        self.set_plan_text(project, WORK_KEY_PLAN, (work, text))?;
        self.set_plan_text(project, WORK_KEY_PLAN_VERSION, (work, &version.to_string()))?;
        self.set_plan_text(project, WORK_KEY_PLAN_STATE, (work, state.label()))?;
        self.set_plan_text(project, WORK_KEY_PLAN_COMMENT, (work, ""))?;
        self.set_plan_text(project, WORK_KEY_PLAN_WRITTEN, (work, &now.0.to_string()))?;
        self.read_plan(project, work)?
            .ok_or_else(|| CodedError::new(ErrorCode::WorkPlanNotFound))
    }

    fn decide_plan(
        &self,
        project: ProjectId,
        work: WorkId,
        decision: PlanDecision<'_>,
    ) -> Result<WorkPlan, CodedError> {
        let Some(kept) = self.read_plan(project, work)? else {
            return Err(CodedError::new(ErrorCode::WorkPlanNotFound));
        };
        if kept.version != decision.version {
            return Err(CodedError::new(ErrorCode::WorkPlanChanged));
        }
        self.set_plan_text(project, WORK_KEY_PLAN_STATE, (work, decision.state.label()))?;
        self.set_plan_text(
            project,
            WORK_KEY_PLAN_COMMENT,
            (work, decision.comment.unwrap_or_default()),
        )?;
        self.read_plan(project, work)?
            .ok_or_else(|| CodedError::new(ErrorCode::WorkPlanNotFound))
    }

    fn count_plan_write(
        &self,
        project: ProjectId,
        work: WorkId,
        (now, limit): (Timestamp, u32),
    ) -> Result<(), CodedError> {
        let hour = now.0.div_euclid(WORK_PLAN_WRITES_WINDOW_SECONDS);
        let stored = self.plan_text(project, WORK_KEY_PLAN_WRITES, work)?;
        let count = stored
            .as_deref()
            .and_then(|text| text.split_once(WORK_PLAN_WRITES_SEPARATOR))
            .filter(|(kept_hour, _)| kept_hour.parse() == Ok(hour))
            .and_then(|(_, kept_count)| kept_count.parse::<u32>().ok())
            .unwrap_or_default();
        if count >= limit {
            return Err(CodedError::new(ErrorCode::WorkPlanWritesOverLimit));
        }
        let value = format!(
            "{hour}{WORK_PLAN_WRITES_SEPARATOR}{}",
            count.saturating_add(1)
        );
        self.set_plan_text(project, WORK_KEY_PLAN_WRITES, (work, &value))
    }
}
