//! The commands of the explanations that agents write (ADR 0292) over the catalog, which knows the
//! projects, keeps the setting and reaches the file of each project for the texts.

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::registry::Registry;
use codeskimr_screens::explain_agents::ExplainAgentPorts;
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
