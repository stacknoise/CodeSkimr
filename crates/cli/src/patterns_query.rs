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
use crate::query_common::{Say, limit, offset, project_and_json};

/// The definition of `patterns`.
pub(crate) fn patterns_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = Command::new(COMMAND_PATTERNS)
        .about(say(CLI_CMD_PATTERNS)?)
        .args([
            filter_arg(ARG_PATTERN, VALUE_PATTERN, say(CLI_ARG_PATTERN)?),
            filter_arg(ARG_CERTAINTY, VALUE_CERTAINTY, say(CLI_ARG_CERTAINTY)?)
                .value_parser(CERTAINTIES),
            sort_arg(say)?,
            descending_arg(say)?,
            limit(say)?,
            offset(say)?,
        ]);
    project_and_json(command, say)
}

/// An option that takes a text and narrows the places.
fn filter_arg(name: &'static str, value: &'static str, help: String) -> Arg {
    Arg::new(name).long(name).value_name(value).help(help)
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
