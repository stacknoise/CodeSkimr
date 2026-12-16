//! The command `agent_setup.get` (ADR 0248): the texts a person copies into the files of an agent
//! so that it uses the program well. The command only builds texts from the folder it is given. It
//! reads no file, writes none and starts nothing: the program writes no file of an agent, the
//! person does. It touches no project data, so the right `read` is enough.

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::Permission;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::consts::{
    AGENT_SETUP_ARG_MCP, AGENT_SETUP_ARG_PROJECT, AGENT_SETUP_ARG_TOOLS, AGENT_SETUP_FILE_HOOKS,
    AGENT_SETUP_FILE_INSTRUCTIONS, AGENT_SETUP_FILE_MCP, AGENT_SETUP_FOLDER_MAX,
    AGENT_SETUP_FORMAT_JSON, AGENT_SETUP_FORMAT_MARKDOWN, AGENT_SETUP_GET,
    AGENT_SETUP_GET_DESCRIPTION, AGENT_SETUP_GET_TITLE, AGENT_SETUP_HOOKS,
    AGENT_SETUP_INSTRUCTIONS, AGENT_SETUP_KEY_ARGS, AGENT_SETUP_KEY_COMMAND,
    AGENT_SETUP_KEY_SERVERS, AGENT_SETUP_PART_HOOKS, AGENT_SETUP_PART_INSTRUCTIONS,
    AGENT_SETUP_PART_MCP, AGENT_SETUP_PROGRAM, AGENT_SETUP_SERVER_NAME, AGENT_SETUP_TOOLS_CORE,
};

/// The command `agent_setup.get`.
pub struct AgentSetupGet;

/// The input of `agent_setup.get`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgentSetupInput {
    /// The project folder the agent is started for, as it stands in the entry of the server.
    pub folder: String,
    /// Offer the agent only the short tool list (ADR 0241).
    #[serde(default)]
    pub core_tools: bool,
}

/// One text of the setup help.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SetupPart {
    /// Which part this is: `mcp`, `instructions` or `hooks`.
    pub id: &'static str,
    /// The file of the agent the text belongs into, relative to the project folder.
    pub file: &'static str,
    /// The format of the text: `json` or `markdown`.
    pub format: &'static str,
    /// The text to copy.
    pub content: String,
}

/// The output of `agent_setup.get`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AgentSetupOut {
    /// The texts, in the order a person sets up: the entry of the server, the instructions and
    /// the example hooks.
    pub parts: Vec<SetupPart>,
}

/// The entry of the MCP server for `.mcp.json`, started for `folder`.
fn mcp_entry(folder: &str, core_tools: bool) -> String {
    let mut args = vec![AGENT_SETUP_ARG_MCP, AGENT_SETUP_ARG_PROJECT, folder];
    if core_tools {
        args.extend([AGENT_SETUP_ARG_TOOLS, AGENT_SETUP_TOOLS_CORE]);
    }
    let server: Value =
        json!({ AGENT_SETUP_KEY_COMMAND: AGENT_SETUP_PROGRAM, AGENT_SETUP_KEY_ARGS: args });
    let file: Value = json!({ AGENT_SETUP_KEY_SERVERS: { AGENT_SETUP_SERVER_NAME: server } });
    serde_json::to_string_pretty(&file).unwrap_or_default()
}

/// The texts of the setup help for the project in `folder`.
#[must_use]
pub fn agent_setup(folder: &str, core_tools: bool) -> Vec<SetupPart> {
    vec![
        SetupPart {
            id: AGENT_SETUP_PART_MCP,
            file: AGENT_SETUP_FILE_MCP,
            format: AGENT_SETUP_FORMAT_JSON,
            content: mcp_entry(folder, core_tools),
        },
        SetupPart {
            id: AGENT_SETUP_PART_INSTRUCTIONS,
            file: AGENT_SETUP_FILE_INSTRUCTIONS,
            format: AGENT_SETUP_FORMAT_MARKDOWN,
            content: AGENT_SETUP_INSTRUCTIONS.to_owned(),
        },
        SetupPart {
            id: AGENT_SETUP_PART_HOOKS,
            file: AGENT_SETUP_FILE_HOOKS,
            format: AGENT_SETUP_FORMAT_JSON,
            content: AGENT_SETUP_HOOKS.to_owned(),
        },
    ]
}

impl Command for AgentSetupGet {
    type Input = AgentSetupInput;
    type Output = AgentSetupOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(AGENT_SETUP_GET),
        title_key: AGENT_SETUP_GET_TITLE,
        description_key: AGENT_SETUP_GET_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<AgentSetupOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        if request.input.folder.len() > AGENT_SETUP_FOLDER_MAX {
            return Err(CodedError::new(ErrorCode::RequestInvalid));
        }
        Ok(AgentSetupOut {
            parts: agent_setup(&request.input.folder, request.input.core_tools),
        })
    }
}

#[cfg(test)]
#[path = "agent_setup_tests.rs"]
mod tests;
