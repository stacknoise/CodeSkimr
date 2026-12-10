//! The command `path` (ADR 0217): its arguments and the text of the answer, made from the same
//! JSON answer as `--json` (the answer of `find_path`).

use clap::{Arg, ArgMatches, Command};
use codeskimr_codes::i18n::{
    CLI_ARG_DEPTH, CLI_ARG_PATH_COUNT, CLI_ARG_PATH_FROM, CLI_ARG_PATH_TO, CLI_CMD_PATH,
    CLI_PATH_CUT, CLI_PATH_NONE, CLI_PATH_ROUTE, CLI_PATH_STEP,
};
use codeskimr_i18n::I18nError;
use serde_json::Value;

use crate::args::PathQuery;
use crate::consts::path_text::{CHAIN_ARROW, LAYER_JOIN, field, name};
use crate::consts::{
    ARG_DEPTH, ARG_INCLUDE_TESTS, ARG_PATH_FROM, ARG_PATH_TO, ARG_PATHS, COMMAND_PATH,
    VALUE_PATH_SYMBOL, VALUE_ROWS,
};
use crate::error::CliError;
use crate::query_common::{Say, include_tests, project_and_json, target, text_of};
use crate::speech::{Speaker, child, count, entries, field as field_text, plain, text};

/// The definition of `path`.
pub(crate) fn path_command(say: Say<'_>) -> Result<Command, CliError> {
    let symbol_option = |id: &'static str, help: &str| {
        Arg::new(id)
            .long(id)
            .value_name(VALUE_PATH_SYMBOL)
            .help(help.to_owned())
            .required(true)
    };
    let command = Command::new(COMMAND_PATH)
        .about(say(CLI_CMD_PATH)?)
        .arg(symbol_option(ARG_PATH_FROM, &say(CLI_ARG_PATH_FROM)?))
        .arg(symbol_option(ARG_PATH_TO, &say(CLI_ARG_PATH_TO)?))
        .arg(
            Arg::new(ARG_DEPTH)
                .long(ARG_DEPTH)
                .value_name(VALUE_ROWS)
                .value_parser(clap::value_parser!(u32))
                .help(say(CLI_ARG_DEPTH)?),
        )
        .arg(
            Arg::new(ARG_PATHS)
                .long(ARG_PATHS)
                .value_name(VALUE_ROWS)
                .value_parser(clap::value_parser!(usize))
                .help(say(CLI_ARG_PATH_COUNT)?),
        )
        .arg(include_tests(say)?);
    project_and_json(command, say)
}

/// The request of `path` from its arguments.
pub(crate) fn path_query(matches: &ArgMatches) -> PathQuery {
    PathQuery {
        from: text_of(matches, ARG_PATH_FROM),
        to: text_of(matches, ARG_PATH_TO),
        depth: matches.get_one::<u32>(ARG_DEPTH).copied(),
        paths: matches.get_one::<usize>(ARG_PATHS).copied(),
        include_tests: matches.get_flag(ARG_INCLUDE_TESTS),
        target: target(matches),
    }
}

/// The names of the symbols of a route in order, joined by an arrow.
fn chain(route: &Value) -> String {
    let steps = entries(route, field::STEPS);
    let first = steps
        .first()
        .map(|step| field_text(&child(step, field::CALLER), field::QUALIFIED_NAME));
    first
        .into_iter()
        .chain(
            steps
                .iter()
                .map(|step| field_text(&child(step, field::CALLEE), field::QUALIFIED_NAME)),
        )
        .map(|one| plain(&one))
        .collect::<Vec<_>>()
        .join(CHAIN_ARROW)
}

fn layers(route: &Value) -> String {
    entries(route, field::LAYERS)
        .iter()
        .filter_map(Value::as_str)
        .map(plain)
        .collect::<Vec<_>>()
        .join(LAYER_JOIN)
}

fn route_lines(
    speak: &Speaker<'_>,
    number: usize,
    route: &Value,
) -> Result<Vec<String>, I18nError> {
    let mut lines = vec![speak.say(
        CLI_PATH_ROUTE,
        &[
            (name::NUMBER, text(number.to_string())),
            (name::LENGTH, count(route, field::LENGTH)),
            (name::CONFIDENCE, text(field_text(route, field::CONFIDENCE))),
            (name::CHAIN, text(chain(route))),
            (name::LAYERS, text(layers(route))),
        ],
    )?];
    for step in entries(route, field::STEPS) {
        lines.push(speak.say(
            CLI_PATH_STEP,
            &[
                (
                    name::FROM,
                    text(plain(&field_text(
                        &child(step, field::CALLER),
                        field::QUALIFIED_NAME,
                    ))),
                ),
                (
                    name::TO,
                    text(plain(&field_text(
                        &child(step, field::CALLEE),
                        field::QUALIFIED_NAME,
                    ))),
                ),
                (name::PATH, text(plain(&field_text(step, field::PATH)))),
                (name::LINE, count(step, field::LINE)),
                (name::CONFIDENCE, text(field_text(step, field::CONFIDENCE))),
                (
                    name::ALTERNATIVES,
                    text(entries(step, field::ALTERNATIVES).len().to_string()),
                ),
            ],
        )?);
    }
    Ok(lines)
}

/// The text of the answer: every path with its steps, or the note that none was found.
pub(crate) fn path_lines(speak: &Speaker<'_>, answer: &Value) -> Result<Vec<String>, I18nError> {
    let routes = entries(answer, field::ROUTES);
    let mut lines = Vec::new();
    if routes.is_empty() {
        lines.push(speak.say(CLI_PATH_NONE, &[(name::DEPTH, count(answer, field::DEPTH))])?);
    }
    for (index, route) in routes.iter().enumerate() {
        lines.extend(route_lines(speak, index + 1, route)?);
    }
    if answer.get(field::CUT).and_then(Value::as_bool) == Some(true) {
        lines.push(speak.say(CLI_PATH_CUT, &[])?);
    }
    Ok(lines)
}
