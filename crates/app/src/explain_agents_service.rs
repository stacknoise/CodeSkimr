//! The commands of the explanations that agents write (ADR 0292) over the catalog, which knows the
//! projects, keeps the setting and reaches the file of each project for the texts.

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::registry::Registry;
use codeskimr_screens::explain_agents::{
    ExplainAgentDelete, ExplainAgentGet, ExplainAgentPorts, ExplainAgentSettingsGet,
    ExplainAgentSettingsSet,
};
use codeskimr_server::CommandApi;
use codeskimr_storage::SqliteStore;

/// Registers the four commands over the catalog.
///
/// # Errors
///
/// A coded error if the registry refuses a command (one registered twice).
pub fn register(registry: &mut Registry, store: &Arc<SqliteStore>) -> Result<(), CodedError> {
    let ports = ExplainAgentPorts {
        settings: store.clone(),
        store: store.clone(),
        projects: store.clone(),
        index: store.clone(),
    };
    codeskimr_screens::register_explain_agents(registry, ports)
}

/// Offers the four commands to the user interface.
///
/// # Errors
///
/// A coded error if the API refuses a command.
pub fn expose(api: &mut CommandApi) -> Result<(), CodedError> {
    api.expose::<ExplainAgentSettingsGet>()?;
    api.expose::<ExplainAgentSettingsSet>()?;
    api.expose::<ExplainAgentGet>()?;
    api.expose::<ExplainAgentDelete>()?;
    Ok(())
}
