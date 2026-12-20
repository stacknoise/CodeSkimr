//! The wiring of the editor keys (ADR 0261): the three commands of the settings, the four read
//! commands of the editor and the desk of the pairing, which the route of the server shares. The commands themselves live in
//! `codeskimr_screens::editors`; this file only builds their ports.

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::registry::Registry;
use codeskimr_screens::editors::{EditorPorts, EditorsList, EditorsPairingStart, EditorsRevoke};
use codeskimr_screens::register_editors as register_editor_commands;
use codeskimr_server::{CommandApi, PairingDesk};
use codeskimr_storage::SqliteStore;

use crate::clock::SystemClock;
use crate::editor_checks::{expose_editor_queries, register_editor_queries_over};
use crate::locations::Locations;
use codeskimr_application::config::Config;
use codeskimr_cli::GlobalOptions;

/// Registers the three commands of the editor keys and gives back the desk of the pairing, which
/// the route of the server uses too. None of them is an MCP tool.
pub(crate) fn register_editors(
    registry: &mut Registry,
    catalog: &Arc<SqliteStore>,
    around: (&Config, &GlobalOptions, &Locations),
) -> Result<Arc<PairingDesk>, CodedError> {
    register_editor_queries_over(registry, catalog, around)?;
    let clock = Arc::new(SystemClock);
    let desk = Arc::new(PairingDesk::new(catalog.clone(), clock.clone()));
    let ports = EditorPorts {
        store: catalog.clone(),
        clock,
        desk: desk.clone(),
    };
    register_editor_commands(registry, ports)?;
    Ok(desk)
}

/// Offers the three commands of the editor keys in the API.
pub(crate) fn expose_editors(api: &mut CommandApi) -> Result<(), CodedError> {
    api.expose::<EditorsPairingStart>()?;
    api.expose::<EditorsList>()?;
    api.expose::<EditorsRevoke>()?;
    expose_editor_queries(api)
}
