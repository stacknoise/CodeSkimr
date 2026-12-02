//! The command `explain` (ADR 0158): its arguments and the text of the answer, an outline of the
//! flow graph. The text is made from the same JSON answer as `--json`.

use clap::{Arg, ArgMatches, Command};
use codeskimr_codes::i18n::{
    CLI_ARG_EXPLAIN_MODE, CLI_CMD_EXPLAIN, CLI_EXPLAIN_HEAD, CLI_EXPLAIN_NODE, CLI_EXPLAIN_STALE,
    CLI_EXPLAIN_WAY, CLI_EXPLAIN_WAYS,
};
use codeskimr_i18n::I18nError;
use serde_json::Value;

use crate::args::ExplainQuery;
use crate::consts::symbols_explain::{
    KIND_WORDS, PART_SEPARATOR, RANGE_JOIN, WAY_SEPARATOR, field, name,
};
use crate::consts::{
    ARG_EXPLAIN_MODE, COMMAND_EXPLAIN, EXPLAIN_MODE_DEFAULT, EXPLAIN_MODES, VALUE_EXPLAIN_MODE,
};
use crate::error::CliError;
use crate::query::symbol;
use crate::query_common::{Say, project_and_json, target, text_of};
use crate::speech::{Speaker, child, entries, field as field_text, text};

/// The definition of `explain`.
pub(crate) fn explain_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = Command::new(COMMAND_EXPLAIN)
        .about(say(CLI_CMD_EXPLAIN)?)
        .arg(symbol(say)?)
        .arg(
            Arg::new(ARG_EXPLAIN_MODE)
                .long(ARG_EXPLAIN_MODE)
                .value_name(VALUE_EXPLAIN_MODE)
                .value_parser(EXPLAIN_MODES)
                .default_value(EXPLAIN_MODE_DEFAULT)
                .help(say(CLI_ARG_EXPLAIN_MODE)?),
        );
    project_and_json(command, say)
}

/// The request of `explain` from its arguments.
pub(crate) fn explain_query(matches: &ArgMatches) -> ExplainQuery {
    ExplainQuery {
        target: target(matches),
        symbol: text_of(matches, crate::consts::ARG_QUERY_SYMBOL),
        mode: text_of(matches, ARG_EXPLAIN_MODE),
    }
}

/// The word for a kind of node or edge, in the language of the speaker.
fn word(speak: &Speaker<'_>, kind: &str) -> Result<String, I18nError> {
    match KIND_WORDS.iter().find(|(known, _)| *known == kind) {
        Some((_, id)) => speak.say(id, &[]),
        None => Ok(kind.to_owned()),
    }
}

/// The lines of a node, ` 5-9`; none for the start and the end.
fn lines_of(node: &Value) -> String {
    let (first, last) = (
        field_text(node, field::FIRST_LINE),
        field_text(node, field::LAST_LINE),
    );
    if first.is_empty() {
        String::new()
    } else if first == last {
        first
    } else {
        [first, last].join(RANGE_JOIN)
    }
}

/// The ways out of the node at `index`: `yes 3, no 7`.
fn ways(speak: &Speaker<'_>, edges: &[Value], index: usize) -> Result<String, I18nError> {
    let mut found = Vec::new();
    for edge in edges {
        if edge.get(field::FROM).and_then(Value::as_u64) != u64::try_from(index).ok() {
            continue;
        }
        found.push(speak.say(
            CLI_EXPLAIN_WAY,
            &[
                (
                    name::KIND,
                    text(word(speak, &field_text(edge, field::KIND))?),
                ),
                (name::TO, text(field_text(edge, field::TO))),
            ],
        )?);
    }
    Ok(found.join(WAY_SEPARATOR))
}

/// The line of a node: its number and kind, then its lines and its ways out if it has any.
fn node_line(
    speak: &Speaker<'_>,
    node: &Value,
    (index, edges): (usize, &[Value]),
) -> Result<String, I18nError> {
    let mut parts = vec![
        speak.say(
            CLI_EXPLAIN_NODE,
            &[
                (name::INDEX, text(index.to_string())),
                (
                    name::KIND,
                    text(word(speak, &field_text(node, field::KIND))?),
                ),
            ],
        )?,
        lines_of(node),
    ];
    let out = ways(speak, edges, index)?;
    if !out.is_empty() {
        parts.push(speak.say(CLI_EXPLAIN_WAYS, &[(name::WAYS, text(out))])?);
    }
    parts.retain(|part| !part.is_empty());
    Ok(parts.join(PART_SEPARATOR))
}

/// `explain`: the head, a warning if the file changed, then one line per node with its lines and
/// the ways out of it.
pub(crate) fn explain_lines(speak: &Speaker<'_>, answer: &Value) -> Result<Vec<String>, I18nError> {
    let mut lines = vec![speak.say(
        CLI_EXPLAIN_HEAD,
        &[
            (name::NAME, text(field_text(answer, field::NAME))),
            (name::KIND, text(field_text(answer, field::KIND))),
            (name::LANGUAGE, text(field_text(answer, field::LANGUAGE))),
            (name::FIRST, text(field_text(answer, field::FIRST_LINE))),
            (name::LAST, text(field_text(answer, field::LAST_LINE))),
        ],
    )?];
    if answer.get(field::STALE).and_then(Value::as_bool) == Some(true) {
        lines.push(speak.say(CLI_EXPLAIN_STALE, &[])?);
    }
    let flow = child(answer, field::FLOW);
    let edges = entries(&flow, field::EDGES);
    for (index, node) in entries(&flow, field::NODES).iter().enumerate() {
        lines.push(node_line(speak, node, (index, edges))?);
    }
    Ok(lines)
}
