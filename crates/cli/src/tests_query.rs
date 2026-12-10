//! The command `tests`: which tests reach a symbol, and which code no test reaches (ADR 0218),
//! its arguments and its text. The answer is the one of the tool `find_tests`.

use clap::{Arg, ArgAction, ArgMatches, Command};
use codeskimr_codes::i18n::{
    CLI_ARG_LANGUAGE_FILTER, CLI_ARG_TESTS_DESCENDING, CLI_ARG_TESTS_FILTER,
    CLI_ARG_TESTS_ONLY_CHECKED, CLI_ARG_TESTS_SORT, CLI_ARG_TESTS_SYMBOL, CLI_ARG_TESTS_VISIBILITY,
    CLI_CMD_TESTS, CLI_QUERY_NONE, CLI_QUERY_TESTS_HEAD, CLI_QUERY_TESTS_LINE,
    CLI_QUERY_TESTS_NOT_COUNTED, CLI_QUERY_TESTS_SYMBOL_LINE,
};
use codeskimr_i18n::{FluentValue, I18nError};
use serde_json::Value;

use crate::args::TestsQuery;
use crate::consts::{ARG_LANGUAGE, ARG_ROWS, COMMAND_TESTS, VALUE_LANGUAGE, arg, key};
use crate::error::CliError;
use crate::query_common::{Say, limit, project_and_json, target};
use crate::speech::{Speaker, child, entries, field, text};

/// Option of `tests`: the symbol whose tests are listed.
const ARG_TESTS_SYMBOL: &str = "symbol";
/// Placeholder shown for it.
const VALUE_TESTS_SYMBOL: &str = "SYMBOL";
/// Option of `tests`: which symbols the list holds.
const ARG_TESTS_FILTER: &str = "filter";
/// Placeholder shown for it.
const VALUE_TESTS_FILTER: &str = "FILTER";
/// The filters the command line accepts.
const TESTS_FILTERS: [&str; 4] = ["needs_test", "not_reached", "indirect", "all"];
/// Option of `tests`: only symbols with this visibility.
const ARG_TESTS_VISIBILITY: &str = "visibility";
/// Placeholder shown for it.
const VALUE_TESTS_VISIBILITY: &str = "VISIBILITY";
/// Option of `tests`: count only ways of certain references.
const ARG_TESTS_ONLY_CHECKED: &str = "only-checked";
/// Option of `tests`: the column to sort by.
const ARG_TESTS_SORT: &str = "sort";
/// Placeholder shown for it.
const VALUE_TESTS_SORT: &str = "COLUMN";
/// The columns the command line accepts.
const TESTS_COLUMNS: [&str; 5] = ["name", "path", "visibility", "usages", "state"];
/// Option of `tests`: the largest value first.
const ARG_TESTS_DESCENDING: &str = "descending";

/// The definition of `tests`.
pub(crate) fn tests_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = sort_args(
        Command::new(COMMAND_TESTS)
            .about(say(CLI_CMD_TESTS)?)
            .arg(
                Arg::new(ARG_TESTS_SYMBOL)
                    .long(ARG_TESTS_SYMBOL)
                    .value_name(VALUE_TESTS_SYMBOL)
                    .help(say(CLI_ARG_TESTS_SYMBOL)?),
            )
            .arg(
                Arg::new(ARG_TESTS_FILTER)
                    .long(ARG_TESTS_FILTER)
                    .value_name(VALUE_TESTS_FILTER)
                    .value_parser(TESTS_FILTERS)
                    .help(say(CLI_ARG_TESTS_FILTER)?),
            )
            .arg(
                Arg::new(ARG_TESTS_VISIBILITY)
                    .long(ARG_TESTS_VISIBILITY)
                    .value_name(VALUE_TESTS_VISIBILITY)
                    .help(say(CLI_ARG_TESTS_VISIBILITY)?),
            )
            .arg(
                Arg::new(ARG_LANGUAGE)
                    .long(ARG_LANGUAGE)
                    .value_name(VALUE_LANGUAGE)
                    .help(say(CLI_ARG_LANGUAGE_FILTER)?),
            )
            .arg(
                Arg::new(ARG_TESTS_ONLY_CHECKED)
                    .long(ARG_TESTS_ONLY_CHECKED)
                    .action(ArgAction::SetTrue)
                    .help(say(CLI_ARG_TESTS_ONLY_CHECKED)?),
            )
            .arg(limit(say)?),
        say,
    )?;
    project_and_json(command, say)
}

/// The options of `tests` that sort the list.
fn sort_args(command: Command, say: Say<'_>) -> Result<Command, CliError> {
    Ok(command
        .arg(
            Arg::new(ARG_TESTS_SORT)
                .long(ARG_TESTS_SORT)
                .value_name(VALUE_TESTS_SORT)
                .value_parser(TESTS_COLUMNS)
                .help(say(CLI_ARG_TESTS_SORT)?),
        )
        .arg(
            Arg::new(ARG_TESTS_DESCENDING)
                .long(ARG_TESTS_DESCENDING)
                .action(ArgAction::SetTrue)
                .requires(ARG_TESTS_SORT)
                .help(say(CLI_ARG_TESTS_DESCENDING)?),
        ))
}

/// The request of `tests` from its arguments.
pub(crate) fn tests_action(matches: &ArgMatches) -> TestsQuery {
    let text_of = |name: &str| matches.get_one::<String>(name).cloned();
    TestsQuery {
        symbol: text_of(ARG_TESTS_SYMBOL),
        filter: text_of(ARG_TESTS_FILTER),
        visibility: text_of(ARG_TESTS_VISIBILITY),
        language: text_of(ARG_LANGUAGE),
        only_checked: matches.get_flag(ARG_TESTS_ONLY_CHECKED),
        sort: text_of(ARG_TESTS_SORT),
        descending: matches.get_flag(ARG_TESTS_DESCENDING),
        limit: matches.get_one::<u32>(ARG_ROWS).copied(),
        target: target(matches),
    }
}

fn number(value: &Value, name: &str) -> FluentValue<'static> {
    child(value, name)
        .as_u64()
        .map_or_else(|| FluentValue::from(0), FluentValue::from)
}

/// `tests`: the sums over the project, then the symbols; with `--symbol` the tests of that symbol.
pub(crate) fn tests_lines(speak: &Speaker<'_>, answer: &Value) -> Result<Vec<String>, I18nError> {
    if answer.get(key::TESTS).is_some() {
        return symbol_lines(speak, answer);
    }
    let totals = child(answer, key::TOTALS);
    let mut lines = vec![speak.say(
        CLI_QUERY_TESTS_HEAD,
        &[
            (arg::SHOWN, number(&totals, key::SYMBOLS)),
            (arg::TOTAL, number(&totals, key::NOT_REACHED)),
            (arg::COUNT, number(&totals, key::INDIRECT)),
            (arg::KEPT, number(&totals, key::TESTS)),
        ],
    )?];
    if answer.get(key::NOT_COUNTED).and_then(Value::as_bool) == Some(true) {
        lines.push(speak.say(CLI_QUERY_TESTS_NOT_COUNTED, &[])?);
    }
    let listed = entries(answer, key::SYMBOLS);
    if listed.is_empty() {
        lines.push(speak.say(CLI_QUERY_NONE, &[])?);
    }
    for found in listed {
        lines.push(speak.say(
            CLI_QUERY_TESTS_LINE,
            &[
                (arg::KIND, text(field(found, key::KIND))),
                (arg::NAME, text(field(found, key::QUALIFIED_NAME))),
                (arg::PATH, text(field(found, key::PATH))),
                (arg::REASON, text(field(found, key::REACH))),
            ],
        )?);
    }
    Ok(lines)
}

fn symbol_lines(speak: &Speaker<'_>, answer: &Value) -> Result<Vec<String>, I18nError> {
    let listed = entries(answer, key::TESTS);
    if listed.is_empty() {
        return Ok(vec![speak.say(CLI_QUERY_NONE, &[])?]);
    }
    listed
        .iter()
        .map(|found| {
            speak.say(
                CLI_QUERY_TESTS_SYMBOL_LINE,
                &[
                    (arg::NAME, text(field(found, key::QUALIFIED_NAME))),
                    (arg::PATH, text(field(found, key::PATH))),
                    (arg::COUNT, number(found, key::DISTANCE)),
                    (arg::REASON, text(field(found, key::CHECKED))),
                ],
            )
        })
        .collect()
}
