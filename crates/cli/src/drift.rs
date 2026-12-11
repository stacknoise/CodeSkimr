//! The command `drift` (ADR 0219): the architecture over the scans, its arguments and its text.
//! The text is made from the same JSON answer as `--json` (the answer of `stats.drift`).

use clap::{Arg, ArgMatches, Command};
use codeskimr_codes::i18n::{
    CLI_ARG_DRIFT_GROUP, CLI_ARG_DRIFT_WINDOW, CLI_CMD_DRIFT, DRIFT_GAP, DRIFT_HEAD,
    DRIFT_MARKER_RULES, DRIFT_MARKER_VERSION, DRIFT_MARKERS, DRIFT_NONE, DRIFT_ROW,
};
use codeskimr_i18n::I18nError;
use serde_json::Value;

use crate::args::{DriftQuery, QueryTarget};
use crate::change_text::time_text;
use crate::consts::{
    ARG_DRIFT_GROUP, ARG_DRIFT_WINDOW, COMMAND_DRIFT, DRIFT_GROUPS, LIST_INDENT, VALUE_DAYS,
    VALUE_GROUPING, drift,
};
use crate::error::CliError;
use crate::query::project_and_output;
use crate::query_common::{Say, target};
use crate::speech::{Speaker, count, entries, field, text};

/// The definition of `drift`.
pub(crate) fn drift_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = Command::new(COMMAND_DRIFT)
        .about(say(CLI_CMD_DRIFT)?)
        .arg(
            Arg::new(ARG_DRIFT_WINDOW)
                .long(ARG_DRIFT_WINDOW)
                .value_name(VALUE_DAYS)
                .value_parser(clap::value_parser!(u32))
                .help(say(CLI_ARG_DRIFT_WINDOW)?),
        )
        .arg(
            Arg::new(ARG_DRIFT_GROUP)
                .long(ARG_DRIFT_GROUP)
                .value_name(VALUE_GROUPING)
                .value_parser(DRIFT_GROUPS)
                .help(say(CLI_ARG_DRIFT_GROUP)?),
        );
    project_and_output(command, say, false)
}

/// The request of `drift` from its arguments.
pub(crate) fn drift_query(matches: &ArgMatches) -> DriftQuery {
    DriftQuery {
        window_days: matches.get_one::<u32>(ARG_DRIFT_WINDOW).copied(),
        grouping: matches.get_one::<String>(ARG_DRIFT_GROUP).cloned(),
        target: target(matches),
    }
}

impl DriftQuery {
    /// Project and output.
    #[must_use]
    pub const fn target(&self) -> &QueryTarget {
        &self.target
    }
}

/// The text that a table of words gives a word of the answer; the word itself if it has none.
fn spoken(speak: &Speaker<'_>, table: &[(&str, &str)], word: &str) -> Result<String, I18nError> {
    match table.iter().find(|(known, _)| *known == word) {
        Some((_, message)) => speak.say(message, &[]),
        None => Ok(word.to_owned()),
    }
}

/// A figure of a row, or the sign for a gap.
fn number(speak: &Speaker<'_>, row: &Value, name: &str) -> Result<String, I18nError> {
    match row.get(name).and_then(Value::as_u64) {
        Some(value) => Ok(value.to_string()),
        None => speak.say(DRIFT_GAP, &[]),
    }
}

fn row_line(speak: &Speaker<'_>, row: &Value) -> Result<String, I18nError> {
    let figure = spoken(speak, &drift::FIGURES, &field(row, drift::FIGURE))?;
    let verdict = spoken(speak, &drift::VERDICTS, &field(row, drift::VERDICT))?;
    speak.say(
        DRIFT_ROW,
        &[
            (drift::ARG_FIGURE, text(figure)),
            (drift::ARG_NOW, text(number(speak, row, drift::NOW)?)),
            (drift::ARG_MONTH, text(number(speak, row, drift::DAYS_30)?)),
            (drift::ARG_HALF, text(number(speak, row, drift::DAYS_180)?)),
            (drift::ARG_VERDICT, text(verdict)),
        ],
    )
}

fn marker_line(speak: &Speaker<'_>, marker: &Value) -> Result<String, I18nError> {
    let time = text(time_text(
        marker
            .get(drift::AT)
            .and_then(Value::as_i64)
            .unwrap_or_default(),
    ));
    if field(marker, drift::KIND) == drift::KIND_VERSION {
        speak.say(
            DRIFT_MARKER_VERSION,
            &[
                (drift::ARG_TIME, time),
                (
                    drift::ARG_VERSION,
                    text(field(marker, drift::PROGRAM_VERSION)),
                ),
            ],
        )
    } else {
        speak.say(DRIFT_MARKER_RULES, &[(drift::ARG_TIME, time)])
    }
}

/// `drift`: the head, the table, then the markers.
pub(crate) fn drift_lines(speak: &Speaker<'_>, answer: &Value) -> Result<Vec<String>, I18nError> {
    if answer.get(drift::FIRST_AT).is_none_or(Value::is_null) {
        return Ok(vec![speak.say(DRIFT_NONE, &[])?]);
    }
    let mut lines = vec![speak.say(
        DRIFT_HEAD,
        &[
            (drift::ARG_SCANS, count(answer, drift::SCANS)),
            (drift::ARG_GROUPING, text(field(answer, drift::GROUPING))),
        ],
    )?];
    for row in entries(answer, drift::ROWS) {
        lines.push(row_line(speak, row)?);
    }
    let markers = entries(answer, drift::MARKERS);
    if !markers.is_empty() {
        lines.push(speak.say(DRIFT_MARKERS, &[])?);
        for marker in markers {
            lines.push(format!("{LIST_INDENT}{}", marker_line(speak, marker)?));
        }
    }
    Ok(lines)
}
