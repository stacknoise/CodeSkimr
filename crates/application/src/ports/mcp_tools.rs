//! The switches of the MCP tools of the app and of each project (ADR 0295; adapter:
//! `codeskimr_storage`). The app level lives next to the state of the MCP log, the project level
//! next to the other settings of the project, and a project file cannot set either.

use std::collections::BTreeMap;

use codeskimr_domain::ProjectId;

use crate::error::CodedError;

/// The stored switches: a tool that is not in the map was never switched.
pub type ToolSwitches = BTreeMap<String, bool>;

/// The switches of the tools. `true` is on, `false` is off.
pub trait McpToolSettings: Send + Sync {
    /// The switches of the app.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn app_switches(&self) -> Result<ToolSwitches, CodedError>;

    /// Switches a tool of the app on or off.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn set_app_switch(&self, tool: &str, on: bool) -> Result<(), CodedError>;

    /// The switches of a project.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn project_switches(&self, project: ProjectId) -> Result<ToolSwitches, CodedError>;

    /// Switches a tool of a project on or off.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn set_project_switch(
        &self,
        project: ProjectId,
        tool: &str,
        on: bool,
    ) -> Result<(), CodedError>;

    /// Takes the own values of a project away, so that it follows the app again.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn reset_project_switches(&self, project: ProjectId) -> Result<(), CodedError>;
}
