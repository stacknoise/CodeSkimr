//! The command `projects.compact`: shrinks the database file of a project by writing it anew
//! without its free pages (ADR 0133).

use std::path::Path;
use std::sync::Arc;

use codeskimr_application::events::EventBus;
use codeskimr_application::ports::JobRegister;
use codeskimr_application::{
    access,
    error::CodedError,
    ports::{Compaction, ProjectCatalog, ScanLocks},
    registry::{Command, CommandDescriptor, CommandId, Request},
};
use codeskimr_codes::Coded;
use codeskimr_domain::{JobKind, Permission, ProjectId, ScanMode, ScanOrigin};
use serde::{Deserialize, Serialize};

use super::Context;
use super::consts::{COMPACT, COMPACT_DESCRIPTION, COMPACT_TITLE};
use crate::job_mirror::JobMirror;
use crate::running::RunningScans;

/// The input of `projects.compact`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompactInput {
    /// Id of the project.
    pub project: u64,
}

/// What `projects.compact` reports back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CompactOut {
    /// Id of the project.
    pub project: u64,
    /// Bytes of the file before (without its log).
    pub before_bytes: u64,
    /// Bytes of the file after (without its log).
    pub after_bytes: u64,
}

/// The free bytes of the disk that holds the file at `path`.
fn free_space(path: &Path) -> std::io::Result<u64> {
    let folder = path.parent().unwrap_or(path);
    fs4::available_space(folder)
}

/// Shrinks the file of a project, also what `codeskimr compact` runs.
///
/// # Errors
/// `PRJ-302` while a scan of the project runs (here or in another process, also by its file lock), `PRJ-201` for an
/// unknown project, `STO-502` if the disk has not the room (the file is
/// unchanged), `STO-302` if the file is in use, otherwise a coded failure of the `STO` group.
pub(crate) fn compact_answer(
    catalog: &dyn ProjectCatalog,
    (running, locks): (&RunningScans, &dyn ScanLocks),
    project: ProjectId,
) -> Result<CompactOut, CodedError> {
    // The work on the file is exclusive: no scan of the project, in this process or another one
    // (ADR 0120), starts or runs while the file is written anew. The file lock is the one of the
    // scans, so a scan of another program that holds it refuses the work with `PRJ-302` (#1610).
    let _exclusive = running.start(project)?;
    let _locked = locks.try_lock(project)?;
    let Compaction {
        before_bytes,
        after_bytes,
    } = catalog.compact(project, &free_space)?;
    Ok(CompactOut {
        project: project.get(),
        before_bytes,
        after_bytes,
    })
}

/// Shrinks the file of a project for `codeskimr compact` and writes the work into the job register
/// meanwhile, like a scan of the console (ADR 0120): a server or another console then refuses a
/// scan or a removal of the project with `PRJ-302` instead of failing later with `STO-302`.
///
/// # Errors
/// The same as [`compact_answer`].
pub(crate) fn compact_in_console<S: ProjectCatalog + JobRegister + 'static>(
    store: &Arc<S>,
    (running, locks): (&RunningScans, &dyn ScanLocks),
    project: ProjectId,
) -> Result<CompactOut, CodedError> {
    // The bus stays here until the work has ended: the thread that keeps the row alive stops
    // when it is gone.
    let events = EventBus::new();
    let register: Arc<dyn JobRegister> = store.clone();
    let mirror = JobMirror::begin_as(
        &register,
        &events,
        JobKind::Compact,
        (project, ScanOrigin::Terminal, ScanMode::Full),
        None,
    );
    let shrunk = compact_answer(store.as_ref(), (running, locks), project);
    if let Some(mirror) = mirror {
        mirror.end_work(shrunk.as_ref().map(|_| ()).map_err(CodedError::code));
    }
    shrunk
}

/// Shrinks the database file of a project.
pub struct ProjectsCompact {
    pub(super) catalog: Arc<dyn ProjectCatalog>,
    pub(super) locks: Arc<dyn ScanLocks>,
    pub(super) context: Arc<Context>,
}

impl Command for ProjectsCompact {
    type Input = CompactInput;
    type Output = CompactOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(COMPACT),
        title_key: COMPACT_TITLE,
        description_key: COMPACT_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::Manage,
    };

    /// # Errors
    /// `AUTH-401` without the right to manage, otherwise as [`compact_answer`].
    fn execute(&self, request: Request<'_, Self>) -> Result<CompactOut, CodedError> {
        access::require(request.principal, Permission::Manage)?;
        compact_answer(
            self.catalog.as_ref(),
            (&self.context.running, self.locks.as_ref()),
            ProjectId::new(request.input.project),
        )
    }
}
