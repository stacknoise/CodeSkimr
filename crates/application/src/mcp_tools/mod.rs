//! Which MCP tools a project offers (ADR 0295): the rule that joins the app, the project and the
//! older switches of the writing tools. The tools and their groups come in as data, because
//! they live in the MCP crate.
//!
//! The rules in short:
//! - **App ∩ project.** A tool the app switched off is off in every project.
//! - **A reading tool follows the app** unless the project switched it off.
//! - **A writing tool is off until the project switched it on.** The app never passes its value
//!   on, so "all on" in the app opens no write right that is closed today.
//! - **The older switches stay in force.** A tool whose own switch (ADR 0188, 0153, 0292) is off
//!   is off, whatever the two levels say.

#[cfg(any(test, feature = "test-doubles"))]
pub mod memory;
#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use codeskimr_domain::ToolGroup;

use crate::consts;
use crate::ports::ToolSwitches;

/// The tool that gives an agent the rules of a project. It can never be switched off: an agent
/// that sees no tool at all must still learn the rules.
pub const RULES_TOOL: &str = consts::MCP_TOOL_RULES;

/// A tool with the group it belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupedTool {
    /// The name of the tool.
    pub name: &'static str,
    /// Its group.
    pub group: ToolGroup,
}

/// What decides whether a tool is offered.
#[derive(Debug, Clone, Copy)]
pub struct ToolSwitchInputs<'a> {
    /// The switches of the app.
    pub app: &'a ToolSwitches,
    /// The switches of the project.
    pub project: &'a ToolSwitches,
    /// The tools that an older switch of the project holds off.
    pub held_off: &'a [&'static str],
}

/// Whether `tool` is offered.
#[must_use]
pub fn is_on(tool: GroupedTool, inputs: &ToolSwitchInputs<'_>) -> bool {
    if inputs.held_off.contains(&tool.name) || inputs.app.get(tool.name) == Some(&false) {
        return false;
    }
    let own = inputs.project.get(tool.name).copied();
    if tool.group.writes() {
        own == Some(true)
    } else {
        own != Some(false)
    }
}

/// The names of the tools that are off, out of `tools`.
#[must_use]
pub fn tools_off(tools: &[GroupedTool], inputs: &ToolSwitchInputs<'_>) -> BTreeSet<&'static str> {
    tools
        .iter()
        .filter(|tool| !is_on(**tool, inputs))
        .map(|tool| tool.name)
        .collect()
}
