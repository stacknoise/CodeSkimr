//! A desk of plans over memory for the tests of the tools of an agent (ADR 0317; tests only).
//! It holds one followed branch, `feature/example`, and stores plans without limits.

use std::sync::{Arc, Mutex};

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    CommitHash, ItemTarget, Objection, ProjectId, ReviewId, TaskSource, Timestamp, Work, WorkId,
    WorkKind, WorkName, WorkPhase, WorkTask,
};

use crate::error::CodedError;
use crate::ports::{
    Clock, PlanDecision, PlanState, ScanEntry, WorkPlan, WorkPlans, WorkSignals, WorkStore,
};
use crate::ports::{ReviewObjections, WorkNotable};
use crate::review::ReviewReaders;
use crate::work_copy::CopyLimits;
use crate::work_plan::{PlanLimits, WorkPlanDesk};

/// The branch that the desk of the tests follows.
pub const EXAMPLE_BRANCH: &str = "feature/example";
const EXAMPLE_ID: u64 = 1;
const PLAN_CHARS: usize = 4000;
const PLAN_WRITES: u32 = 6;
const COPY_NAME_CHARS: usize = 80;
const COPY_ITEMS: usize = 20;
const COPY_CHARS: usize = 4000;

/// One followed branch, its phase and plan, and the switch of the project.
struct World {
    followed: bool,
    phase: Mutex<WorkPhase>,
    plan: Mutex<Option<WorkPlan>>,
}

impl World {
    fn work(&self, project: ProjectId) -> Result<Work, CodedError> {
        let name = WorkName::new(EXAMPLE_BRANCH).map_err(CodedError::caused_by)?;
        let phase = *self
            .phase
            .lock()
            .map_err(|_| CodedError::new(ErrorCode::WorkNotFound))?;
        Ok(Work {
            id: WorkId::new(EXAMPLE_ID),
            project,
            kind: WorkKind::Branch,
            name,
            phase,
            fork_commit: None,
            task: None,
            created: Timestamp(1),
            updated: Timestamp(1),
            ended: None,
            end_commit: None,
        })
    }

    fn stored(&self) -> Result<std::sync::MutexGuard<'_, Option<WorkPlan>>, CodedError> {
        self.plan
            .lock()
            .map_err(|_| CodedError::new(ErrorCode::WorkPlanNotFound))
    }
}

impl WorkStore for World {
    fn follow_work(
        &self,
        project: ProjectId,
        _: WorkKind,
        _: &WorkName,
        _: Timestamp,
    ) -> Result<Work, CodedError> {
        self.work(project)
    }

    fn renew_work(
        &self,
        project: ProjectId,
        kind: WorkKind,
        name: &WorkName,
        now: Timestamp,
    ) -> Result<Work, CodedError> {
        self.follow_work(project, kind, name, now)
    }

    fn set_end_commit(
        &self,
        project: ProjectId,
        id: WorkId,
        commit: &CommitHash,
        now: Timestamp,
    ) -> Result<(), CodedError> {
        self.set_fork_commit(project, id, commit, now)
    }

    fn works(&self, project: ProjectId) -> Result<Vec<Work>, CodedError> {
        Ok(vec![self.work(project)?])
    }

    fn work(&self, project: ProjectId, _: WorkId) -> Result<Work, CodedError> {
        self.work(project)
    }

    fn set_phase(
        &self,
        _: ProjectId,
        _: WorkId,
        phase: WorkPhase,
        _: Timestamp,
    ) -> Result<(), CodedError> {
        *self
            .phase
            .lock()
            .map_err(|_| CodedError::new(ErrorCode::WorkNotFound))? = phase;
        Ok(())
    }

    fn set_fork_commit(
        &self,
        _: ProjectId,
        _: WorkId,
        _: &CommitHash,
        _: Timestamp,
    ) -> Result<(), CodedError> {
        Ok(())
    }

    fn set_task(
        &self,
        _: ProjectId,
        _: WorkId,
        _: Option<(&WorkTask, TaskSource)>,
        _: Timestamp,
    ) -> Result<(), CodedError> {
        Err(CodedError::new(ErrorCode::WorkNotFound))
    }

    fn mark_work_state(
        &self,
        _: ProjectId,
        _: codeskimr_domain::SnapshotId,
        _: WorkId,
    ) -> Result<(), CodedError> {
        Ok(())
    }

    fn work_scans(&self, _: ProjectId, _: WorkId) -> Result<Vec<ScanEntry>, CodedError> {
        Ok(Vec::new())
    }

    fn expire_work_states(&self, _: ProjectId, _: WorkId, _: u32) -> Result<u64, CodedError> {
        Ok(u64::MIN)
    }

    fn expire_ended_work_states(&self, _: ProjectId, _: Timestamp) -> Result<u64, CodedError> {
        Ok(u64::MIN)
    }
}

impl WorkSignals for World {
    fn request_resume(&self, _: ProjectId) -> Result<(), CodedError> {
        Ok(())
    }

    fn take_resume(&self, _: ProjectId) -> Result<bool, CodedError> {
        Ok(false)
    }

    fn is_followed(&self, _: ProjectId) -> Result<bool, CodedError> {
        Ok(self.followed)
    }

    fn set_followed(&self, _: ProjectId, _: bool) -> Result<(), CodedError> {
        Ok(())
    }

    fn seen_commit(&self, _: ProjectId, _: WorkId) -> Result<Option<CommitHash>, CodedError> {
        Ok(None)
    }

    fn set_seen_commit(&self, _: ProjectId, _: WorkId, _: &CommitHash) -> Result<(), CodedError> {
        Ok(())
    }

    fn forget_marks(&self, _: ProjectId, _: WorkId) -> Result<(), CodedError> {
        Ok(())
    }

    fn set_stopped(&self, _: ProjectId, _: bool) -> Result<(), CodedError> {
        Ok(())
    }

    fn is_stopped(&self, _: ProjectId) -> Result<bool, CodedError> {
        Ok(false)
    }

    fn notable(&self, _: ProjectId, _: WorkId) -> Result<Option<WorkNotable>, CodedError> {
        Ok(None)
    }

    fn set_notable(&self, _: ProjectId, _: WorkId, _: &WorkNotable) -> Result<(), CodedError> {
        Ok(())
    }
}

impl WorkPlans for World {
    fn plan(&self, _: ProjectId, _: WorkId) -> Result<Option<WorkPlan>, CodedError> {
        Ok(self.stored()?.clone())
    }

    fn put_plan(
        &self,
        _: ProjectId,
        _: WorkId,
        text: &str,
        now: Timestamp,
    ) -> Result<WorkPlan, CodedError> {
        let mut stored = self.stored()?;
        let version = stored.as_ref().map_or(1, |plan| plan.version + 1);
        let plan = WorkPlan {
            text: text.to_owned(),
            version,
            state: PlanState::Waiting,
            comment: None,
            written: now,
        };
        *stored = Some(plan.clone());
        Ok(plan)
    }

    fn decide_plan(
        &self,
        _: ProjectId,
        _: WorkId,
        decision: PlanDecision<'_>,
    ) -> Result<WorkPlan, CodedError> {
        let mut stored = self.stored()?;
        let plan = stored
            .as_mut()
            .ok_or_else(|| CodedError::new(ErrorCode::WorkPlanNotFound))?;
        if plan.version != decision.version {
            return Err(CodedError::new(ErrorCode::WorkPlanChanged));
        }
        plan.state = decision.state;
        plan.comment = decision.comment.map(str::to_owned);
        Ok(plan.clone())
    }

    fn count_plan_write(
        &self,
        _: ProjectId,
        _: WorkId,
        _: (Timestamp, u32),
    ) -> Result<(), CodedError> {
        Ok(())
    }
}

impl ReviewObjections for World {
    fn object(
        &self,
        _: ProjectId,
        _: ReviewId,
        _: &ItemTarget,
        _: &Objection,
    ) -> Result<(), CodedError> {
        Ok(())
    }

    fn withdraw(
        &self,
        _: ProjectId,
        _: ReviewId,
        _: &ItemTarget,
        _: Timestamp,
    ) -> Result<(), CodedError> {
        Err(CodedError::new(ErrorCode::ReviewNotFound))
    }

    fn objections(
        &self,
        _: ProjectId,
        _: ReviewId,
    ) -> Result<Vec<(ItemTarget, Objection)>, CodedError> {
        Ok(Vec::new())
    }
}

/// The desk over memory. `followed` is whether the project follows its branches; the branch
/// [`EXAMPLE_BRANCH`] waits for a plan.
#[must_use]
pub fn memory_desk(
    (clock, reviews): (Arc<dyn Clock>, ReviewReaders),
    followed: bool,
) -> Arc<WorkPlanDesk> {
    let world = Arc::new(World {
        followed,
        phase: Mutex::new(WorkPhase::Work),
        plan: Mutex::new(None),
    });
    Arc::new(WorkPlanDesk {
        works: world.clone(),
        signals: world.clone(),
        plans: world.clone(),
        clock,
        reviews,
        objections: world,
        limits: PlanLimits {
            chars: PLAN_CHARS,
            writes_per_hour: PLAN_WRITES,
        },
        copy: CopyLimits {
            name_chars: COPY_NAME_CHARS,
            items: COPY_ITEMS,
            chars: COPY_CHARS,
        },
    })
}
