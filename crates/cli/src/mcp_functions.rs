//! The command `mcp-functions get` (ADR 0295): its definition with clap and the translation of its
//! arguments. It only reads; a person switches the tools in the app. What runs behind it are the
//! commands `mcp_tools.app_get` and `mcp_tools.project_get` of the registry.

use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command};
use codeskimr_codes::i18n::{
    CLI_ARG_JSON, CLI_ARG_PROJECT, CLI_CMD_MCP_FUNCTIONS, CLI_CMD_MCP_FUNCTIONS_GET,
};

use crate::args::McpFunctionsArgs;
use crate::consts::{
    ARG_JSON, ARG_PROJECT, COMMAND_MCP_FUNCTIONS, COMMAND_MCP_FUNCTIONS_GET, VALUE_DIR,
};
use crate::error::CliError;

/// The `mcp-functions` command with its one verb `get`.
pub fn command(say: &impl Fn(&str) -> Result<String, CliError>) -> Result<Command, CliError> {
    let get = Command::new(COMMAND_MCP_FUNCTIONS_GET)
        .about(say(CLI_CMD_MCP_FUNCTIONS_GET)?)
        .arg(
            Arg::new(ARG_PROJECT)
                .long(ARG_PROJECT)
                .value_name(VALUE_DIR)
                .value_parser(clap::value_parser!(PathBuf))
                .help(say(CLI_ARG_PROJECT)?),
        )
        .arg(
            Arg::new(ARG_JSON)
                .long(ARG_JSON)
                .action(ArgAction::SetTrue)
                .help(say(CLI_ARG_JSON)?),
        );
    Ok(Command::new(COMMAND_MCP_FUNCTIONS)
        .about(say(CLI_CMD_MCP_FUNCTIONS)?)
        .subcommand_required(true)
        .subcommand(get))
}

/// The arguments of `mcp-functions get` as the request that runs it.
pub fn args(matches: &ArgMatches) -> McpFunctionsArgs {
    let get = matches.subcommand_matches(COMMAND_MCP_FUNCTIONS_GET);
    McpFunctionsArgs {
        project: get.and_then(|get| get.get_one::<PathBuf>(ARG_PROJECT).cloned()),
        json: get.is_some_and(|get| get.get_flag(ARG_JSON)),
    }
}
