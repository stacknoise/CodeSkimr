//! The command `trace` (ADR 0311): its arguments and the text of the answer, one line per frame
//! of the pasted stack trace. The text is made from the same JSON answer as `--json`.

use clap::{Arg, ArgMatches, Command};
use codeskimr_codes::i18n::{
    CLI_ARG_TRACE_FILE, CLI_ARG_TRACE_LANGUAGE, CLI_ARG_TRACE_SNAPSHOT, CLI_CMD_TRACE,
    CLI_TRACE_CANDIDATE, CLI_TRACE_CHOICE, CLI_TRACE_CUT, CLI_TRACE_HEAD, CLI_TRACE_NOT_FOUND,
    CLI_TRACE_OUTSIDE, CLI_TRACE_PROBABLE, CLI_TRACE_SURE,
};
use codeskimr_i18n::{FluentValue, I18nError};
use serde_json::Value;

use crate::args::TraceQuery;
use crate::consts::trace::{
    STATUS_CHOICE, STATUS_NOT_FOUND, STATUS_PROBABLE, STATUS_SURE, field, name,
};
use crate::consts::{
    ARG_TRACE_FILE, ARG_TRACE_LANGUAGE, ARG_TRACE_SNAPSHOT, COMMAND_TRACE, TRACE_LANGUAGES,
    VALUE_TRACE_FILE, VALUE_TRACE_SNAPSHOT,
};
use crate::error::CliError;
use crate::query_common::{Say, project_and_json, target};
use crate::speech::{Speaker, child, entries, field as field_text, text, texts};

/// The definition of `trace`.
pub(crate) fn trace_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = Command::new(COMMAND_TRACE)
        .about(say(CLI_CMD_TRACE)?)
        .arg(
            Arg::new(ARG_TRACE_FILE)
                .long(ARG_TRACE_FILE)
                .value_name(VALUE_TRACE_FILE)
                .required(true)
                .help(say(CLI_ARG_TRACE_FILE)?),
        )
        .arg(
            Arg::new(ARG_TRACE_SNAPSHOT)
                .long(ARG_TRACE_SNAPSHOT)
                .value_name(VALUE_TRACE_SNAPSHOT)
                .value_parser(clap::value_parser!(u64))
                .help(say(CLI_ARG_TRACE_SNAPSHOT)?),
        )
        .arg(
            Arg::new(ARG_TRACE_LANGUAGE)
                .long(ARG_TRACE_LANGUAGE)
                .value_name(ARG_TRACE_LANGUAGE)
                .value_parser(TRACE_LANGUAGES)
                .help(say(CLI_ARG_TRACE_LANGUAGE)?),
        );
    project_and_json(command, say)
}

/// The request of `trace` from its arguments.
pub(crate) fn trace_query(matches: &ArgMatches) -> TraceQuery {
    TraceQuery {
        target: target(matches),
        file: matches
            .get_one::<String>(ARG_TRACE_FILE)
            .cloned()
            .unwrap_or_default(),
        scan: matches.get_one::<u64>(ARG_TRACE_SNAPSHOT).copied(),
        language: matches.get_one::<String>(ARG_TRACE_LANGUAGE).cloned(),
    }
}

/// The arguments of the line of a symbol.
fn symbol_arguments(symbol: &Value) -> Vec<(&'static str, FluentValue<'static>)> {
    texts(
        symbol,
        &[
            (name::NAME, field::NAME),
            (name::PATH, field::PATH),
            (name::FIRST, field::FIRST_LINE),
            (name::LAST, field::LAST_LINE),
        ],
    )
}

/// The first line of a frame: how it was mapped.
fn frame_head(speak: &Speaker<'_>, frame: &Value) -> Result<String, I18nError> {
    let index = (name::INDEX, text(field_text(frame, field::INDEX)));
    let mut arguments = symbol_arguments(&child(frame, field::SYMBOL));
    arguments.insert(0, index.clone());
    match field_text(frame, field::STATUS).as_str() {
        STATUS_SURE => speak.say(CLI_TRACE_SURE, &arguments),
        STATUS_PROBABLE => speak.say(CLI_TRACE_PROBABLE, &arguments),
        STATUS_CHOICE => speak.say(
            CLI_TRACE_CHOICE,
            &[
                index,
                (
                    name::COUNT,
                    text(entries(frame, field::CANDIDATES).len().to_string()),
                ),
            ],
        ),
        STATUS_NOT_FOUND => speak.say(CLI_TRACE_NOT_FOUND, &[index]),
        _ => speak.say(CLI_TRACE_OUTSIDE, &[index]),
    }
}

/// The lines of one frame: its line, and for a choice one line per candidate.
fn frame_lines(speak: &Speaker<'_>, frame: &Value) -> Result<Vec<String>, I18nError> {
    let mut lines = vec![frame_head(speak, frame)?];
    for candidate in entries(frame, field::CANDIDATES) {
        lines.push(speak.say(CLI_TRACE_CANDIDATE, &symbol_arguments(candidate))?);
    }
    Ok(lines)
}

/// `trace`: the head, a note if the text was cut, then the lines of every frame.
pub(crate) fn trace_lines(speak: &Speaker<'_>, answer: &Value) -> Result<Vec<String>, I18nError> {
    let frames = entries(answer, field::FRAMES);
    let mut lines = vec![speak.say(
        CLI_TRACE_HEAD,
        &[
            (name::LANGUAGE, text(field_text(answer, field::LANGUAGE))),
            (name::COUNT, text(frames.len().to_string())),
        ],
    )?];
    if answer.get(field::CUT).and_then(Value::as_bool) == Some(true) {
        lines.push(speak.say(CLI_TRACE_CUT, &[])?);
    }
    for frame in frames {
        lines.extend(frame_lines(speak, frame)?);
    }
    Ok(lines)
}
