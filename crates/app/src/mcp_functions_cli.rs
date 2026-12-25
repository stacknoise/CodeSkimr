//! `codeskimr mcp-functions get` (ADR 0295): the commands `mcp_tools.app_get` and
//! `mcp_tools.project_get` of the registry run as the local owner, and the answer is printed as text
//! or, with `--json`, as the JSON the REST route returns. The console only reads: a person switches
//! the tools in the app.

use codeskimr_application::error::CodedError;
use codeskimr_application::registry::Registry;
use codeskimr_cli::McpFunctionsArgs;
use codeskimr_codes::ErrorCode;
use codeskimr_codes::i18n::{
    CLI_MCP_FUNCTIONS_APP, CLI_MCP_FUNCTIONS_GROUP, CLI_MCP_FUNCTIONS_LOCKED_MARK,
    CLI_MCP_FUNCTIONS_OFF, CLI_MCP_FUNCTIONS_PROJECT,
};
use codeskimr_i18n::FluentArgs;
use codeskimr_screens::mcp_tools::{GroupOut, McpToolsAppGet};
use codeskimr_screens::mcp_tools_project::{McpToolsProjectGet, McpToolsProjectIn};
use serde::Serialize;

use crate::annotations_cli::{Surroundings, say};
use crate::consts::{CLI_LINE_BREAK, CLI_LIST_SEPARATOR, functions_arg};
use crate::mcp::project_number;
use crate::mcp_tools_service::tool_ports;
use crate::wiring::open_store;
use crate::{config_files, principal};

/// The lines of the groups: how many tools are on, and the ones that are off.
fn group_lines(groups: &[GroupOut], around: &Surroundings<'_>) -> Result<Vec<String>, CodedError> {
    let locked = say(around, CLI_MCP_FUNCTIONS_LOCKED_MARK, &FluentArgs::new())?;
    let mut lines = Vec::new();
    for group in groups {
        let mut args = FluentArgs::new();
        args.set(functions_arg::GROUP, group.group);
        args.set(
            functions_arg::ON,
            group.tools.iter().filter(|tool| tool.on).count(),
        );
        args.set(functions_arg::COUNT, group.tools.len());
        lines.push(say(around, CLI_MCP_FUNCTIONS_GROUP, &args)?);
        let off: Vec<String> = group
            .tools
            .iter()
            .filter(|tool| !tool.on)
            .map(|tool| {
                if tool.locked {
                    [tool.name, locked.as_str()].concat()
                } else {
                    tool.name.to_owned()
                }
            })
            .collect();
        if !off.is_empty() {
            let mut args = FluentArgs::new();
            args.set(functions_arg::TOOLS, off.join(CLI_LIST_SEPARATOR));
            lines.push(say(around, CLI_MCP_FUNCTIONS_OFF, &args)?);
        }
    }
    Ok(lines)
}

/// The text of an answer: its head line and the lines of its groups.
fn text_of(
    head: String,
    groups: &[GroupOut],
    around: &Surroundings<'_>,
) -> Result<String, CodedError> {
    let mut lines = vec![head];
    lines.extend(group_lines(groups, around)?);
    Ok(lines.join(CLI_LINE_BREAK))
}

/// The answer as JSON, or as text under `head`.
fn printed<T: Serialize>(
    answer: &T,
    json: bool,
    text: impl FnOnce() -> Result<String, CodedError>,
) -> Result<String, CodedError> {
    if json {
        return serde_json::to_string_pretty(answer)
            .map_err(|_| CodedError::new(ErrorCode::UnexpectedInternalError));
    }
    text()
}

/// Shows which MCP tools are on: for the app, or for the project in `--project`.
///
/// # Errors
/// `PRJ-201` if the folder is not a registered project, `I18N-201` for a missing text, `APP-901`
/// if the answer cannot be written as JSON; any coded failure of the configuration or the storage.
pub fn run_mcp_functions(
    args: &McpFunctionsArgs,
    around: &Surroundings<'_>,
) -> Result<String, CodedError> {
    let config = config_files::load(around.locations, around.global, None)?;
    // Nothing was ever scanned if there is no database; opening the store would create it.
    if !around.locations.database().exists() {
        return Err(CodedError::new(ErrorCode::ProjectNotFound));
    }
    let store = open_store(around.locations, &config)?;
    let mut registry = Registry::new();
    codeskimr_screens::register_mcp_tools(&mut registry, tool_ports(&store, around.locations)?)?;
    let who = principal::resolve();
    let Some(folder) = args.project.as_deref() else {
        let answer = registry.execute::<McpToolsAppGet>(&who, ())?;
        let head = say(around, CLI_MCP_FUNCTIONS_APP, &FluentArgs::new())?;
        return printed(&answer, args.json, || text_of(head, &answer.groups, around));
    };
    let project = project_number(folder, folder.is_dir(), &store)?;
    let input = McpToolsProjectIn { project };
    let answer = registry.execute::<McpToolsProjectGet>(&who, input)?;
    let mut head_args = FluentArgs::new();
    head_args.set(
        functions_arg::PROJECT,
        folder.to_string_lossy().into_owned(),
    );
    let head = say(around, CLI_MCP_FUNCTIONS_PROJECT, &head_args)?;
    printed(&answer, args.json, || text_of(head, &answer.groups, around))
}
