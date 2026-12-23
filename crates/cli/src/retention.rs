//! The command `retention`: how many last scans a project lists (ADR 0155), its arguments and its
//! text. The answer is the one of `retention.set_recent` with `saved`.

use clap::{Arg, ArgAction, ArgMatches, Command};
use codeskimr_codes::i18n::{
    CLI_ARG_RETENTION_RECENT, CLI_ARG_RETENTION_RECENT_DEFAULT, CLI_CMD_RETENTION,
    CLI_RETENTION_RECENT_DEFAULT, CLI_RETENTION_RECENT_LINE, CLI_RETENTION_RECENT_OWN,
    CLI_RETENTION_SAVED,
};
use codeskimr_i18n::I18nError;
use serde_json::Value;

use crate::args::{QueryTarget, RetentionChange, RetentionQuery};
use crate::consts::{
    ARG_RETENTION_RECENT, ARG_RETENTION_RECENT_DEFAULT, COMMAND_RETENTION, VALUE_ROWS, arg, key,
};
use crate::error::CliError;
use crate::query_common::{Say, project_and_json, target};
use crate::speech::{Speaker, count, text};

/// The definition of `retention`.
pub(crate) fn retention_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = Command::new(COMMAND_RETENTION)
        .about(say(CLI_CMD_RETENTION)?)
        .arg(
            Arg::new(ARG_RETENTION_RECENT)
                .long(ARG_RETENTION_RECENT)
                .value_name(VALUE_ROWS)
                .value_parser(clap::value_parser!(u32))
                .conflicts_with(ARG_RETENTION_RECENT_DEFAULT)
                .help(say(CLI_ARG_RETENTION_RECENT)?),
        )
        .arg(
            Arg::new(ARG_RETENTION_RECENT_DEFAULT)
                .long(ARG_RETENTION_RECENT_DEFAULT)
                .action(ArgAction::SetTrue)
                .help(say(CLI_ARG_RETENTION_RECENT_DEFAULT)?),
        );
    project_and_json(command, say)
}

/// The request of `retention` from its arguments.
pub(crate) fn retention_action(matches: &ArgMatches) -> RetentionQuery {
    RetentionQuery {
        target: target(matches),
        recent: change_of(
            matches,
            (ARG_RETENTION_RECENT, ARG_RETENTION_RECENT_DEFAULT),
        ),
    }
}

/// The change a number option and its flag for the default ask for.
fn change_of(matches: &ArgMatches, (number, default): (&str, &str)) -> Option<RetentionChange> {
    if matches.get_flag(default) {
        Some(RetentionChange::Default)
    } else {
        matches
            .get_one::<u32>(number)
            .map(|count| RetentionChange::Count(*count))
    }
}

impl RetentionQuery {
    /// Project and output.
    #[must_use]
    pub const fn target(&self) -> &QueryTarget {
        &self.target
    }
}

/// `retention`: the number of last scans and where it comes from, then a note if it was saved.
pub(crate) fn retention_lines(
    speak: &Speaker<'_>,
    answer: &Value,
) -> Result<Vec<String>, I18nError> {
    let mut lines = vec![recent_line(speak, answer)?];
    if answer.get(key::SAVED).and_then(Value::as_bool) == Some(true) {
        lines.push(speak.say(CLI_RETENTION_SAVED, &[])?);
    }
    Ok(lines)
}

/// The number of last scans and where it comes from.
fn recent_line(speak: &Speaker<'_>, answer: &Value) -> Result<String, I18nError> {
    let own = answer
        .get(key::RECENT_OWN)
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let source = speak.say(
        if own {
            CLI_RETENTION_RECENT_OWN
        } else {
            CLI_RETENTION_RECENT_DEFAULT
        },
        &[],
    )?;
    speak.say(
        CLI_RETENTION_RECENT_LINE,
        &[
            (arg::COUNT, count(answer, key::RECENT)),
            (arg::SOURCE, text(source)),
            (arg::MAX, count(answer, key::RECENT_MAX)),
        ],
    )
}
