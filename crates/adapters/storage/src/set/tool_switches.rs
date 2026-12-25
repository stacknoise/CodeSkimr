//! The switches of the MCP tools of the app and of each project (ADR 0295). The app level lives
//! in `mcp_state` next to the state of the log, the project level in `instruction_state` next to
//! the switches of the writing tools, so every process reads the current value from the same
//! place and a project file cannot set it. A value that this version does not know is ignored.

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{McpToolSettings, ToolSwitches};
use codeskimr_domain::ProjectId;
use rusqlite::params;

use super::SqliteStore;
use super::consts::{
    INSTRUCTION_STATE_SET, MCP_STATE_LIST, MCP_STATE_SET, MCP_VALUE_OFF, MCP_VALUE_ON,
    TOOL_SWITCH_KEY_PREFIX, TOOL_SWITCH_PROJECT_LIST, TOOL_SWITCH_PROJECT_RESET,
};
use super::registry::Registry;
use crate::codec::column_int;
use crate::error::StorageResult;

/// The key of the switch of `tool`.
fn switch_key(tool: &str) -> String {
    [TOOL_SWITCH_KEY_PREFIX, tool].concat()
}

/// The switch a stored row stands for: the tool name and its value, if the row is one.
fn switch_of(key: &str, value: &str) -> Option<(String, bool)> {
    let tool = key.strip_prefix(TOOL_SWITCH_KEY_PREFIX)?;
    match value {
        MCP_VALUE_ON => Some((tool.to_owned(), true)),
        MCP_VALUE_OFF => Some((tool.to_owned(), false)),
        _ => None,
    }
}

/// The switches that the stored rows stand for.
fn switches_of(
    rows: impl Iterator<Item = rusqlite::Result<(String, String)>>,
) -> StorageResult<ToolSwitches> {
    let mut switches = ToolSwitches::new();
    for row in rows {
        let (key, value) = row?;
        switches.extend(switch_of(&key, &value));
    }
    Ok(switches)
}

const fn label(on: bool) -> &'static str {
    if on { MCP_VALUE_ON } else { MCP_VALUE_OFF }
}

impl Registry {
    /// The switches of the app.
    pub(crate) fn app_tool_switches(&self) -> StorageResult<ToolSwitches> {
        let conn = self.conn();
        let mut statement = conn.prepare_cached(MCP_STATE_LIST)?;
        let rows = statement.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        switches_of(rows)
    }

    /// Switches a tool of the app.
    pub(crate) fn set_app_tool_switch(&self, tool: &str, on: bool) -> StorageResult<()> {
        self.conn()
            .execute(MCP_STATE_SET, params![switch_key(tool), label(on)])?;
        Ok(())
    }

    /// The switches of a project.
    pub(crate) fn project_tool_switches(&self, project: ProjectId) -> StorageResult<ToolSwitches> {
        let conn = self.conn();
        let mut statement = conn.prepare_cached(TOOL_SWITCH_PROJECT_LIST)?;
        let rows = statement.query_map(
            params![column_int(project.get())?, TOOL_SWITCH_KEY_PREFIX],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
        )?;
        switches_of(rows)
    }

    /// Switches a tool of a project.
    pub(crate) fn set_project_tool_switch(
        &self,
        project: ProjectId,
        tool: &str,
        on: bool,
    ) -> StorageResult<()> {
        self.conn().execute(
            INSTRUCTION_STATE_SET,
            params![column_int(project.get())?, switch_key(tool), label(on)],
        )?;
        Ok(())
    }

    /// Takes the own switches of a project away.
    pub(crate) fn reset_project_tool_switches(&self, project: ProjectId) -> StorageResult<()> {
        self.conn().execute(
            TOOL_SWITCH_PROJECT_RESET,
            params![column_int(project.get())?, TOOL_SWITCH_KEY_PREFIX],
        )?;
        Ok(())
    }
}

impl McpToolSettings for SqliteStore {
    fn app_switches(&self) -> Result<ToolSwitches, CodedError> {
        self.registry.app_tool_switches().map_err(CodedError::from)
    }

    fn set_app_switch(&self, tool: &str, on: bool) -> Result<(), CodedError> {
        self.registry
            .set_app_tool_switch(tool, on)
            .map_err(CodedError::from)
    }

    fn project_switches(&self, project: ProjectId) -> Result<ToolSwitches, CodedError> {
        self.registry
            .project_tool_switches(project)
            .map_err(CodedError::from)
    }

    fn set_project_switch(
        &self,
        project: ProjectId,
        tool: &str,
        on: bool,
    ) -> Result<(), CodedError> {
        self.registry
            .set_project_tool_switch(project, tool, on)
            .map_err(CodedError::from)
    }

    fn reset_project_switches(&self, project: ProjectId) -> Result<(), CodedError> {
        self.registry
            .reset_project_tool_switches(project)
            .map_err(CodedError::from)
    }
}
