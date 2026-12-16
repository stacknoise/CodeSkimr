//! The command `agent-setup` (ADR 0248): its definition with clap and the translation of its
//! arguments. What runs behind it is the command `agent_setup.get` of the registry.

use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command};
use codeskimr_codes::i18n::{CLI_ARG_JSON, CLI_ARG_PROJECT, CLI_ARG_TOOLS, CLI_CMD_AGENT_SETUP};

use crate::args::AgentSetupArgs;
use crate::consts::{
    ARG_JSON, ARG_PROJECT, ARG_TOOLS, COMMAND_AGENT_SETUP, TOOLS_ALL, TOOLS_CORE, VALUE_DIR,
    VALUE_TOOLS,
};
use crate::error::CliError;

/// The option `--tools core|all` of `mcp` and `agent-setup` (ADR 0241).
pub(crate) fn tools_arg(help: String) -> Arg {
    Arg::new(ARG_TOOLS)
        .long(ARG_TOOLS)
        .value_name(VALUE_TOOLS)
        .value_parser([TOOLS_ALL, TOOLS_CORE])
        .default_value(TOOLS_ALL)
        .help(help)
}

/// The `agent-setup` command.
pub fn command(say: &impl Fn(&str) -> Result<String, CliError>) -> Result<Command, CliError> {
    Ok(Command::new(COMMAND_AGENT_SETUP)
        .about(say(CLI_CMD_AGENT_SETUP)?)
        .arg(
            Arg::new(ARG_PROJECT)
                .long(ARG_PROJECT)
                .value_name(VALUE_DIR)
                .value_parser(clap::value_parser!(PathBuf))
                .help(say(CLI_ARG_PROJECT)?),
        )
        .arg(tools_arg(say(CLI_ARG_TOOLS)?))
        .arg(
            Arg::new(ARG_JSON)
                .long(ARG_JSON)
                .action(ArgAction::SetTrue)
                .help(say(CLI_ARG_JSON)?),
        ))
}

/// The arguments of `agent-setup` as the request that runs it.
pub fn args(matches: &ArgMatches) -> AgentSetupArgs {
    AgentSetupArgs {
        project: matches.get_one::<PathBuf>(ARG_PROJECT).cloned(),
        core_tools: matches.get_one::<String>(ARG_TOOLS).map(String::as_str) == Some(TOOLS_CORE),
        json: matches.get_flag(ARG_JSON),
    }
}
