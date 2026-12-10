//! The command `layers suggest`: layers proposed from the measured dependencies (ADR 0145), its
//! arguments and its text. The answer is the one of the window "Suggest layers" with `toml`,
//! `layers_exist` and `written`.

use clap::{Arg, ArgAction, ArgMatches, Command};
use codeskimr_codes::i18n::{
    CLI_ARG_LAYERS_MAX, CLI_ARG_LAYERS_WRITE, CLI_ARG_LAYERS_YES, CLI_CMD_LAYERS,
    CLI_CMD_LAYERS_SUGGEST, CLI_LAYERS_BACK, CLI_LAYERS_BACK_HEAD, CLI_LAYERS_EXIST,
    CLI_LAYERS_HEAD, CLI_LAYERS_HINT, CLI_LAYERS_LINE, CLI_LAYERS_LINE_USES, CLI_LAYERS_NONE,
    CLI_LAYERS_UNPLACED, CLI_LAYERS_WRITTEN,
};
use codeskimr_i18n::{FluentValue, I18nError};
use serde_json::Value;

use crate::args::{LayersSuggestQuery, QueryTarget};
use crate::consts::{
    ARG_MAX_LAYERS, ARG_WRITE, ARG_YES, COMMAND_LAYERS, COMMAND_LAYERS_SUGGEST, FLAG_JOIN,
    LIST_INDENT, VALUE_ROWS, arg, key,
};
use crate::error::CliError;
use crate::query_common::{Say, project_and_json, target};
use crate::speech::{Speaker, count, entries, field, plain, text};

/// The definition of `layers` with its command `suggest`.
pub(crate) fn layers_command(say: Say<'_>) -> Result<Command, CliError> {
    let suggest = Command::new(COMMAND_LAYERS_SUGGEST)
        .about(say(CLI_CMD_LAYERS_SUGGEST)?)
        .arg(
            Arg::new(ARG_MAX_LAYERS)
                .long(ARG_MAX_LAYERS)
                .value_name(VALUE_ROWS)
                .value_parser(clap::value_parser!(u32))
                .help(say(CLI_ARG_LAYERS_MAX)?),
        )
        .arg(
            Arg::new(ARG_WRITE)
                .long(ARG_WRITE)
                .action(ArgAction::SetTrue)
                .help(say(CLI_ARG_LAYERS_WRITE)?),
        )
        .arg(
            Arg::new(ARG_YES)
                .long(ARG_YES)
                .action(ArgAction::SetTrue)
                .requires(ARG_WRITE)
                .help(say(CLI_ARG_LAYERS_YES)?),
        );
    Ok(Command::new(COMMAND_LAYERS)
        .about(say(CLI_CMD_LAYERS)?)
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(project_and_json(suggest, say)?))
}

/// The request of `layers suggest` from the arguments of `layers`.
pub(crate) fn layers_action(matches: &ArgMatches) -> Option<LayersSuggestQuery> {
    let suggest = matches.subcommand_matches(COMMAND_LAYERS_SUGGEST)?;
    Some(LayersSuggestQuery {
        max_layers: suggest.get_one::<u32>(ARG_MAX_LAYERS).copied(),
        write: suggest.get_flag(ARG_WRITE),
        confirmed: suggest.get_flag(ARG_YES),
        target: target(suggest),
    })
}

impl LayersSuggestQuery {
    /// Project and output.
    #[must_use]
    pub const fn target(&self) -> &QueryTarget {
        &self.target
    }
}

fn names(list: &Value, name: &str) -> String {
    entries(list, name)
        .iter()
        .filter_map(Value::as_str)
        .map(plain)
        .collect::<Vec<_>>()
        .join(FLAG_JOIN)
}

fn layer_line(speak: &Speaker<'_>, layer: &Value) -> Result<String, I18nError> {
    let uses = names(layer, key::MAY_USE);
    let mut shown = vec![
        (arg::NAME, text(field(layer, key::NAME))),
        (arg::NAMESPACES, text(names(layer, key::NAMESPACES))),
    ];
    if uses.is_empty() {
        return speak.say(CLI_LAYERS_LINE, &shown);
    }
    shown.push((arg::LAYERS, text(uses)));
    speak.say(CLI_LAYERS_LINE_USES, &shown)
}

fn back_line(speak: &Speaker<'_>, back: &Value) -> Result<String, I18nError> {
    speak.say(
        CLI_LAYERS_BACK,
        &[
            (arg::FROM, text(field(back, key::FROM))),
            (arg::FROM_LAYER, text(field(back, key::FROM_LAYER))),
            (arg::TO, text(field(back, key::TO))),
            (arg::TO_LAYER, text(field(back, key::TO_LAYER))),
            (arg::COUNT, count(back, key::COUNT)),
        ],
    )
}

/// What came of `--write`: written, or the sentence that says the layers exist; the hint about
/// `--write` for a mere look.
fn outcome_line(speak: &Speaker<'_>, answer: &Value, write: bool) -> Result<String, I18nError> {
    let message = match (
        answer.get(key::WRITTEN).and_then(Value::as_bool) == Some(true),
        answer.get(key::LAYERS_EXIST).and_then(Value::as_bool) == Some(true),
        write,
    ) {
        (true, _, _) => CLI_LAYERS_WRITTEN,
        (false, true, true) => CLI_LAYERS_EXIST,
        _ => CLI_LAYERS_HINT,
    };
    speak.say(message, &[])
}

/// `layers suggest`: the layers, the dependencies against them, the namespaces left out, then
/// what came of the writing.
pub(crate) fn layers_lines(
    speak: &Speaker<'_>,
    answer: &Value,
    write: bool,
) -> Result<Vec<String>, I18nError> {
    let layers = entries(answer, key::LAYERS);
    if layers.is_empty() {
        return Ok(vec![speak.say(CLI_LAYERS_NONE, &[])?]);
    }
    let head = [
        (arg::COUNT, FluentValue::from(layers.len())),
        (arg::REFERENCES, count(answer, key::REFERENCES)),
    ];
    let mut lines = vec![speak.say(CLI_LAYERS_HEAD, &head)?];
    for layer in layers {
        lines.push([LIST_INDENT, layer_line(speak, layer)?.as_str()].concat());
    }
    let back = entries(answer, key::BACK_REFERENCES);
    if !back.is_empty() {
        let shown = [(arg::COUNT, FluentValue::from(back.len()))];
        lines.push(speak.say(CLI_LAYERS_BACK_HEAD, &shown)?);
        for one in back {
            lines.push([LIST_INDENT, back_line(speak, one)?.as_str()].concat());
        }
    }
    let unplaced = names(answer, key::UNPLACED);
    if !unplaced.is_empty() {
        lines.push(speak.say(CLI_LAYERS_UNPLACED, &[(arg::NAMES, text(unplaced))])?);
    }
    lines.push(outcome_line(speak, answer, write)?);
    Ok(lines)
}
