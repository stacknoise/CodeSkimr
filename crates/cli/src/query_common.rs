//! What the query commands share when they are defined and read: the way help texts are
//! looked up, the project and output options, the limit and the plain text of an argument.

use clap::{Arg, ArgAction, ArgMatches, Command};
use codeskimr_codes::i18n::{
    CLI_ARG_COMPARE_PROJECT, CLI_ARG_INCLUDE_TESTS, CLI_ARG_JSON, CLI_ARG_LIMIT, CLI_ARG_MARKDOWN,
    CLI_ARG_OFFSET, CLI_ARG_QUERY_PROJECT, CLI_ARG_QUERY_SYMBOL,
};

use crate::args::QueryTarget;
use crate::consts::{
    ARG_INCLUDE_TESTS, ARG_JSON, ARG_MARKDOWN, ARG_OFFSET, ARG_PROJECT, ARG_QUERY_PROJECT,
    ARG_QUERY_SYMBOL, ARG_ROWS, VALUE_QUERY_PROJECT, VALUE_QUERY_SYMBOL, VALUE_ROWS,
};
use crate::error::CliError;

pub type Say<'a> = &'a dyn Fn(&str) -> Result<String, CliError>;

pub fn project_and_json(command: Command, say: Say<'_>) -> Result<Command, CliError> {
    Ok(command
        .arg(
            Arg::new(ARG_QUERY_PROJECT)
                .long(ARG_PROJECT)
                .value_name(VALUE_QUERY_PROJECT)
                .help(say(CLI_ARG_QUERY_PROJECT)?),
        )
        .arg(
            Arg::new(ARG_JSON)
                .long(ARG_JSON)
                .action(ArgAction::SetTrue)
                .help(say(CLI_ARG_JSON)?),
        ))
}

pub fn limit(say: Say<'_>) -> Result<Arg, CliError> {
    Ok(Arg::new(ARG_ROWS)
        .long(ARG_ROWS)
        .value_name(VALUE_ROWS)
        .value_parser(clap::value_parser!(u32))
        .help(say(CLI_ARG_LIMIT)?))
}

/// The option `--offset`: rows to skip, to read the next page.
pub fn offset(say: Say<'_>) -> Result<Arg, CliError> {
    Ok(Arg::new(ARG_OFFSET)
        .long(ARG_OFFSET)
        .value_name(VALUE_ROWS)
        .value_parser(clap::value_parser!(u32))
        .help(say(CLI_ARG_OFFSET)?))
}

pub fn text_of(matches: &ArgMatches, id: &str) -> String {
    matches.get_one::<String>(id).cloned().unwrap_or_default()
}

pub fn target(matches: &ArgMatches) -> QueryTarget {
    QueryTarget {
        project: matches.get_one::<String>(ARG_QUERY_PROJECT).cloned(),
        json: matches.get_flag(ARG_JSON),
    }
}

/// All values of a repeatable argument, empty if it was not given.
pub fn texts_of(matches: &ArgMatches, id: &str) -> Vec<String> {
    matches
        .get_many::<String>(id)
        .into_iter()
        .flatten()
        .cloned()
        .collect()
}

/// The argument that names a symbol: its id or its qualified name.
pub(crate) fn symbol(say: Say<'_>) -> Result<Arg, CliError> {
    Ok(Arg::new(ARG_QUERY_SYMBOL)
        .value_name(VALUE_QUERY_SYMBOL)
        .help(say(CLI_ARG_QUERY_SYMBOL)?)
        .required(true))
}

/// The flag that lets references from test code count.
pub(crate) fn include_tests(say: Say<'_>) -> Result<Arg, CliError> {
    Ok(Arg::new(ARG_INCLUDE_TESTS)
        .long(ARG_INCLUDE_TESTS)
        .action(ArgAction::SetTrue)
        .help(say(CLI_ARG_INCLUDE_TESTS)?))
}

/// The project of `scans`, `compare` and `change` is the first argument, not an option.
pub(crate) fn project_and_output(
    command: Command,
    say: Say<'_>,
    markdown: bool,
) -> Result<Command, CliError> {
    let command = command
        .arg(
            Arg::new(ARG_QUERY_PROJECT)
                .value_name(VALUE_QUERY_PROJECT)
                .help(say(CLI_ARG_COMPARE_PROJECT)?),
        )
        .arg(
            Arg::new(ARG_JSON)
                .long(ARG_JSON)
                .action(ArgAction::SetTrue)
                .help(say(CLI_ARG_JSON)?),
        );
    if !markdown {
        return Ok(command);
    }
    Ok(command.arg(
        Arg::new(ARG_MARKDOWN)
            .long(ARG_MARKDOWN)
            .action(ArgAction::SetTrue)
            .conflicts_with(ARG_JSON)
            .help(say(CLI_ARG_MARKDOWN)?),
    ))
}
