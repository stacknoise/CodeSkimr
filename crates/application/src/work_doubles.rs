//! A store of works in memory for the tests of the polling and of the reading of the states
//! (ADR 0315; tests only).

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    CommitHash, ProjectId, SnapshotId, TaskSource, Timestamp, Work, WorkId, WorkKind, WorkName,
    WorkPhase, WorkTask,
};

use crate::error::CodedError;
use crate::ports::WorkStore;

#[derive(Default)]
pub(crate) struct FakeStore {
    pub(crate) works: Mutex<Vec<Work>>,
    pub(crate) writes: AtomicUsize,
    pub(crate) marked: Mutex<Vec<(SnapshotId, WorkId)>>,
    pub(crate) expired: AtomicUsize,
}

impl WorkStore for FakeStore {
    fn follow_work(
        &self,
        project: ProjectId,
        kind: WorkKind,
        name: &WorkName,
        now: Timestamp,
    ) -> Result<Work, CodedError> {
        self.writes.fetch_add(1, Ordering::SeqCst);
        let mut works = self
            .works
            .lock()
            .map_err(|_| CodedError::new(ErrorCode::WorkNotFound))?;
        if let Some(found) = works.iter().find(|work| &work.name == name) {
            return Ok(found.clone());
        }
        let id = WorkId::new(u64::try_from(works.len()).unwrap_or_default() + 1);
        let work = Work {
            id,
            project,
            kind,
            name: name.clone(),
            phase: WorkPhase::Work,
            fork_commit: None,
            task: None,
            created: now,
            updated: now,
            ended: None,
        };
        works.push(work.clone());
        Ok(work)
    }

    fn works(&self, _project: ProjectId) -> Result<Vec<Work>, CodedError> {
        Ok(self
            .works
            .lock()
            .map(|works| works.clone())
            .unwrap_or_default())
    }

    fn work(&self, _project: ProjectId, _id: WorkId) -> Result<Work, CodedError> {
        Err(CodedError::new(ErrorCode::WorkNotFound))
    }

    fn set_phase(
        &self,
        _: ProjectId,
        id: WorkId,
        phase: WorkPhase,
        now: Timestamp,
    ) -> Result<(), CodedError> {
        let mut works = self
            .works
            .lock()
            .map_err(|_| CodedError::new(ErrorCode::WorkNotFound))?;
        let work = works
            .iter_mut()
            .find(|work| work.id == id)
            .ok_or_else(|| CodedError::new(ErrorCode::WorkNotFound))?;
        work.phase = phase;
        work.ended = phase.is_ended().then_some(now);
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
        Ok(())
    }

    fn mark_work_state(
        &self,
        _: ProjectId,
        snapshot: SnapshotId,
        work: WorkId,
    ) -> Result<(), CodedError> {
        if let Ok(mut marked) = self.marked.lock() {
            marked.push((snapshot, work));
        }
        Ok(())
    }

    fn expire_work_states(&self, _: ProjectId, _: WorkId, _: u32) -> Result<u64, CodedError> {
        self.expired.fetch_add(1, Ordering::SeqCst);
        Ok(u64::MIN)
    }

    fn expire_ended_work_states(&self, _: ProjectId, _: Timestamp) -> Result<u64, CodedError> {
        Ok(u64::MIN)
    }
}
