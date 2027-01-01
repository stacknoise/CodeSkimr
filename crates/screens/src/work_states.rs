//! The command `work.states` (ADR 0315): the states of a work that were scanned, newest first, for
//! the tab "History" of the page of a work. It reads the list that `work.changes` compares from
//! and sends no text of the work, only commits, times and counts.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{ScanEntry, WorkStore};
use codeskimr_application::registry::{Command, CommandDescriptor, Request};
use codeskimr_domain::{CommitHash, Permission, ProjectId, WorkId};
use serde::{Deserialize, Serialize};

use crate::consts::{WORK_STATES, WORK_STATES_DESCRIPTION, WORK_STATES_TITLE};
use crate::descriptor::diff_descriptor;

/// The input of `work.states`: the project and the work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkStatesInput {
    /// Id of the project.
    pub project: u64,
    /// Id of the work.
    pub work: u64,
}

/// One scanned state of a work.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StateRow {
    /// Id of the snapshot of the state.
    pub snapshot: u64,
    /// The commit of the state, if it has one.
    pub commit: Option<String>,
    /// When the state was scanned, in seconds since the Unix epoch.
    pub scanned: i64,
    /// The state is the fork point of the work, not a state the work reached.
    pub fork: bool,
    /// Number of files of the state.
    pub files: u32,
    /// Number of symbols of the state.
    pub symbols: u32,
}

/// The answer of `work.states`: the states, the newest first and the fork state last.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WorkStatesAnswer {
    /// The scanned states.
    pub states: Vec<StateRow>,
}

/// The command `work.states`.
pub struct WorkStates {
    /// The works of the projects and the scans of their states.
    pub store: Arc<dyn WorkStore>,
}

impl Command for WorkStates {
    type Input = WorkStatesInput;
    type Output = WorkStatesAnswer;

    const DESCRIPTOR: CommandDescriptor =
        diff_descriptor(WORK_STATES, WORK_STATES_TITLE, WORK_STATES_DESCRIPTION);

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project, `WRK-201` if the
    /// project has no such work.
    fn execute(&self, request: Request<'_, Self>) -> Result<WorkStatesAnswer, CodedError> {
        access::require(request.principal, Permission::Read)?;
        states_of(
            self.store.as_ref(),
            ProjectId::new(request.input.project),
            WorkId::new(request.input.work),
        )
    }
}

/// The states of a work: the newest first, the fork state after the others whatever the time it
/// was scanned, as `work.changes` orders them.
///
/// # Errors
/// `WRK-201` if the project has no such work.
pub fn states_of(
    store: &dyn WorkStore,
    project: ProjectId,
    id: WorkId,
) -> Result<WorkStatesAnswer, CodedError> {
    let work = store.work(project, id)?;
    let fork = work.fork_commit.as_ref();
    let is_fork = |entry: &ScanEntry| fork.is_some() && entry.commit.as_ref() == fork;
    let (forks, others): (Vec<ScanEntry>, Vec<ScanEntry>) = store
        .work_scans(project, id)?
        .into_iter()
        .partition(is_fork);
    Ok(WorkStatesAnswer {
        states: others
            .iter()
            .map(|entry| row_of(entry, false))
            .chain(forks.iter().map(|entry| row_of(entry, true)))
            .collect(),
    })
}

fn row_of(entry: &ScanEntry, fork: bool) -> StateRow {
    StateRow {
        snapshot: entry.snapshot.get(),
        commit: entry.commit.as_ref().map(CommitHash::to_string),
        scanned: entry.created.0,
        fork,
        files: entry.files,
        symbols: entry.symbols,
    }
}
