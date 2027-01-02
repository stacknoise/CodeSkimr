//! A store of works in memory for the tests of the polling and of the reading of the states
//! (ADR 0315; tests only).

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    CommitHash, ProjectId, ScanMode, ScanRefs, SnapshotId, TaskSource, Timestamp, Work, WorkId,
    WorkKind, WorkName, WorkPhase, WorkTask,
};

use crate::error::CodedError;
use crate::ports::{ScanEntry, WorkStore};

#[derive(Default)]
pub(crate) struct FakeStore {
    pub(crate) works: Mutex<Vec<Work>>,
    pub(crate) writes: AtomicUsize,
    pub(crate) marked: Mutex<Vec<(SnapshotId, WorkId)>>,
    pub(crate) expired: AtomicUsize,
    pub(crate) states: Mutex<Vec<ScanEntry>>,
}

/// A scan of the state of a work at `commit` (tests only).
pub(crate) fn state_at(snapshot: u64, commit: &str) -> Result<ScanEntry, CodedError> {
    Ok(ScanEntry {
        scan: snapshot,
        snapshot: SnapshotId::new(snapshot),
        created: Timestamp(1),
        commit: Some(CommitHash::new(commit).map_err(CodedError::caused_by)?),
        refs: ScanRefs::default(),
        release: None,
        base_scan: true,
        mode: ScanMode::Full,
        files: 0,
        symbols: 0,
        duration_ms: None,
        files_changed: None,
        program_version: None,
        origin: None,
        steps: Vec::new(),
        wrote: true,
    })
}

impl FakeStore {
    /// The running work of the name, else the newest one.
    fn newest(&self, name: &WorkName) -> Result<Option<Work>, CodedError> {
        let works = self
            .works
            .lock()
            .map_err(|_| CodedError::new(ErrorCode::WorkNotFound))?;
        Ok(works
            .iter()
            .filter(|work| &work.name == name)
            .max_by_key(|work| (!work.phase.is_ended(), work.id))
            .cloned())
    }

    /// Changes the work with this id.
    fn edit(&self, id: WorkId, change: impl FnOnce(&mut Work)) -> Result<(), CodedError> {
        let mut works = self
            .works
            .lock()
            .map_err(|_| CodedError::new(ErrorCode::WorkNotFound))?;
        let work = works
            .iter_mut()
            .find(|work| work.id == id)
            .ok_or_else(|| CodedError::new(ErrorCode::WorkNotFound))?;
        change(work);
        Ok(())
    }

    /// Adds a work in the phase `Work`.
    fn add(
        &self,
        (project, kind, name): (ProjectId, WorkKind, &WorkName),
        now: Timestamp,
    ) -> Result<Work, CodedError> {
        self.writes.fetch_add(1, Ordering::SeqCst);
        let mut works = self
            .works
            .lock()
            .map_err(|_| CodedError::new(ErrorCode::WorkNotFound))?;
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
            end_commit: None,
        };
        works.push(work.clone());
        Ok(work)
    }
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
        match self.newest(name)? {
            Some(found) => Ok(found),
            None => self.add((project, kind, name), now),
        }
    }

    fn renew_work(
        &self,
        project: ProjectId,
        kind: WorkKind,
        name: &WorkName,
        now: Timestamp,
    ) -> Result<Work, CodedError> {
        match self.newest(name)? {
            Some(found) if found.phase != WorkPhase::Done => Ok(found),
            _ => self.add((project, kind, name), now),
        }
    }

    fn set_end_commit(
        &self,
        _: ProjectId,
        id: WorkId,
        commit: &CommitHash,
        _: Timestamp,
    ) -> Result<(), CodedError> {
        self.edit(id, |work| work.end_commit = Some(commit.clone()))
    }

    fn works(&self, _project: ProjectId) -> Result<Vec<Work>, CodedError> {
        Ok(self
            .works
            .lock()
            .map(|works| works.clone())
            .unwrap_or_default())
    }

    fn work(&self, _project: ProjectId, id: WorkId) -> Result<Work, CodedError> {
        let works = self.works.lock().map(|works| works.clone());
        works
            .unwrap_or_default()
            .into_iter()
            .find(|work| work.id == id)
            .ok_or_else(|| CodedError::new(ErrorCode::WorkNotFound))
    }

    fn set_phase(
        &self,
        _: ProjectId,
        id: WorkId,
        phase: WorkPhase,
        now: Timestamp,
    ) -> Result<(), CodedError> {
        self.edit(id, |work| {
            work.phase = phase;
            work.ended = phase.is_ended().then_some(now);
        })
    }

    fn set_fork_commit(
        &self,
        _: ProjectId,
        id: WorkId,
        commit: &CommitHash,
        _: Timestamp,
    ) -> Result<(), CodedError> {
        let mut works = self
            .works
            .lock()
            .map_err(|_| CodedError::new(ErrorCode::WorkNotFound))?;
        if let Some(work) = works.iter_mut().find(|work| work.id == id) {
            work.fork_commit = Some(commit.clone());
        }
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

    fn work_scans(&self, _: ProjectId, _: WorkId) -> Result<Vec<ScanEntry>, CodedError> {
        Ok(self
            .states
            .lock()
            .map(|states| states.clone())
            .unwrap_or_default())
    }

    fn expire_work_states(&self, _: ProjectId, _: WorkId, _: u32) -> Result<u64, CodedError> {
        self.expired.fetch_add(1, Ordering::SeqCst);
        Ok(u64::MIN)
    }

    fn expire_ended_work_states(&self, _: ProjectId, _: Timestamp) -> Result<u64, CodedError> {
        Ok(u64::MIN)
    }
}
