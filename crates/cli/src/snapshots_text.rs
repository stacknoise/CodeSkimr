//! The text of the command `snapshots` (ADR 0155), made from the same JSON answer as `--json`.

use codeskimr_codes::i18n::{
    COMPARE_SNAPSHOTS_HEAD, COMPARE_SNAPSHOTS_LANGUAGE, COMPARE_SNAPSHOTS_LANGUAGES,
    COMPARE_SNAPSHOTS_LINE, COMPARE_SNAPSHOTS_NONE,
};
use codeskimr_i18n::{FluentValue, I18nError};
use serde_json::Value;

use crate::change_text::{created, number_or_unknown, steps_line};
use crate::consts::LIST_INDENT;
use crate::consts::change::{REASON_SEPARATOR, field_name, name};
use crate::speech::{Speaker, count, entries, field, text};

fn snapshot_line(speak: &Speaker<'_>, snapshot: &Value) -> Result<String, I18nError> {
    speak.say(
        COMPARE_SNAPSHOTS_LINE,
        &[
            (name::SNAPSHOT, count(snapshot, field_name::SNAPSHOT)),
            (name::CREATED, text(created(snapshot))),
            (name::MODE, text(field(snapshot, field_name::MODE))),
            (name::FILES, count(snapshot, field_name::FILES)),
            (name::SYMBOLS, count(snapshot, field_name::SYMBOLS)),
            (
                name::CHANGED,
                text(number_or_unknown(
                    speak,
                    snapshot,
                    field_name::FILES_CHANGED,
                )?),
            ),
            (name::CONFIRMED, count(snapshot, field_name::CONFIRMED)),
            (name::COMMIT, text(field(snapshot, field_name::COMMIT))),
            (name::BRANCH, text(field(snapshot, field_name::BRANCH))),
            (name::TAG, text(field(snapshot, field_name::TAG))),
        ],
    )
}

/// The languages of a snapshot as one line; `None` for a snapshot without files.
fn languages_line(speak: &Speaker<'_>, snapshot: &Value) -> Result<Option<String>, I18nError> {
    let shares = entries(snapshot, field_name::LANGUAGES);
    if shares.is_empty() {
        return Ok(None);
    }
    let parts = shares
        .iter()
        .map(|share| {
            speak.say(
                COMPARE_SNAPSHOTS_LANGUAGE,
                &[
                    (name::LANGUAGE, text(field(share, field_name::LANGUAGE))),
                    (name::FILES, count(share, field_name::FILES)),
                    (name::LOC, count(share, field_name::LOC)),
                ],
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    let joined = parts.join(REASON_SEPARATOR);
    speak
        .say(
            COMPARE_SNAPSHOTS_LANGUAGES,
            &[(name::LANGUAGES, text(joined))],
        )
        .map(Some)
}

/// `snapshots`: the kept snapshots, newest first, each with its languages and the time per step.
pub(crate) fn snapshots_lines(
    speak: &Speaker<'_>,
    answer: &Value,
) -> Result<Vec<String>, I18nError> {
    let snapshots = entries(answer, field_name::SNAPSHOTS);
    if snapshots.is_empty() {
        return Ok(vec![speak.say(COMPARE_SNAPSHOTS_NONE, &[])?]);
    }
    let head = [(name::COUNT, FluentValue::from(snapshots.len()))];
    let mut lines = vec![speak.say(COMPARE_SNAPSHOTS_HEAD, &head)?];
    for snapshot in snapshots {
        lines.push([LIST_INDENT, snapshot_line(speak, snapshot)?.as_str()].concat());
        let details = [
            languages_line(speak, snapshot)?,
            steps_line(speak, snapshot)?,
        ];
        for detail in details.into_iter().flatten() {
            lines.push([LIST_INDENT, LIST_INDENT, detail.as_str()].concat());
        }
    }
    Ok(lines)
}
