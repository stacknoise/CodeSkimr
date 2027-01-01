//! The commands `work.seen` and `work.since` (ADR 0315, "since you looked"): the person marks the
//! newest state of a work as seen, and later asks what changed after that state. The mark is a
//! commit hash in the catalog; it never reaches the repository.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::compare::ComparisonAnswer;
use codeskimr_application::error::CodedError;
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{Permission, ProjectId, WorkId};
use serde::{Deserialize, Serialize};

use crate::consts::{
    SINCE_CHANGES, SINCE_GONE, SINCE_NOT_MARKED, SINCE_NOTHING_NEW, WORK_SEEN,
    WORK_SEEN_DESCRIPTION, WORK_SEEN_TITLE, WORK_SINCE, WORK_SINCE_DESCRIPTION, WORK_SINCE_TITLE,
};
use crate::descriptor::diff_descriptor;
use crate::work_changes::{WorkChangesPorts, compare_from, newest_commit, shown_state};

/// The input of both commands: the project and the work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkSinceInput {
    /// Id of the project.
    pub project: u64,
    /// Id of the work.
    pub work: u64,
}

impl WorkSinceInput {
    /// The project and the work as ids.
    fn ids(self) -> (ProjectId, WorkId) {
        (ProjectId::new(self.project), WorkId::new(self.work))
    }
}

/// The input of `work.seen`: the work and, if the page knows it, the commit of the state it shows.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkSeenInput {
    /// Id of the project.
    pub project: u64,
    /// Id of the work.
    pub work: u64,
    /// The commit of the state the page showed; without it the newest state is marked. A commit
    /// that is no state of the work (or its fork state) marks nothing.
    #[serde(default)]
    pub shown: Option<String>,
}

/// The answer of `work.seen`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct WorkSeen {
    /// Whether the newest state was marked; `false` while the work has no state yet.
    pub marked: bool,
}

/// Marks a state of a work as seen: the one the page showed, else the newest.
pub struct WorkMarkSeen {
    /// The ports of the command.
    pub ports: Arc<WorkChangesPorts>,
}

impl Command for WorkMarkSeen {
    type Input = WorkSeenInput;
    type Output = WorkSeen;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(WORK_SEEN),
        title_key: WORK_SEEN_TITLE,
        description_key: WORK_SEEN_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::Scan,
    };

    /// # Errors
    /// `AUTH-401` without the right to scan, `PRJ-201` for an unknown project, `WRK-201` if the
    /// project has no such work.
    fn execute(&self, request: Request<'_, Self>) -> Result<WorkSeen, CodedError> {
        access::require(request.principal, Permission::Scan)?;
        let (project, id) = (
            ProjectId::new(request.input.project),
            WorkId::new(request.input.work),
        );
        let work = self.ports.store.work(project, id)?;
        let scans = self.ports.store.work_scans(project, id)?;
        let fork = work.fork_commit.as_ref();
        let chosen = match request.input.shown.as_deref() {
            Some(shown) => shown_state(&scans, fork, shown),
            None => newest_commit(&scans, fork),
        };
        let Some(commit) = chosen else {
            return Ok(WorkSeen { marked: false });
        };
        self.ports.signals.set_seen_commit(project, id, &commit)?;
        Ok(WorkSeen { marked: true })
    }
}

/// The answer of `work.since`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WorkSinceOut {
    /// `not_marked` (the person never marked a state), `nothing_new` (no state after the marked
    /// one), `gone` (the marked state was removed by the retention) or `changes`.
    pub status: &'static str,
    /// What changed after the marked state; only with the status `changes`.
    pub comparison: Option<ComparisonAnswer>,
}

/// Compares the state the person marked as seen with the newest state of the work.
pub struct WorkSince {
    /// The ports of the command.
    pub ports: Arc<WorkChangesPorts>,
}

fn without(status: &'static str) -> WorkSinceOut {
    WorkSinceOut {
        status,
        comparison: None,
    }
}

impl Command for WorkSince {
    type Input = WorkSinceInput;
    type Output = WorkSinceOut;

    const DESCRIPTOR: CommandDescriptor =
        diff_descriptor(WORK_SINCE, WORK_SINCE_TITLE, WORK_SINCE_DESCRIPTION);

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project, `WRK-201` if the
    /// project has no such work, otherwise the errors of the comparison.
    fn execute(&self, request: Request<'_, Self>) -> Result<WorkSinceOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let (project, id) = request.input.ids();
        let work = self.ports.store.work(project, id)?;
        let Some(seen) = self.ports.signals.seen_commit(project, id)? else {
            return Ok(without(SINCE_NOT_MARKED));
        };
        let fork = work.fork_commit.as_ref();
        let scans = self.ports.store.work_scans(project, id)?;
        match newest_commit(&scans, fork) {
            None => return Ok(without(SINCE_NOTHING_NEW)),
            Some(newest) if newest == seen => return Ok(without(SINCE_NOTHING_NEW)),
            Some(_) => {}
        }
        match compare_from(&self.ports, (project, id), (Some(&seen), fork)) {
            Ok(answer) => Ok(WorkSinceOut {
                status: SINCE_CHANGES,
                comparison: Some(answer),
            }),
            Err(error) if error.code() == ErrorCode::SnapshotNotFound => Ok(without(SINCE_GONE)),
            Err(error) => Err(error),
        }
    }
}
