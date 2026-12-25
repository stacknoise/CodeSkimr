//! The switches of the MCP tools of the app (ADR 0295): which tools agents may use at all on this
//! machine. The app is the upper limit for every project. Only a person sets a switch, through the
//! UI; the console and agents only read.

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::mcp_tools::{GroupedTool, RULES_TOOL};
use codeskimr_application::ports::{McpToolSettings, ToolSwitches};
use codeskimr_application::registry::{Command, CommandDescriptor, Request, UiProof};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Permission, ToolGroup};
use serde::{Deserialize, Serialize};

use crate::architecture::setting_descriptor;
use crate::consts::{
    MCP_TOOLS_APP_GET, MCP_TOOLS_APP_GET_DESCRIPTION, MCP_TOOLS_APP_GET_TITLE, MCP_TOOLS_APP_SET,
    MCP_TOOLS_APP_SET_DESCRIPTION, MCP_TOOLS_APP_SET_TITLE, MCP_TOOLS_SCHEMA,
};

/// What the commands work through.
pub struct McpToolPorts {
    /// The switches of the app and of the projects.
    pub settings: Arc<dyn McpToolSettings>,
    /// The tools with their groups: the table of the MCP crate.
    pub tools: &'static [GroupedTool],
}

/// One tool in an answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ToolOut {
    /// The name of the tool.
    pub name: &'static str,
    /// Whether the switch is on.
    pub on: bool,
}

/// One group in an answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GroupOut {
    /// The word of the group (`search_read`, `check_scan`, ...); the UI has the texts.
    pub group: &'static str,
    /// Whether the tools of the group change something.
    pub writes: bool,
    /// The tools of the group.
    pub tools: Vec<ToolOut>,
}

/// The answer of the commands of the app level.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct McpToolsOut {
    /// The version of this answer.
    pub schema: u32,
    /// The groups with their tools, in the order of the groups.
    pub groups: Vec<GroupOut>,
}

/// The input of `mcp_tools.app_set`: the tools to switch and the new state.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct McpToolsSetIn {
    /// The names of the tools (all tools of a group when its own switch is used).
    pub tools: Vec<String>,
    /// `true` switches them on, `false` off.
    pub on: bool,
}

/// The groups with the tools of `tools`, each with the state `on` gives. A group without a tool
/// (a feature that has no tool yet) is left out.
pub(crate) fn groups_of(tools: &[GroupedTool], on: impl Fn(&GroupedTool) -> bool) -> Vec<GroupOut> {
    ToolGroup::ALL
        .iter()
        .map(|group| GroupOut {
            group: group.label(),
            writes: group.writes(),
            tools: tools
                .iter()
                .filter(|tool| tool.group == *group)
                .map(|tool| ToolOut {
                    name: tool.name,
                    on: on(tool),
                })
                .collect(),
        })
        .filter(|group| !group.tools.is_empty())
        .collect()
}

impl McpToolPorts {
    /// The tools of the table that the names ask for; a name that is not in the table, and the
    /// tool of the rules of the project (it can never be switched off), are refused.
    pub(crate) fn named(
        &self,
        names: &[String],
        on: bool,
    ) -> Result<Vec<&'static str>, CodedError> {
        names
            .iter()
            .map(|name| {
                let tool = self.tools.iter().find(|tool| tool.name == name.as_str());
                match tool {
                    Some(tool) if on || tool.name != RULES_TOOL => Ok(tool.name),
                    _ => Err(CodedError::new(ErrorCode::RequestInvalid)),
                }
            })
            .collect()
    }

    /// The switches of the app, by group.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    pub fn app_shown(&self) -> Result<McpToolsOut, CodedError> {
        let own: ToolSwitches = self.settings.app_switches()?;
        Ok(McpToolsOut {
            schema: MCP_TOOLS_SCHEMA,
            groups: groups_of(self.tools, |tool| own.get(tool.name) != Some(&false)),
        })
    }

    /// Switches tools of the app on or off and answers the switches as they are now.
    ///
    /// Every name is checked first, then the tools are written one by one; no all-or-nothing
    /// protection is needed, as a repeated switch writes the same value.
    ///
    /// # Errors
    /// `API-101` for a name that is no tool, or for switching off the tool of the rules of the
    /// project; a coded failure of the `STO` group.
    pub fn app_changed(&self, input: &McpToolsSetIn) -> Result<McpToolsOut, CodedError> {
        let names = self.named(&input.tools, input.on)?;
        for name in names {
            self.settings.set_app_switch(name, input.on)?;
        }
        self.app_shown()
    }
}

/// Shows the switches of the MCP tools of the app.
pub struct McpToolsAppGet {
    pub(crate) ports: Arc<McpToolPorts>,
}

impl Command for McpToolsAppGet {
    type Input = ();
    type Output = McpToolsOut;
    const TOKEN_REQUIRED: bool = true;
    const DESCRIPTOR: CommandDescriptor = setting_descriptor(
        (
            MCP_TOOLS_APP_GET,
            MCP_TOOLS_APP_GET_TITLE,
            MCP_TOOLS_APP_GET_DESCRIPTION,
        ),
        Permission::Read,
    );

    fn execute(&self, _request: Request<'_, Self>) -> Result<Self::Output, CodedError> {
        self.ports.app_shown()
    }
}

/// Switches MCP tools of the app on or off; only the UI can.
pub struct McpToolsAppSet {
    pub(crate) ports: Arc<McpToolPorts>,
}

impl Command for McpToolsAppSet {
    type Input = McpToolsSetIn;
    type Output = McpToolsOut;
    const UI_PROOF: UiProof = UiProof::Required;
    const DESCRIPTOR: CommandDescriptor = setting_descriptor(
        (
            MCP_TOOLS_APP_SET,
            MCP_TOOLS_APP_SET_TITLE,
            MCP_TOOLS_APP_SET_DESCRIPTION,
        ),
        Permission::Manage,
    );

    fn execute(&self, request: Request<'_, Self>) -> Result<Self::Output, CodedError> {
        self.ports.app_changed(&request.input)
    }
}
