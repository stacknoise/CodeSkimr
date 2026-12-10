//! Who may run indexers for level 2, and when (ADR 0033, decisions 9 and 10).
//!
//! An indexer runs the build tools of the project, which means project code. So it runs only if
//! the local owner switched level 2 on in the **user configuration** (`[level2] enabled`, the
//! master switch, ADR 0076) and confirmed it once for the project. The `level2` table of the
//! project's `.codeskimr.toml` never counts (see `config`). Confirming and starting need their
//! own permissions; MCP, REST tokens, watch mode and CI have no way to confirm, and a missing
//! confirmation stops them like everybody else.

mod coverage;
mod disguise;
mod pass;
mod pause;
mod renumber;
mod report;
mod tally;
mod window;

use std::path::Path;
use std::sync::Arc;

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{FolderPath, Permission, Principal, Project, ProjectId, ProjectSource};

use crate::config::Level2;
use crate::error::CodedError;
use crate::ports::EngineKind;
pub use crate::ports::{
    ConsentGrant, ConsentRecord, ConsentStore, ContainerChoice, ContainerGrant, RunPermit,
};
pub use coverage::{StoredCoverage, require_language};
pub use disguise::{hides_text, is_disguised};
pub use pass::{Level2Pass, LimitSource};
pub use renumber::renumbered;
pub use report::{LanguageReport, Level2Outcome, Level2Result, Skipped};
pub use window::{
    ConfirmationDesk, DeskParts, EngineName, Launch, Opened, State, Status, open_confirmation,
    status,
};

/// Enables level 2 for `project` and records the confirmation. The caller (an interactive screen
/// or command of the local owner) must have asked the user; nothing else calls this.
///
/// # Errors
/// `SEC-403` if the principal lacks [`Permission::ConfirmIndexer`], otherwise the failure of the
/// store.
pub fn confirm(
    principal: &Principal,
    store: &dyn ConsentStore,
    project: ProjectId,
) -> Result<(), CodedError> {
    require(*principal, Permission::ConfirmIndexer)?;
    store_record(store, project, true)
}

/// Withdraws enabling and confirmation of `project`. Taking a right back needs only
/// [`Permission::RevokeIndexer`], which the REST clients hold (ADR 0071, decision 4); the owner's
/// [`Permission::ConfirmIndexer`] works as well.
///
/// # Errors
/// `SEC-403` if the principal holds neither [`Permission::RevokeIndexer`] nor
/// [`Permission::ConfirmIndexer`], otherwise the failure of the store.
pub fn revoke(
    principal: &Principal,
    store: &dyn ConsentStore,
    project: ProjectId,
) -> Result<(), CodedError> {
    if !principal.holds(Permission::RevokeIndexer) {
        require(*principal, Permission::ConfirmIndexer)?;
    }
    store_record(store, project, false)?;
    drop_root_release(store, project)
}

/// Taking the consent back also takes back the release of a root daemon; the engine choice stays.
fn drop_root_release(store: &dyn ConsentStore, project: ProjectId) -> Result<(), CodedError> {
    let choice = store.container_choice(project)?;
    if choice.root_release {
        write_choice(
            store,
            project,
            ContainerChoice {
                root_release: false,
                ..choice
            },
        )
    } else {
        Ok(())
    }
}

/// The one place that makes a [`ContainerGrant`]; the callers have checked the right.
fn write_choice(
    store: &dyn ConsentStore,
    project: ProjectId,
    choice: ContainerChoice,
) -> Result<(), CodedError> {
    store.store_container(&ContainerGrant::new(project, choice))
}

/// Chooses the engine that runs the container of `project` (ADR 0138, point 2). A release of the
/// root daemon is kept only if the engine stays the same.
///
/// # Errors
/// `SEC-403` if the principal lacks [`Permission::ConfirmIndexer`], otherwise the failure of the
/// store.
pub fn choose_container(
    principal: &Principal,
    store: &dyn ConsentStore,
    project: ProjectId,
    engine: EngineKind,
) -> Result<(), CodedError> {
    require(*principal, Permission::ConfirmIndexer)?;
    let before = store.container_choice(project)?;
    let root_release = before.root_release && before.engine == Some(engine);
    write_choice(
        store,
        project,
        ContainerChoice {
            engine: Some(engine),
            root_release,
        },
    )
}

/// Releases a daemon that runs as root for the engine chosen for `project` (ADR 0138, point 4).
/// The caller (the interactive command of the owner) has asked the owner to type the project name.
///
/// # Errors
/// `SEC-403` if the principal lacks [`Permission::ConfirmIndexer`]; `SEC-301` if no engine was
/// chosen for the project, otherwise the failure of the store.
pub fn release_root_daemon(
    principal: &Principal,
    store: &dyn ConsentStore,
    project: ProjectId,
) -> Result<(), CodedError> {
    require(*principal, Permission::ConfirmIndexer)?;
    let before = store.container_choice(project)?;
    if before.engine.is_none() {
        return Err(CodedError::new(ErrorCode::IndexerNotConfirmed));
    }
    write_choice(
        store,
        project,
        ContainerChoice {
            root_release: true,
            ..before
        },
    )
}

/// Takes back the release of the root daemon, or with `forget_engine` the whole choice. Taking a
/// right back needs only [`Permission::RevokeIndexer`] or [`Permission::ConfirmIndexer`].
///
/// # Errors
/// `SEC-403` without either right, otherwise the failure of the store.
pub fn clear_container(
    principal: &Principal,
    store: &dyn ConsentStore,
    project: ProjectId,
    forget_engine: bool,
) -> Result<(), CodedError> {
    if !principal.holds(Permission::RevokeIndexer) {
        require(*principal, Permission::ConfirmIndexer)?;
    }
    let before = store.container_choice(project)?;
    let after = if forget_engine {
        ContainerChoice::default()
    } else {
        ContainerChoice {
            root_release: false,
            ..before
        }
    };
    write_choice(store, project, after)
}

/// The one place that makes a [`ConsentGrant`]; the callers have checked the right.
fn store_record(
    store: &dyn ConsentStore,
    project: ProjectId,
    allowed: bool,
) -> Result<(), CodedError> {
    let record = ConsentRecord {
        enabled: allowed,
        confirmed: allowed,
    };
    store.store_consent(&ConsentGrant::new(project, record))
}

/// The folder an indexer may run in: for a project that was registered from a folder, the folder
/// of the project record; for a Git source, the clone folder the source adapter returned. Nothing
/// else is accepted, so a caller cannot point an indexer at another place.
fn run_folder<'a>(project: &'a Project, clone: &'a FolderPath) -> &'a Path {
    match &project.source {
        ProjectSource::Folder(folder) => Path::new(folder.as_str()),
        ProjectSource::Git { .. } => Path::new(clone.as_str()),
    }
}

/// Lets a run of indexers for `project` pass and returns the proof the runner needs: the principal
/// may start them, `[level2] enabled` is set in the user configuration (the master switch, ADR
/// 0076), and the project record holds a confirmation for the source the project has now. The
/// indexer runs in the folder of the project record (a folder source) or in `clone`, the folder
/// the source adapter made of a Git source.
///
/// `settings` must come from a configuration whose project layer was resolved by
/// `Config::resolve`, which drops the `level2` table of the project file.
///
/// # Errors
/// `SEC-403` if the principal lacks [`Permission::RunIndexer`], `SEC-301` if level 2 is not
/// enabled or not confirmed, otherwise the failure of the store.
pub fn authorize_run(
    principal: &Principal,
    settings: &Level2,
    store: &Arc<dyn ConsentStore>,
    project: &Project,
    clone: &FolderPath,
) -> Result<RunPermit, CodedError> {
    require(*principal, Permission::RunIndexer)?;
    let permit = RunPermit::new(
        Arc::clone(store),
        project.id,
        run_folder(project, clone).to_path_buf(),
        settings.enabled,
    );
    permit.recheck()?;
    Ok(permit)
}

/// A restricted principal gets `SEC-403`, which says what was refused (unlike `AUTH-401`).
fn require(principal: Principal, permission: Permission) -> Result<(), CodedError> {
    if principal.holds(permission) {
        Ok(())
    } else {
        Err(CodedError::new(ErrorCode::IndexerNotPermitted))
    }
}
