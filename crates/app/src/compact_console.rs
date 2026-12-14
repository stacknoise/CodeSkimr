//! `codeskimr compact`: shrinks the file of a project from the console and writes the work into the
//! job register meanwhile (ADR 0120, ADR 0133).

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::events::EventBus;
use codeskimr_application::ports::{JobRegister, ProjectCatalog, ScanLocks};
use codeskimr_codes::Coded;
use codeskimr_domain::{JobKind, ProjectId, ScanMode, ScanOrigin};

use crate::job_mirror::JobMirror;
use crate::running::RunningScans;
use crate::ui_commands::{CompactOut, compact_answer};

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
