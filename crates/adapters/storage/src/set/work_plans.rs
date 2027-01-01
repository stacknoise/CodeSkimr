//! The plans that agents hand in for a work and the decisions of the person (ADR 0317), kept in
//! `instruction_state` of the catalog like the other marks of a work.
//!
//! Several processes write here (the MCP server hands in plans, the app records decisions), so
//! every change reads and writes inside one transaction that holds the write lock: a decision
//! lands on the version the person saw or is refused with `WRK-303`.

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{PlanDecision, PlanState, WorkPlan, WorkPlans};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{ProjectId, Timestamp, WorkId};
use rusqlite::{Connection, OptionalExtension, params};

use super::SqliteStore;
use super::consts::{
    INSTRUCTION_STATE_GET, INSTRUCTION_STATE_SET, WORK_KEY_PLAN, WORK_KEY_PLAN_COMMENT,
    WORK_KEY_PLAN_STATE, WORK_KEY_PLAN_VERSION, WORK_KEY_PLAN_WRITES, WORK_KEY_PLAN_WRITTEN,
    WORK_PLAN_NO_COMMENT, WORK_PLAN_WRITES_SEPARATOR, WORK_PLAN_WRITES_WINDOW_SECONDS,
};
use crate::codec::column_int;
use crate::error::StorageError;

/// The version of a plan that was handed in first.
const FIRST_VERSION: u32 = 1;

/// A failure of the database as a coded failure.
fn database(error: rusqlite::Error) -> CodedError {
    CodedError::from(StorageError::from(error))
}

/// One project and work, whose keys are read and written on one connection.
struct Slot<'a> {
    conn: &'a Connection,
    project: ProjectId,
    work: WorkId,
}

impl Slot<'_> {
    fn project_column(&self) -> Result<i64, CodedError> {
        column_int(self.project.get()).map_err(CodedError::from)
    }

    fn get(&self, prefix: &str) -> Result<Option<String>, CodedError> {
        self.conn
            .query_row(
                INSTRUCTION_STATE_GET,
                params![self.project_column()?, format!("{prefix}{}", self.work)],
                |row| row.get(0),
            )
            .optional()
            .map_err(database)
    }

    fn set(&self, prefix: &str, value: &str) -> Result<(), CodedError> {
        self.conn
            .execute(
                INSTRUCTION_STATE_SET,
                params![
                    self.project_column()?,
                    format!("{prefix}{}", self.work),
                    value
                ],
            )
            .map_err(database)?;
        Ok(())
    }

    fn state(&self) -> Result<PlanState, CodedError> {
        Ok(self
            .get(WORK_KEY_PLAN_STATE)?
            .and_then(|word| word.parse::<PlanState>().ok())
            .unwrap_or(PlanState::Waiting))
    }

    fn version(&self) -> Result<u32, CodedError> {
        Ok(self
            .get(WORK_KEY_PLAN_VERSION)?
            .and_then(|text| text.parse().ok())
            .unwrap_or_default())
    }

    fn read(&self) -> Result<Option<WorkPlan>, CodedError> {
        let Some(text) = self.get(WORK_KEY_PLAN)? else {
            return Ok(None);
        };
        let written = self
            .get(WORK_KEY_PLAN_WRITTEN)?
            .and_then(|stored| stored.parse().ok())
            .unwrap_or_default();
        Ok(Some(WorkPlan {
            text,
            version: self.version()?,
            state: self.state()?,
            comment: self
                .get(WORK_KEY_PLAN_COMMENT)?
                .filter(|kept| !kept.is_empty()),
            written: Timestamp(written),
        }))
    }

    fn written(&self) -> Result<WorkPlan, CodedError> {
        self.read()?
            .ok_or_else(|| CodedError::new(ErrorCode::WorkPlanNotFound))
    }

    fn put(&self, text: &str, now: Timestamp) -> Result<WorkPlan, CodedError> {
        let before = self.read()?;
        let version = before
            .as_ref()
            .map_or(FIRST_VERSION, |kept| kept.version.saturating_add(1));
        let state = match before.map(|kept| kept.state) {
            Some(PlanState::Approved | PlanState::WaitingAfterApproval) => {
                PlanState::WaitingAfterApproval
            }
            _ => PlanState::Waiting,
        };
        self.set(WORK_KEY_PLAN, text)?;
        self.set(WORK_KEY_PLAN_VERSION, &version.to_string())?;
        self.set(WORK_KEY_PLAN_STATE, state.label())?;
        self.set(WORK_KEY_PLAN_COMMENT, WORK_PLAN_NO_COMMENT)?;
        self.set(WORK_KEY_PLAN_WRITTEN, &now.0.to_string())?;
        self.written()
    }

    fn decide(&self, decision: PlanDecision<'_>) -> Result<WorkPlan, CodedError> {
        let kept = self.written()?;
        if kept.version != decision.version {
            return Err(CodedError::new(ErrorCode::WorkPlanChanged));
        }
        self.set(WORK_KEY_PLAN_STATE, decision.state.label())?;
        self.set(WORK_KEY_PLAN_COMMENT, decision.comment.unwrap_or_default())?;
        self.written()
    }

    fn count_write(&self, (now, limit): (Timestamp, u32)) -> Result<(), CodedError> {
        let hour = now.0.div_euclid(WORK_PLAN_WRITES_WINDOW_SECONDS);
        let stored = self.get(WORK_KEY_PLAN_WRITES)?;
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
        self.set(WORK_KEY_PLAN_WRITES, &value)
    }
}

/// The plan of a slot.
fn read_of(slot: &Slot<'_>) -> Result<Option<WorkPlan>, CodedError> {
    slot.read()
}

impl SqliteStore {
    /// Runs `change` on the keys of the plan of a work inside one exclusive transaction.
    fn with_plan<T>(
        &self,
        (project, work): (ProjectId, WorkId),
        change: impl FnOnce(&Slot<'_>) -> Result<T, CodedError>,
    ) -> Result<T, CodedError> {
        self.registry.exclusively(|conn| {
            change(&Slot {
                conn,
                project,
                work,
            })
        })
    }
}

impl WorkPlans for SqliteStore {
    fn plan(&self, project: ProjectId, work: WorkId) -> Result<Option<WorkPlan>, CodedError> {
        self.with_plan((project, work), read_of)
    }

    fn put_plan(
        &self,
        project: ProjectId,
        work: WorkId,
        text: &str,
        now: Timestamp,
    ) -> Result<WorkPlan, CodedError> {
        self.with_plan((project, work), |slot| slot.put(text, now))
    }

    fn decide_plan(
        &self,
        project: ProjectId,
        work: WorkId,
        decision: PlanDecision<'_>,
    ) -> Result<WorkPlan, CodedError> {
        self.with_plan((project, work), |slot| slot.decide(decision))
    }

    fn count_plan_write(
        &self,
        project: ProjectId,
        work: WorkId,
        window: (Timestamp, u32),
    ) -> Result<(), CodedError> {
        self.with_plan((project, work), |slot| slot.count_write(window))
    }
}
