//! The commands of the area "Work in progress" (ADR 0315): listing the works of a project and
//! resuming the asking after a refused login. The timer that asks the remote runs apart from the
//! commands (maybe in another process), so `work.resume` only leaves a signal in the catalog.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{WorkSignals, WorkStore};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_domain::{Permission, ProjectId, Timestamp, Work};
use serde::{Deserialize, Serialize};

use crate::consts::{
    WORK_LIST, WORK_LIST_DESCRIPTION, WORK_LIST_TITLE, WORK_RESUME, WORK_RESUME_DESCRIPTION,
    WORK_RESUME_TITLE,
};

/// The ports and the setting of the commands of the area.
pub struct WorkPorts {
    /// The works of the projects.
    pub store: Arc<dyn WorkStore>,
    /// The signals to the timer.
    pub signals: Arc<dyn WorkSignals>,
    /// Whether the area is switched on (`work.enabled`); it takes a restart to change.
    pub enabled: bool,
}

/// The input of the commands: the project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkInput {
    /// Id of the project.
    pub project: u64,
}

/// One work of the list. The task text of a work is untrusted and not part of the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WorkRow {
    /// Id of the work.
    pub id: u64,
    /// `branch` or `folder`.
    pub kind: String,
    /// The branch name or the folder path.
    pub name: String,
    /// `plan`, `work`, `review`, `done` or `dropped`.
    pub phase: String,
    /// When it was first seen, in seconds since the Unix epoch.
    pub created: i64,
    /// When it changed last, in seconds since the Unix epoch.
    pub updated: i64,
    /// When it ended, if it did.
    pub ended: Option<i64>,
}

/// The works of a project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WorkListAnswer {
    /// Whether the area is on; if not, nothing is asked and the list stays as it was.
    pub enabled: bool,
    /// Whether asking was paused after a refused login; `work.resume` takes it up again. Always
    /// false while the area is off.
    pub stopped: bool,
    /// The works, the newest change first.
    pub works: Vec<WorkRow>,
}

/// What `work.resume` did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct WorkResumed {
    /// Whether the asking was paused, so that the timer will take it up again.
    pub requested: bool,
}

fn row_of(work: &Work) -> WorkRow {
    let seconds = |time: Timestamp| time.0;
    WorkRow {
        id: work.id.get(),
        kind: work.kind.label().to_owned(),
        name: work.name.as_str().to_owned(),
        phase: work.phase.label().to_owned(),
        created: seconds(work.created),
        updated: seconds(work.updated),
        ended: work.ended.map(seconds),
    }
}

/// Lists the works of a project.
pub struct WorkList {
    /// The ports of the command.
    pub ports: Arc<WorkPorts>,
}

impl Command for WorkList {
    type Input = WorkInput;
    type Output = WorkListAnswer;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(WORK_LIST),
        title_key: WORK_LIST_TITLE,
        description_key: WORK_LIST_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project.
    fn execute(&self, request: Request<'_, Self>) -> Result<WorkListAnswer, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let project = ProjectId::new(request.input.project);
        let works = self.ports.store.works(project)?;
        Ok(WorkListAnswer {
            enabled: self.ports.enabled,
            stopped: self.ports.enabled && self.ports.signals.is_stopped(project)?,
            works: works.iter().map(row_of).collect(),
        })
    }
}

/// Resumes asking for the works of a project after a refused login.
pub struct WorkResume {
    /// The ports of the command.
    pub ports: Arc<WorkPorts>,
}

impl Command for WorkResume {
    type Input = WorkInput;
    type Output = WorkResumed;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(WORK_RESUME),
        title_key: WORK_RESUME_TITLE,
        description_key: WORK_RESUME_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::Scan,
    };

    /// # Errors
    /// `AUTH-401` without the right to scan, `PRJ-201` for an unknown project.
    fn execute(&self, request: Request<'_, Self>) -> Result<WorkResumed, CodedError> {
        access::require(request.principal, Permission::Scan)?;
        let project = ProjectId::new(request.input.project);
        // An unknown project is refused here, before anything is written for it.
        self.ports.store.works(project)?;
        // With the area off there is no timer that could take the request up.
        let requested = self.ports.enabled && self.ports.signals.is_stopped(project)?;
        if requested {
            self.ports.signals.request_resume(project)?;
        }
        Ok(WorkResumed { requested })
    }
}

/// Registers one command; a refusal of the registry is a wiring bug.
fn add<C>(
    registry: &mut codeskimr_application::registry::Registry,
    command: C,
) -> Result<(), CodedError>
where
    C: Command,
    C::Input: serde::de::DeserializeOwned,
{
    registry.register(command).map_err(CodedError::caused_by)
}

/// Registers the commands of the area.
///
/// # Errors
/// A coded error if the registry refuses a command.
pub fn register_work(
    registry: &mut codeskimr_application::registry::Registry,
    ports: &Arc<WorkPorts>,
) -> Result<(), CodedError> {
    let ports = || Arc::clone(ports);
    add(registry, WorkList { ports: ports() })?;
    add(registry, WorkResume { ports: ports() })
}
