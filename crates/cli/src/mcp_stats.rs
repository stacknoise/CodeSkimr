//! The command `mcp-stats` (ADR 0239): its definition with clap and the translation of its
//! arguments. What runs behind it is the command `mcp_log.stats` of the registry.

use clap::{Arg, ArgAction, ArgMatches, Command};
use codeskimr_codes::i18n::{
    CLI_ARG_JSON, CLI_ARG_STATS_CLIENT, CLI_ARG_STATS_ERRORS_ONLY, CLI_ARG_STATS_SINCE_DAYS,
    CLI_ARG_STATS_TOOL, CLI_CMD_MCP_STATS,
};

use crate::args::McpStatsArgs;
use crate::consts::{
    ARG_ERRORS_ONLY, ARG_JSON, ARG_STATS_CLIENT, ARG_STATS_SINCE_DAYS, ARG_STATS_TOOL,
    COMMAND_MCP_STATS, VALUE_STATS_CLIENT, VALUE_STATS_DAYS, VALUE_STATS_TOOL,
};
use crate::error::CliError;

fn flag(id: &'static str, help: String) -> Arg {
    Arg::new(id).long(id).action(ArgAction::SetTrue).help(help)
}

fn option(id: &'static str, value: &'static str, help: String) -> Arg {
    Arg::new(id).long(id).value_name(value).help(help)
}

/// The `mcp-stats` command.
pub fn command(say: &impl Fn(&str) -> Result<String, CliError>) -> Result<Command, CliError> {
    Ok(Command::new(COMMAND_MCP_STATS)
        .about(say(CLI_CMD_MCP_STATS)?)
        .arg(option(
            ARG_STATS_CLIENT,
            VALUE_STATS_CLIENT,
            say(CLI_ARG_STATS_CLIENT)?,
        ))
        .arg(option(
            ARG_STATS_TOOL,
            VALUE_STATS_TOOL,
            say(CLI_ARG_STATS_TOOL)?,
        ))
        .arg(
            option(
                ARG_STATS_SINCE_DAYS,
                VALUE_STATS_DAYS,
                say(CLI_ARG_STATS_SINCE_DAYS)?,
            )
            .value_parser(clap::value_parser!(u32).range(1..)),
        )
        .arg(flag(ARG_ERRORS_ONLY, say(CLI_ARG_STATS_ERRORS_ONLY)?))
        .arg(flag(ARG_JSON, say(CLI_ARG_JSON)?)))
}

/// The arguments of `mcp-stats` as the request that runs it.
pub fn args(matches: &ArgMatches) -> McpStatsArgs {
    McpStatsArgs {
        client: matches.get_one::<String>(ARG_STATS_CLIENT).cloned(),
        tool: matches.get_one::<String>(ARG_STATS_TOOL).cloned(),
        errors_only: matches.get_flag(ARG_ERRORS_ONLY),
        since_days: matches.get_one::<u32>(ARG_STATS_SINCE_DAYS).copied(),
        json: matches.get_flag(ARG_JSON),
    }
}
