//! The command `retention`: how many scans a project keeps (ADR 0133), its arguments and its
//! text. The answer is the one of `retention.set` with `saved` and `deleted_scans`.

use clap::{Arg, ArgAction, ArgMatches, Command};
use codeskimr_codes::i18n::{
    CLI_ARG_RETENTION_DEFAULT, CLI_ARG_RETENTION_SET, CLI_ARG_RETENTION_YES, CLI_CMD_RETENTION,
    CLI_RETENTION_CONFIRM, CLI_RETENTION_DEFAULT, CLI_RETENTION_LINE, CLI_RETENTION_OWN,
    CLI_RETENTION_SAVED, CLI_RETENTION_SAVED_NONE,
};
use codeskimr_i18n::I18nError;
use serde_json::Value;

use crate::args::{QueryTarget, RetentionChange, RetentionQuery};
use crate::consts::{
    ARG_RETENTION_DEFAULT, ARG_RETENTION_SET, ARG_YES, COMMAND_RETENTION, VALUE_ROWS, arg, key,
};
use crate::error::CliError;
use crate::query_common::{Say, project_and_json, target};
use crate::speech::{Speaker, count, text};

/// The definition of `retention`.
pub(crate) fn retention_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = Command::new(COMMAND_RETENTION)
        .about(say(CLI_CMD_RETENTION)?)
        .arg(
            Arg::new(ARG_RETENTION_SET)
                .long(ARG_RETENTION_SET)
                .value_name(VALUE_ROWS)
                .value_parser(clap::value_parser!(u32))
                .conflicts_with(ARG_RETENTION_DEFAULT)
                .help(say(CLI_ARG_RETENTION_SET)?),
        )
        .arg(
            Arg::new(ARG_RETENTION_DEFAULT)
                .long(ARG_RETENTION_DEFAULT)
                .action(ArgAction::SetTrue)
                .help(say(CLI_ARG_RETENTION_DEFAULT)?),
        )
        .arg(
            Arg::new(ARG_YES)
                .long(ARG_YES)
                .action(ArgAction::SetTrue)
                .help(say(CLI_ARG_RETENTION_YES)?),
        );
    project_and_json(command, say)
}

/// The request of `retention` from its arguments.
pub(crate) fn retention_action(matches: &ArgMatches) -> RetentionQuery {
    let change = if matches.get_flag(ARG_RETENTION_DEFAULT) {
        Some(RetentionChange::Default)
    } else {
        matches
            .get_one::<u32>(ARG_RETENTION_SET)
            .map(|count| RetentionChange::Count(*count))
    };
    RetentionQuery {
        target: target(matches),
        change,
        confirmed: matches.get_flag(ARG_YES),
    }
}

impl RetentionQuery {
    /// Project and output.
    #[must_use]
    pub const fn target(&self) -> &QueryTarget {
        &self.target
    }
}

/// `retention`: the number and where it comes from, then what was saved or what needs `--yes`.
pub(crate) fn retention_lines(
    speak: &Speaker<'_>,
    answer: &Value,
) -> Result<Vec<String>, I18nError> {
    let own = answer
        .get(key::OWN)
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let source = speak.say(
        if own {
            CLI_RETENTION_OWN
        } else {
            CLI_RETENTION_DEFAULT
        },
        &[],
    )?;
    let mut lines = vec![speak.say(
        CLI_RETENTION_LINE,
        &[
            (arg::COUNT, count(answer, key::COUNT)),
            (arg::SOURCE, text(source)),
            (arg::KEPT, count(answer, key::KEPT)),
            (arg::MAX, count(answer, key::MAX)),
        ],
    )?];
    lines.extend(outcome_line(speak, answer)?);
    Ok(lines)
}

/// What came of a change: saved, or the sentence that asks for `--yes`; nothing for a mere look.
fn outcome_line(speak: &Speaker<'_>, answer: &Value) -> Result<Option<String>, I18nError> {
    let flag = answer.get(key::SAVED).and_then(Value::as_bool);
    let deleted = answer.get(key::DELETED_SCANS).and_then(Value::as_u64);
    let shown = [(arg::DELETED, count(answer, key::DELETED_SCANS))];
    let message = match (flag.unwrap_or(false), deleted.unwrap_or(0) > 0) {
        (true, true) => CLI_RETENTION_SAVED,
        (true, false) => CLI_RETENTION_SAVED_NONE,
        (false, true) => CLI_RETENTION_CONFIRM,
        (false, false) => return Ok(None),
    };
    speak.say(message, &shown).map(Some)
}
