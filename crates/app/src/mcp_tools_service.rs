//! The commands of the switches of the MCP tools (ADR 0295) over the catalog, which keeps the
//! switches of the app and of the projects. The table of the tools and their groups is the one the
//! MCP server uses.

use std::sync::Arc;

use codeskimr_application::architecture_edit::ArchitectureEdits;
use codeskimr_application::error::CodedError;
use codeskimr_application::instructions::InstructionService;
use codeskimr_application::ports::OlderToolSwitches;
use codeskimr_application::registry::Registry;
use codeskimr_domain::ProjectId;
use codeskimr_mcp::{GROUPED_TOOLS, older_switch_states, tool_sizes_standard};
use codeskimr_screens::mcp_tools::{McpToolPorts, McpToolsAppGet, McpToolsAppSet};
use codeskimr_screens::mcp_tools_project::{
    McpToolsProjectGet, McpToolsProjectReset, McpToolsProjectSet,
};
use codeskimr_server::CommandApi;
use codeskimr_storage::SqliteStore;

use crate::architecture_service::architecture_edits;
use crate::instruction_service::instruction_service;
use crate::locations::Locations;

/// Registers the commands over the catalog.
///
/// # Errors
///
/// A coded error if the registry refuses a command (one registered twice).
pub fn register(
    registry: &mut Registry,
    (store, locations): (&Arc<SqliteStore>, &Locations),
) -> Result<(), CodedError> {
    codeskimr_screens::register_mcp_tools(registry, tool_ports(store, locations)?)
}

/// What the commands work through, over the catalog.
///
/// # Errors
/// `I18N-201` if a text of the tool list is missing.
pub(crate) fn tool_ports(
    store: &Arc<SqliteStore>,
    locations: &Locations,
) -> Result<McpToolPorts, CodedError> {
    let older = OlderSwitches {
        architecture: architecture_edits(store, locations),
        instructions: instruction_service(store),
        store: store.clone(),
    };
    Ok(McpToolPorts {
        settings: store.clone(),
        older: Arc::new(older),
        projects: store.clone(),
        tools: GROUPED_TOOLS,
        sizes: tool_sizes_standard()?,
    })
}

/// The older switches of the writing tools, read where each of them lives.
struct OlderSwitches {
    architecture: Arc<ArchitectureEdits>,
    instructions: Arc<InstructionService>,
    store: Arc<SqliteStore>,
}

impl OlderToolSwitches for OlderSwitches {
    fn older_on(&self, project: ProjectId) -> Result<Vec<(&'static str, bool)>, CodedError> {
        older_switch_states(
            (&self.architecture, &self.instructions),
            self.store.as_ref(),
            project,
        )
    }
}

/// Offers the commands of the app and of the projects to the user interface.
///
/// # Errors
///
/// A coded error if the API refuses a command.
pub fn expose(api: &mut CommandApi) -> Result<(), CodedError> {
    expose_project_level(api)?;
    api.expose::<McpToolsAppGet>()?;
    api.expose::<McpToolsAppSet>()?;
    Ok(())
}

/// Offers the commands of one project.
fn expose_project_level(api: &mut CommandApi) -> Result<(), CodedError> {
    api.expose::<McpToolsProjectReset>()?;
    api.expose::<McpToolsProjectGet>()?;
    api.expose::<McpToolsProjectSet>()?;
    Ok(())
}
