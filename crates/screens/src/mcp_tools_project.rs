//! The switches of the MCP tools of one project (ADR 0295): a project refines what the app allows,
//! never more. A writing tool is on in a project only after a person switched it on, either here
//! or with the older switch of the tool. Only a person sets a switch, through the UI.

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::mcp_tools::GroupedTool;
use codeskimr_application::registry::{Command, CommandDescriptor, Request, UiProof};
use codeskimr_domain::{Permission, ProjectId};
use serde::{Deserialize, Serialize};

use crate::architecture::setting_descriptor;
use crate::consts::{
    MCP_TOOLS_PROJECT_GET, MCP_TOOLS_PROJECT_GET_DESCRIPTION, MCP_TOOLS_PROJECT_GET_TITLE,
    MCP_TOOLS_PROJECT_RESET, MCP_TOOLS_PROJECT_RESET_DESCRIPTION, MCP_TOOLS_PROJECT_RESET_TITLE,
    MCP_TOOLS_PROJECT_SET, MCP_TOOLS_PROJECT_SET_DESCRIPTION, MCP_TOOLS_PROJECT_SET_TITLE,
    MCP_TOOLS_SCHEMA,
};
use crate::mcp_tools::{GroupOut, McpToolPorts, McpToolsSetIn, ToolState, groups_of};

/// The input of the commands that name only a project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct McpToolsProjectIn {
    /// The id of the project.
    pub project: u64,
}

/// The input of `mcp_tools.project_set`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct McpToolsProjectSetIn {
    /// The id of the project.
    pub project: u64,
    /// The tools and the new state, as at the level of the app.
    #[serde(flatten)]
    pub change: McpToolsSetIn,
}

/// The answer of the commands of the project level.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct McpToolsProjectOut {
    /// The version of this answer.
    pub schema: u32,
    /// Whether the project has values of its own; without, it follows the app.
    pub own: bool,
    /// The groups with their tools, in the order of the groups.
    pub groups: Vec<GroupOut>,
}

impl McpToolPorts {
    /// The switches of a project by group, with what the app locks.
    ///
    /// # Errors
    /// `PRJ-201` for an unknown project; a coded failure of the `STO` group.
    pub fn project_shown(&self, project: ProjectId) -> Result<McpToolsProjectOut, CodedError> {
        self.projects.project(project)?;
        let app = self.settings.app_switches()?;
        let own = self.settings.project_switches(project)?;
        let older = self.older.older_on(project)?;
        let state = |tool: &GroupedTool| {
            let older_on = older.iter().find(|(name, _)| *name == tool.name);
            let value = own.get(tool.name).copied();
            let on = value.unwrap_or(!tool.group.writes() || older_on.is_some_and(|(_, on)| *on));
            let locked = app.get(tool.name) == Some(&false);
            ToolState {
                on: on && !locked,
                locked,
                older_off: tool.group.writes()
                    && on
                    && !locked
                    && older_on.is_some_and(|(_, on)| !*on),
            }
        };
        Ok(McpToolsProjectOut {
            schema: MCP_TOOLS_SCHEMA,
            own: !own.is_empty(),
            groups: groups_of((self.tools, &self.sizes), state),
        })
    }

    /// Switches tools of a project and answers the switches as they are now.
    ///
    /// Every name is checked first, then the tools are written one by one; no all-or-nothing
    /// protection is needed, as a repeated switch writes the same value.
    ///
    /// # Errors
    /// `API-101` for a name that is no tool, or for switching off the tool of the rules; `PRJ-201`
    /// for an unknown project; a coded failure of the `STO` group.
    pub fn project_changed(
        &self,
        input: &McpToolsProjectSetIn,
    ) -> Result<McpToolsProjectOut, CodedError> {
        let project = ProjectId::new(input.project);
        self.projects.project(project)?;
        let names = self.named(&input.change.tools, input.change.on)?;
        for name in names {
            self.settings
                .set_project_switch(project, name, input.change.on)?;
        }
        self.project_shown(project)
    }

    /// Lets a project follow the app again.
    ///
    /// # Errors
    /// `PRJ-201` for an unknown project; a coded failure of the `STO` group.
    pub fn project_reset(&self, project: ProjectId) -> Result<McpToolsProjectOut, CodedError> {
        self.projects.project(project)?;
        self.settings.reset_project_switches(project)?;
        self.project_shown(project)
    }
}

/// Shows the switches of the MCP tools of a project.
pub struct McpToolsProjectGet {
    pub(crate) ports: Arc<McpToolPorts>,
}

impl Command for McpToolsProjectGet {
    type Input = McpToolsProjectIn;
    type Output = McpToolsProjectOut;
    const TOKEN_REQUIRED: bool = true;
    const DESCRIPTOR: CommandDescriptor = setting_descriptor(
        (
            MCP_TOOLS_PROJECT_GET,
            MCP_TOOLS_PROJECT_GET_TITLE,
            MCP_TOOLS_PROJECT_GET_DESCRIPTION,
        ),
        Permission::Read,
    );

    fn execute(&self, request: Request<'_, Self>) -> Result<Self::Output, CodedError> {
        self.ports
            .project_shown(ProjectId::new(request.input.project))
    }
}

/// Switches MCP tools of a project on or off; only the UI can.
pub struct McpToolsProjectSet {
    pub(crate) ports: Arc<McpToolPorts>,
}

impl Command for McpToolsProjectSet {
    type Input = McpToolsProjectSetIn;
    type Output = McpToolsProjectOut;
    const UI_PROOF: UiProof = UiProof::Required;
    const DESCRIPTOR: CommandDescriptor = setting_descriptor(
        (
            MCP_TOOLS_PROJECT_SET,
            MCP_TOOLS_PROJECT_SET_TITLE,
            MCP_TOOLS_PROJECT_SET_DESCRIPTION,
        ),
        Permission::Manage,
    );

    fn execute(&self, request: Request<'_, Self>) -> Result<Self::Output, CodedError> {
        self.ports.project_changed(&request.input)
    }
}

/// Lets a project follow the MCP tools of the app again; only the UI can.
pub struct McpToolsProjectReset {
    pub(crate) ports: Arc<McpToolPorts>,
}

impl Command for McpToolsProjectReset {
    type Input = McpToolsProjectIn;
    type Output = McpToolsProjectOut;
    const UI_PROOF: UiProof = UiProof::Required;
    const DESCRIPTOR: CommandDescriptor = setting_descriptor(
        (
            MCP_TOOLS_PROJECT_RESET,
            MCP_TOOLS_PROJECT_RESET_TITLE,
            MCP_TOOLS_PROJECT_RESET_DESCRIPTION,
        ),
        Permission::Manage,
    );

    fn execute(&self, request: Request<'_, Self>) -> Result<Self::Output, CodedError> {
        self.ports
            .project_reset(ProjectId::new(request.input.project))
    }
}
