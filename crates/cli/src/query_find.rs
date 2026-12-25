//! The query commands `similar` and `constants` (ADR 0099): "does this exist already?" asked
//! from the command line, with the questions of the MCP tools `find_similar_code` and
//! `find_constants`.

use clap::{Arg, ArgMatches, Command};
use codeskimr_codes::i18n::{
    CLI_ARG_CONSTANTS_QUERY, CLI_ARG_QUERY_SYMBOL, CLI_ARG_SIMILAR_FILE, CLI_ARG_SIMILAR_LANGUAGE,
    CLI_ARG_SIMILAR_MIN, CLI_CMD_CONSTANTS, CLI_CMD_SIMILAR,
};

use crate::args::{ConstantsQuery, QueryAction, SimilarQuery};
use crate::consts::{
    ARG_LANGUAGE, ARG_MIN_SIMILARITY, ARG_OFFSET, ARG_QUERY_SYMBOL, ARG_QUERY_TEXT, ARG_ROWS,
    ARG_SNIPPET_FILE, COMMAND_CONSTANTS, COMMAND_SIMILAR, VALUE_FILE, VALUE_LANGUAGE,
    VALUE_PERCENT, VALUE_QUERY_SYMBOL, VALUE_QUERY_TEXT,
};
use crate::error::CliError;
use crate::query_common::{Say, limit, offset, project_and_json, target, text_of};

/// `constants <query>`.
pub fn constants_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = Command::new(COMMAND_CONSTANTS)
        .about(say(CLI_CMD_CONSTANTS)?)
        .arg(
            Arg::new(ARG_QUERY_TEXT)
                .value_name(VALUE_QUERY_TEXT)
                .help(say(CLI_ARG_CONSTANTS_QUERY)?)
                .required(true),
        )
        .arg(limit(say)?)
        .arg(offset(say)?);
    project_and_json(command, say)
}

/// `similar <symbol>` or `similar --file <file> --language <id>`.
pub fn similar_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = Command::new(COMMAND_SIMILAR)
        .about(say(CLI_CMD_SIMILAR)?)
        .arg(
            Arg::new(ARG_QUERY_SYMBOL)
                .value_name(VALUE_QUERY_SYMBOL)
                .help(say(CLI_ARG_QUERY_SYMBOL)?)
                .required_unless_present(ARG_SNIPPET_FILE)
                .conflicts_with(ARG_SNIPPET_FILE),
        )
        .arg(
            Arg::new(ARG_SNIPPET_FILE)
                .long(ARG_SNIPPET_FILE)
                .value_name(VALUE_FILE)
                .requires(ARG_LANGUAGE)
                .help(say(CLI_ARG_SIMILAR_FILE)?),
        )
        .arg(
            Arg::new(ARG_LANGUAGE)
                .long(ARG_LANGUAGE)
                .value_name(VALUE_LANGUAGE)
                .requires(ARG_SNIPPET_FILE)
                .help(say(CLI_ARG_SIMILAR_LANGUAGE)?),
        )
        .arg(
            Arg::new(ARG_MIN_SIMILARITY)
                .long(ARG_MIN_SIMILARITY)
                .value_name(VALUE_PERCENT)
                .value_parser(clap::value_parser!(u32))
                .help(say(CLI_ARG_SIMILAR_MIN)?),
        )
        .arg(limit(say)?)
        .arg(offset(say)?);
    project_and_json(command, say)
}

/// The request of `similar` or `constants`.
pub fn find_action(name: &str, matches: &ArgMatches) -> QueryAction {
    let limit = matches.get_one::<u32>(ARG_ROWS).copied();
    let offset = matches.get_one::<u32>(ARG_OFFSET).copied();
    if name == COMMAND_CONSTANTS {
        return QueryAction::Constants(ConstantsQuery {
            query: text_of(matches, ARG_QUERY_TEXT),
            limit,
            offset,
            target: target(matches),
        });
    }
    let option = |id: &str| matches.get_one::<String>(id).cloned();
    QueryAction::Similar(SimilarQuery {
        symbol: option(ARG_QUERY_SYMBOL),
        file: option(ARG_SNIPPET_FILE),
        language: option(ARG_LANGUAGE),
        min_similarity: matches.get_one::<u32>(ARG_MIN_SIMILARITY).copied(),
        limit,
        offset,
        target: target(matches),
    })
}
