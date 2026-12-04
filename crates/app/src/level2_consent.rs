//! `codeskimr level2 confirm|revoke`: the one place that allows or forbids level 2 for a project
//! (ADR 0033, decision 10). It is a local, interactive command of the owner of this computer: the
//! caller supplies the question, and nothing else (MCP, REST, flags, watch mode, CI) reaches
//! `level2::confirm`. A test (`tests/consent_origin.rs`) keeps it that way.
//!
//! The user confirms by typing the name of the project, after seeing which project, where and at
//! which branch that is. The project is read again after the answer, and nothing is stored if it
//! no longer is what was shown.

use codeskimr_application::error::CodedError;
use codeskimr_application::level2::{self, ConsentStore, StoredCoverage};
use codeskimr_application::ports::{EngineKind, ProjectRepository};
use codeskimr_cli::{ContainerEngineArg, GlobalOptions, Level2Action};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Principal, Project, ProjectId};

use crate::consts::{ENGINE_NAME_DOCKER, ENGINE_NAME_PODMAN};
use crate::locations::Locations;
use crate::wiring::open_store;
use crate::{config_files, export, principal};

/// What the command did; the text is the name of the project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Done {
    /// Level 2 is allowed now.
    Confirmed(String),
    /// The user did not confirm; nothing changed.
    Declined(String),
    /// Level 2 is forbidden again.
    Revoked(String),
    /// The container engine of the project is chosen (`Some`) or forgotten (`None`).
    Container(String, Option<EngineKind>),
    /// A root daemon is released for the containers of the project.
    RootReleased(String),
    /// The user did not release a root daemon; nothing changed.
    RootDeclined(String),
    /// The release of a root daemon is taken back.
    RootWithdrawn(String),
}

/// What the user is asked to confirm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    /// Level 2 for the project (ADR 0033).
    Level2,
    /// A daemon that runs as root for its containers (ADR 0138, point 4).
    RootDaemon,
}

/// The project the user is asked about, as the project record says it: the name they have to type
/// and where the code comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// Name of the project; the user types it to confirm.
    pub name: String,
    /// The folder, or the Git address.
    pub place: String,
    /// The Git branch; `None` for a folder.
    pub branch: Option<String>,
    /// What the user confirms by typing the name.
    pub purpose: Purpose,
}

impl Target {
    fn of(project: &Project, purpose: Purpose) -> Self {
        let (place, branch) = project.source.place_and_branch();
        Self {
            name: project.name.to_string(),
            place,
            branch,
            purpose,
        }
    }
}

/// Runs `action`. `ask` shows the warning and the [`Target`] and returns what the user typed, or
/// fails if there is nobody to ask. It is called only for `Confirm`, after the project is found.
/// The user confirms only by typing the name of the project.
///
/// # Errors
/// `PRJ-201` if the project is not registered. `PRJ-504` if none of its languages has a level 2
/// (nobody is asked then). `SEC-403` if `ask` finds no interactive terminal,
/// if the name, location or branch holds control or direction characters (nobody is asked then),
/// or if the project changed while the user was asked. Otherwise any coded failure of the
/// configuration or the storage.
pub fn run(
    action: &Level2Action,
    global: &GlobalOptions,
    locations: &Locations,
    ask: &dyn Fn(&Target) -> Result<String, CodedError>,
) -> Result<Done, CodedError> {
    let config = config_files::load(locations, global, None)?;
    let store = open_store(locations, &config)?;
    let owner = principal::resolve();
    match action {
        Level2Action::Confirm { project, .. } => confirm(&store, owner, project, ask),
        Level2Action::Revoke { project } => revoke(&store, owner, project),
        Level2Action::Container { project, engine } => container(&store, owner, project, *engine),
        Level2Action::ContainerRoot { project, withdraw } => {
            root(&store, owner, (project, *withdraw), ask)
        }
    }
}

/// The name of an engine in the lines the command prints.
pub fn engine_name(engine: EngineKind) -> &'static str {
    match engine {
        EngineKind::Docker => ENGINE_NAME_DOCKER,
        EngineKind::Podman => ENGINE_NAME_PODMAN,
    }
}

type Store = std::sync::Arc<codeskimr_storage::SqliteStore>;
type Ask<'a> = &'a dyn Fn(&Target) -> Result<String, CodedError>;

/// The project, shown to the user, and its name once the user typed it. `None` if the user typed
/// something else. The project is read again after the answer and must be what was shown.
fn asked(
    store: &Store,
    id: ProjectId,
    purpose: Purpose,
    ask: Ask<'_>,
) -> Result<Result<String, String>, CodedError> {
    let shown = store.project(id)?;
    let target = Target::of(&shown, purpose);
    if level2::is_disguised(&shown) {
        return Err(CodedError::new(ErrorCode::IndexerNotPermitted));
    }
    if ask(&target)?.trim() != target.name {
        return Ok(Err(target.name));
    }
    let now = store.project(id)?;
    if now.name != shown.name || now.source != shown.source {
        return Err(CodedError::new(ErrorCode::IndexerNotPermitted));
    }
    Ok(Ok(target.name))
}

fn confirm(
    store: &Store,
    owner: Principal,
    project: &str,
    ask: Ask<'_>,
) -> Result<Done, CodedError> {
    let id = ProjectId::new(export::resolve(project, store)?);
    if level2::is_disguised(&store.project(id)?) {
        return Err(CodedError::new(ErrorCode::IndexerNotPermitted));
    }
    level2::require_language(&StoredCoverage::new(store.clone(), store.clone()), id)?;
    match asked(store, id, Purpose::Level2, ask)? {
        Ok(name) => {
            level2::confirm(&owner, store.as_ref(), id)?;
            Ok(Done::Confirmed(name))
        }
        Err(name) => Ok(Done::Declined(name)),
    }
}

/// The name the command prints for a project: its own name, or the id if the name is disguised
/// (control or direction characters), because such a name is never printed.
fn printable_name(project: &Project, id: ProjectId) -> String {
    if level2::is_disguised(project) {
        id.get().to_string()
    } else {
        project.name.to_string()
    }
}

fn revoke(store: &Store, owner: Principal, project: &str) -> Result<Done, CodedError> {
    let id = ProjectId::new(export::resolve(project, store)?);
    let project = store.project(id)?;
    // Forbidding must always work, also for a disguised name.
    level2::revoke(&owner, store.as_ref(), id)?;
    Ok(Done::Revoked(printable_name(&project, id)))
}

/// Chooses or forgets the engine. Choosing needs no typed name: the engine alone allows nothing,
/// a daemon that runs as root needs the release of [`root`].
fn container(
    store: &Store,
    owner: Principal,
    project: &str,
    engine: Option<ContainerEngineArg>,
) -> Result<Done, CodedError> {
    let id = ProjectId::new(export::resolve(project, store)?);
    let name = printable_name(&store.project(id)?, id);
    let kind = engine.map(|engine| match engine {
        ContainerEngineArg::Docker => EngineKind::Docker,
        ContainerEngineArg::Podman => EngineKind::Podman,
    });
    match kind {
        Some(kind) => level2::choose_container(&owner, store.as_ref(), id, kind)?,
        None => level2::clear_container(&owner, store.as_ref(), id, true)?,
    }
    Ok(Done::Container(name, kind))
}

/// Releases a root daemon after the user typed the name of the project, or takes the release back.
fn root(
    store: &Store,
    owner: Principal,
    (project, withdraw): (&str, bool),
    ask: Ask<'_>,
) -> Result<Done, CodedError> {
    let id = ProjectId::new(export::resolve(project, store)?);
    if withdraw {
        let name = printable_name(&store.project(id)?, id);
        level2::clear_container(&owner, store.as_ref(), id, false)?;
        return Ok(Done::RootWithdrawn(name));
    }
    // Without an engine there is nothing to release: say so before the warning is shown.
    if store.container_choice(id)?.engine.is_none() {
        return Err(CodedError::new(ErrorCode::IndexerNotConfirmed));
    }
    match asked(store, id, Purpose::RootDaemon, ask)? {
        Ok(name) => {
            level2::release_root_daemon(&owner, store.as_ref(), id)?;
            Ok(Done::RootReleased(name))
        }
        Err(name) => Ok(Done::RootDeclined(name)),
    }
}
