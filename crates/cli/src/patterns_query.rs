//! The command `patterns`, its definition and its options (ADR 0152): `--sort` and `--descending`
//! sort the places before the cut at the limit (ADR 0205), so the sort reaches every place.

use clap::builder::PossibleValuesParser;
use clap::{Arg, ArgAction, ArgMatches, Command};
use codeskimr_codes::i18n::{
    CLI_ARG_CERTAINTY, CLI_ARG_PATTERN, CLI_ARG_PATTERNS_DESCENDING, CLI_ARG_PATTERNS_SORT,
    CLI_CMD_PATTERNS,
};

use crate::consts::{
    ARG_CERTAINTY, ARG_PATTERN, ARG_PATTERNS_DESCENDING, ARG_PATTERNS_SORT, CERTAINTIES,
    COMMAND_PATTERNS, PATTERNS_COLUMNS, VALUE_CERTAINTY, VALUE_PATTERN, VALUE_PATTERNS_SORT,
};
use crate::error::CliError;
use crate::query_common::{Say, limit, project_and_json};

/// The definition of `patterns`.
pub(crate) fn patterns_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = Command::new(COMMAND_PATTERNS)
        .about(say(CLI_CMD_PATTERNS)?)
        .arg(
            Arg::new(ARG_PATTERN)
                .long(ARG_PATTERN)
                .value_name(VALUE_PATTERN)
                .help(say(CLI_ARG_PATTERN)?),
        )
        .arg(
            Arg::new(ARG_CERTAINTY)
                .long(ARG_CERTAINTY)
                .value_name(VALUE_CERTAINTY)
                .value_parser(CERTAINTIES)
                .help(say(CLI_ARG_CERTAINTY)?),
        )
        .arg(sort_arg(say)?)
        .arg(descending_arg(say)?)
        .arg(limit(say)?);
    project_and_json(command, say)
}

/// The option that names the column the places are sorted by.
fn sort_arg(say: Say<'_>) -> Result<Arg, CliError> {
    Ok(Arg::new(ARG_PATTERNS_SORT)
        .long(ARG_PATTERNS_SORT)
        .value_name(VALUE_PATTERNS_SORT)
        .value_parser(PossibleValuesParser::new(PATTERNS_COLUMNS.iter().copied()))
        .help(say(CLI_ARG_PATTERNS_SORT)?))
}

/// The flag that turns the sort around.
fn descending_arg(say: Say<'_>) -> Result<Arg, CliError> {
    Ok(Arg::new(ARG_PATTERNS_DESCENDING)
        .long(ARG_PATTERNS_DESCENDING)
        .action(ArgAction::SetTrue)
        .requires(ARG_PATTERNS_SORT)
        .help(say(CLI_ARG_PATTERNS_DESCENDING)?))
}

/// The column and the direction the user named.
pub(crate) fn sort_of(matches: &ArgMatches) -> (Option<String>, bool) {
    (
        matches.get_one::<String>(ARG_PATTERNS_SORT).cloned(),
        matches.get_flag(ARG_PATTERNS_DESCENDING),
    )
}
