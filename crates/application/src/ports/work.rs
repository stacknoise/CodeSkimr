//! Pieces of work that an agent does (ADR 0315; adapter: `codeskimr_storage`).

use codeskimr_domain::{
    CommitHash, ProjectId, SnapshotId, TaskSource, Timestamp, Work, WorkId, WorkKind, WorkName,
    WorkPhase, WorkTask,
};

use crate::cancel::CancelToken;
use crate::error::CodedError;
use crate::ports::ScanEntry;

/// What the store keeps of the works of a project and of their states.
pub trait WorkStore: Send + Sync {
    /// The work of this kind and name: the running one, else the newest one; a new one in the phase
    /// `Work` if the project has none yet.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, or a coded failure of the `STO` group.
    fn follow_work(
        &self,
        project: ProjectId,
        kind: WorkKind,
        name: &WorkName,
        now: Timestamp,
    ) -> Result<Work, CodedError>;

    /// The work of this kind and name for a branch that came back after its work ended: a new work
    /// in the phase `Work` if the newest work of that name ended as `Done`; otherwise the work
    /// that [`WorkStore::follow_work`] finds (a running one, or one that a person dropped, which
    /// stays dropped).
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, or a coded failure of the `STO` group.
    fn renew_work(
        &self,
        project: ProjectId,
        kind: WorkKind,
        name: &WorkName,
        now: Timestamp,
    ) -> Result<Work, CodedError>;

    /// Sets the tip a work ended on.
    ///
    /// # Errors
    /// `WRK-201` if the project has no work with this id, or `PRJ-201`.
    fn set_end_commit(
        &self,
        project: ProjectId,
        id: WorkId,
        commit: &CommitHash,
        now: Timestamp,
    ) -> Result<(), CodedError>;

    /// The works of a project, the newest change first.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, or a coded failure of the `STO` group.
    fn works(&self, project: ProjectId) -> Result<Vec<Work>, CodedError>;

    /// One work of a project.
    ///
    /// # Errors
    /// `WRK-201` if the project has no work with this id, or `PRJ-201`.
    fn work(&self, project: ProjectId, id: WorkId) -> Result<Work, CodedError>;

    /// Moves a work to another phase. A phase that ends the work sets its end time, a phase that
    /// does not clears it.
    ///
    /// # Errors
    /// `WRK-201` if the project has no work with this id, or `PRJ-201`.
    fn set_phase(
        &self,
        project: ProjectId,
        id: WorkId,
        phase: WorkPhase,
        now: Timestamp,
    ) -> Result<(), CodedError>;

    /// Sets the fork point of a work.
    ///
    /// # Errors
    /// `WRK-201` if the project has no work with this id, or `PRJ-201`.
    fn set_fork_commit(
        &self,
        project: ProjectId,
        id: WorkId,
        commit: &CommitHash,
        now: Timestamp,
    ) -> Result<(), CodedError>;

    /// Sets the task of a work, or takes it away with `None`.
    ///
    /// # Errors
    /// `WRK-201` if the project has no work with this id, or `PRJ-201`.
    fn set_task(
        &self,
        project: ProjectId,
        id: WorkId,
        task: Option<(&WorkTask, TaskSource)>,
        now: Timestamp,
    ) -> Result<(), CodedError>;

    /// Makes a snapshot that was just stored a state of a work: it becomes a base snapshot that
    /// carries the id of the work, so the history of the project does not see it.
    ///
    /// # Errors
    /// `WRK-201` if the project has no work with this id, `CMP-201` if the snapshot is not one of
    /// this project or already belongs to a work, or a coded failure of the `STO` group.
    fn mark_work_state(
        &self,
        project: ProjectId,
        snapshot: SnapshotId,
        work: WorkId,
    ) -> Result<(), CodedError>;

    /// The scans of the states of one work that are not hidden, newest first: its newest states
    /// and its fork state (the state of its fork commit). They are no part of the history of the
    /// project, so the comparison of a work reads them through this list.
    ///
    /// # Errors
    /// `WRK-201` if the project has no work with this id, or a coded failure of the `STO` group.
    fn work_scans(&self, project: ProjectId, work: WorkId) -> Result<Vec<ScanEntry>, CodedError>;

    /// Hides the states of one work beyond its newest `keep`. The sweep of the snapshots deletes
    /// them afterwards. Returns how many states were hidden.
    ///
    /// # Errors
    /// `WRK-201` if the project has no work with this id, or a coded failure of the `STO` group.
    fn expire_work_states(
        &self,
        project: ProjectId,
        work: WorkId,
        keep: u32,
    ) -> Result<u64, CodedError>;

    /// Hides the states of all works of the project that ended before `ended_before`. The sweep of
    /// the snapshots deletes them afterwards. Returns how many states were hidden.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn expire_ended_work_states(
        &self,
        project: ProjectId,
        ended_before: Timestamp,
    ) -> Result<u64, CodedError>;
}

/// What the timer of the work of agents and the commands tell each other (ADR 0315): they may run
/// in different processes, so the signals live in the catalog.
pub trait WorkSignals: Send + Sync {
    /// Asks the timer to poll the project again after a refused login stopped it.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn request_resume(&self, project: ProjectId) -> Result<(), CodedError>;

    /// Whether a resume was asked for; asking is forgotten by this call.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn take_resume(&self, project: ProjectId) -> Result<bool, CodedError>;

    /// Whether the project follows the branches of its remote (ADR 0316, `work.follow`); `false`
    /// if nothing was recorded.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn is_followed(&self, project: ProjectId) -> Result<bool, CodedError>;

    /// Switches the following of the branches of the project on or off.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn set_followed(&self, project: ProjectId, on: bool) -> Result<(), CodedError>;

    /// The commit of the state of a work that the person marked as seen last, `None` if they
    /// never did (ADR 0315, "since you looked").
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn seen_commit(
        &self,
        project: ProjectId,
        work: WorkId,
    ) -> Result<Option<CommitHash>, CodedError>;

    /// Records that the person has seen the state of `work` at `commit`.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn set_seen_commit(
        &self,
        project: ProjectId,
        work: WorkId,
        commit: &CommitHash,
    ) -> Result<(), CodedError>;

    /// Whether the fork point of `work` is only an approximation (ADR 0315): the shallow clone
    /// held no common commit with the project branch. `false` if nothing was recorded, and for a
    /// store that keeps no marks.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn fork_approximate(&self, _project: ProjectId, _work: WorkId) -> Result<bool, CodedError> {
        Ok(false)
    }

    /// Records whether the fork point of `work` is an approximation. A store that keeps no marks
    /// ignores it.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn set_fork_approximate(
        &self,
        _project: ProjectId,
        _work: WorkId,
        _approximate: bool,
    ) -> Result<(), CodedError> {
        Ok(())
    }

    /// Forgets the marks the person and the timer keep for `work`: the state it saw last and what
    /// stands out in it. The sweep of ended works calls it once the states of the work are gone.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn forget_marks(&self, project: ProjectId, work: WorkId) -> Result<(), CodedError>;

    /// Records whether the timer has stopped polling the project.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn set_stopped(&self, project: ProjectId, stopped: bool) -> Result<(), CodedError>;

    /// Whether the timer has stopped polling the project; `false` if nothing was recorded.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn is_stopped(&self, project: ProjectId) -> Result<bool, CodedError>;

    /// What stands out in the newest state of a work, counted by the timer when the state was
    /// scanned; `None` if nothing was counted yet.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn notable(&self, project: ProjectId, work: WorkId) -> Result<Option<WorkNotable>, CodedError>;

    /// Records what stands out in a state of `work`.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn set_notable(
        &self,
        project: ProjectId,
        work: WorkId,
        notable: &WorkNotable,
    ) -> Result<(), CodedError>;
}

/// What stands out in a state of a work (the column "Notable" of the list): counted when the state
/// was scanned, so the list only reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkNotable {
    /// The commit of the state it was counted for.
    pub commit: CommitHash,
    /// How many changed symbols need the most attention (level `high`).
    pub high: u32,
    /// How many changed symbols a new layer violation or cycle touches.
    pub layer_breaks: u32,
    /// How many items of the review of the work were checked and changed again since; 0 while there
    /// is no review. `high` counts only the symbols that are not checked and current.
    pub changed_again: u32,
}

/// Counts what stands out in the newest state of a work. It compares the state with the fork
/// state, so it costs about one comparison, and the timer calls it for one work at a time.
pub trait WorkNotables: Send + Sync {
    /// Counts and records it with [`WorkSignals::set_notable`]. Answers whether it compared: a work
    /// without a comparable state yet (no fork state, or the fork state is the newest) is left as
    /// it is and answers `false`. A cancelled call compares nothing.
    ///
    /// # Errors
    /// The failure of the comparison or of the store.
    fn refresh(
        &self,
        project: ProjectId,
        work: WorkId,
        cancel: &CancelToken,
    ) -> Result<bool, CodedError>;
}
