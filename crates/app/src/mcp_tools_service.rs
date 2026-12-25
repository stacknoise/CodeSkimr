//! The commands of the switches of the MCP tools (ADR 0295) over the catalog, which keeps the
//! switches of the app and of the projects. The table of the tools and their groups is the one the
//! MCP server uses.

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::registry::Registry;
use codeskimr_mcp::GROUPED_TOOLS;
use codeskimr_screens::mcp_tools::{McpToolPorts, McpToolsAppGet, McpToolsAppSet};
use codeskimr_server::CommandApi;
use codeskimr_storage::SqliteStore;

/// Registers the commands over the catalog.
///
/// # Errors
///
/// A coded error if the registry refuses a command (one registered twice).
pub fn register(registry: &mut Registry, store: &Arc<SqliteStore>) -> Result<(), CodedError> {
    let ports = McpToolPorts {
        settings: store.clone(),
        tools: GROUPED_TOOLS,
    };
    codeskimr_screens::register_mcp_tools(registry, ports)
}

/// Offers the two commands to the user interface.
///
/// # Errors
///
/// A coded error if the API refuses a command.
pub fn expose(api: &mut CommandApi) -> Result<(), CodedError> {
    api.expose::<McpToolsAppGet>()?;
    api.expose::<McpToolsAppSet>()?;
    Ok(())
}
