//! The command `compare-symbols` (ADR 0154): its arguments, the reading of a side and the text
//! of the answer. The text is made from the same JSON answer as `--json`.

use clap::{Arg, ArgAction, ArgMatches, Command};
use codeskimr_codes::i18n::{
    CLI_ARG_COMPARE_IGNORE_WHITESPACE, CLI_ARG_COMPARE_LEFT, CLI_ARG_COMPARE_RIGHT,
    CLI_CMD_COMPARE_SYMBOLS, CLI_COMPARE_SYMBOLS_HEAD, CLI_COMPARE_SYMBOLS_LEFT,
    CLI_COMPARE_SYMBOLS_RIGHT, CLI_COMPARE_SYMBOLS_SAME, CLI_COMPARE_SYMBOLS_SIDE,
    CLI_COMPARE_SYMBOLS_SIMILARITY, CLI_COMPARE_SYMBOLS_SKIPPED, CLI_COMPARE_SYMBOLS_STALE,
};
use codeskimr_i18n::I18nError;
use serde_json::Value;

use crate::args::{CompareSymbolsQuery, QueryTarget, SideArg};
use crate::consts::symbols_compare::{
    COLUMN_SEPARATOR, FIGURE_NAME_SEPARATOR, FIGURE_SEPARATOR, MARK_ADDED, MARK_CHANGED,
    MARK_EQUAL, MARK_GAP, MARK_REMOVED, PLACE_SEPARATOR, RANGE_SEPARATOR, field, name,
};
use crate::consts::{
    ARG_IGNORE_WHITESPACE, ARG_SIDE_LEFT, ARG_SIDE_RIGHT, COMMAND_COMPARE_SYMBOLS, VALUE_SIDE_LEFT,
    VALUE_SIDE_RIGHT,
};
use crate::error::CliError;
use crate::query_common::{Say, project_and_json, target, text_of};
use crate::speech::{Speaker, child, count, entries, field as field_text, plain, text};

/// The definition of `compare-symbols`.
pub(crate) fn compare_symbols_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = Command::new(COMMAND_COMPARE_SYMBOLS)
        .about(say(CLI_CMD_COMPARE_SYMBOLS)?)
        .arg(
            Arg::new(ARG_SIDE_LEFT)
                .value_name(VALUE_SIDE_LEFT)
                .help(say(CLI_ARG_COMPARE_LEFT)?)
                .required(true),
        )
        .arg(
            Arg::new(ARG_SIDE_RIGHT)
                .value_name(VALUE_SIDE_RIGHT)
                .help(say(CLI_ARG_COMPARE_RIGHT)?)
                .required(true),
        )
        .arg(
            Arg::new(ARG_IGNORE_WHITESPACE)
                .long(ARG_IGNORE_WHITESPACE)
                .action(ArgAction::SetTrue)
                .help(say(CLI_ARG_COMPARE_IGNORE_WHITESPACE)?),
        );
    project_and_json(command, say)
}

/// The request of `compare-symbols` from its arguments.
pub(crate) fn compare_symbols_action(matches: &ArgMatches) -> CompareSymbolsQuery {
    CompareSymbolsQuery {
        target: target(matches),
        left: parse_side(&text_of(matches, ARG_SIDE_LEFT)),
        right: parse_side(&text_of(matches, ARG_SIDE_RIGHT)),
        ignore_whitespace: matches.get_flag(ARG_IGNORE_WHITESPACE),
    }
}

impl CompareSymbolsQuery {
    /// Project and output.
    #[must_use]
    pub const fn target(&self) -> &QueryTarget {
        &self.target
    }
}

/// A side as typed: digits are the id of a symbol, `path:first-last` (or `path:line`) are lines of
/// a file, anything else is the qualified name of a symbol.
#[must_use]
pub fn parse_side(typed: &str) -> SideArg {
    if let Ok(id) = typed.parse::<u64>() {
        return SideArg::Symbol(id);
    }
    place_of(typed).unwrap_or_else(|| SideArg::Name(typed.to_owned()))
}

/// The place `path:first-last` or `path:line`, if the text is one.
fn place_of(typed: &str) -> Option<SideArg> {
    let (path, lines) = typed.rsplit_once(PLACE_SEPARATOR)?;
    let (first, last) = lines.split_once(RANGE_SEPARATOR).unwrap_or((lines, lines));
    if path.is_empty() {
        return None;
    }
    Some(SideArg::Place {
        path: path.to_owned(),
        first_line: first.parse().ok()?,
        last_line: last.parse().ok()?,
    })
}

/// What a side is called in a line: its qualified name, or the place for a place.
fn title(side: &Value) -> String {
    let name = field_text(side, field::NAME);
    if name.is_empty() { place(side) } else { name }
}

/// `path:first-last`.
fn place(side: &Value) -> String {
    [
        field_text(side, field::PATH),
        PLACE_SEPARATOR.to_string(),
        field_text(side, field::FIRST_LINE),
        RANGE_SEPARATOR.to_string(),
        field_text(side, field::LAST_LINE),
    ]
    .concat()
}

/// The value of a figure with one decimal, like the screen shows it; a value that is no number is
/// printed as it is.
fn figure_value(metric: &Value) -> String {
    match metric.get(field::VALUE).and_then(Value::as_f64) {
        Some(value) => format!("{value:.1}"),
        None => field_text(metric, field::VALUE),
    }
}

/// The measured values of a side, such as `loc 12, cognitive 3`.
fn figures(side: &Value) -> String {
    entries(side, field::METRICS)
        .iter()
        .map(|metric| {
            [field_text(metric, field::KIND), figure_value(metric)].join(FIGURE_NAME_SEPARATOR)
        })
        .collect::<Vec<_>>()
        .join(FIGURE_SEPARATOR)
}

fn side_line(speak: &Speaker<'_>, label: &str, side: &Value) -> Result<String, I18nError> {
    let line = speak.say(
        CLI_COMPARE_SYMBOLS_SIDE,
        &[
            (name::SIDE, text(speak.say(label, &[])?)),
            (name::NAME, text(title(side))),
            (name::PLACE, text(place(side))),
            (name::FIGURES, text(figures(side))),
        ],
    )?;
    Ok(line.trim_end().to_owned())
}

/// The line of a row at `index` of the lines of `side`, empty if the row has none there.
fn row_text(side: &Value, row: &Value, name: &str) -> String {
    row.get(name)
        .and_then(Value::as_u64)
        .and_then(|index| usize::try_from(index).ok())
        .and_then(|index| entries(side, field::LINES).get(index))
        .and_then(Value::as_str)
        .map(plain)
        .unwrap_or_default()
}

fn mark_of(kind: &str) -> &'static str {
    match kind {
        field::ROW_REMOVED => MARK_REMOVED,
        field::ROW_ADDED => MARK_ADDED,
        field::ROW_CHANGED => MARK_CHANGED,
        _ => MARK_EQUAL,
    }
}

/// The rows in two columns: the mark, the left line padded to the longest one, the right line.
fn row_lines(answer: &Value) -> Vec<String> {
    let (left, right) = (child(answer, field::LEFT), child(answer, field::RIGHT));
    let rows: Vec<(String, String, String)> = entries(answer, field::ROWS)
        .iter()
        .map(|row| {
            (
                mark_of(&field_text(row, field::KIND)).to_owned(),
                row_text(&left, row, field::LEFT),
                row_text(&right, row, field::RIGHT),
            )
        })
        .collect();
    let width = rows
        .iter()
        .map(|(_, line, _)| line.chars().count())
        .max()
        .unwrap_or_default();
    rows.into_iter()
        .map(|(mark, line, other)| {
            let padded = format!("{line:width$}");
            [
                mark.as_str(),
                MARK_GAP,
                padded.as_str(),
                COLUMN_SEPARATOR,
                other.as_str(),
            ]
            .concat()
            .trim_end()
            .to_owned()
        })
        .collect()
}

/// The number of rows that are not equal.
fn differences(answer: &Value) -> u64 {
    [field::REMOVED, field::ADDED, field::CHANGED]
        .iter()
        .map(|name| {
            answer
                .get(*name)
                .and_then(Value::as_u64)
                .unwrap_or_default()
        })
        .sum()
}

/// The note that the file of a side changed since the scan, if it did (ADR 0214).
fn stale_line(speak: &Speaker<'_>, label: &str, side: &Value) -> Result<Option<String>, I18nError> {
    if side.get(field::STALE).and_then(Value::as_bool) != Some(true) {
        return Ok(None);
    }
    let named = speak.say(label, &[])?;
    speak
        .say(CLI_COMPARE_SYMBOLS_STALE, &[(name::SIDE, text(named))])
        .map(Some)
}

/// `compare-symbols`: the figures of both sides, the similarity, then the rows in two columns.
pub(crate) fn compare_symbols_lines(
    speak: &Speaker<'_>,
    answer: &Value,
) -> Result<Vec<String>, I18nError> {
    let (left, right) = (child(answer, field::LEFT), child(answer, field::RIGHT));
    let mut lines = vec![speak.say(
        CLI_COMPARE_SYMBOLS_HEAD,
        &[
            (name::LEFT, text(title(&left))),
            (name::RIGHT, text(title(&right))),
            (name::REMOVED, count(answer, field::REMOVED)),
            (name::ADDED, count(answer, field::ADDED)),
            (name::CHANGED, count(answer, field::CHANGED)),
        ],
    )?];
    lines.push(side_line(speak, CLI_COMPARE_SYMBOLS_LEFT, &left)?);
    lines.push(side_line(speak, CLI_COMPARE_SYMBOLS_RIGHT, &right)?);
    for (label, side) in [
        (CLI_COMPARE_SYMBOLS_LEFT, &left),
        (CLI_COMPARE_SYMBOLS_RIGHT, &right),
    ] {
        lines.extend(stale_line(speak, label, side)?);
    }
    if answer.get(field::SIMILARITY).is_some_and(|v| !v.is_null()) {
        lines.push(speak.say(
            CLI_COMPARE_SYMBOLS_SIMILARITY,
            &[(name::PERCENT, count(answer, field::SIMILARITY))],
        )?);
    }
    if answer.get(field::ROWS_SKIPPED).and_then(Value::as_bool) == Some(true) {
        lines.push(speak.say(CLI_COMPARE_SYMBOLS_SKIPPED, &[])?);
    } else if differences(answer) == 0 {
        lines.push(speak.say(CLI_COMPARE_SYMBOLS_SAME, &[])?);
    }
    lines.extend(row_lines(answer));
    Ok(lines)
}

#[cfg(test)]
#[path = "symbol_compare_tests.rs"]
mod tests;
