//! The text of the command `patterns` (ADR 0152), made from the same JSON answer as `--json`.

use codeskimr_codes::i18n::{
    CLI_PATTERNS_HEAD, CLI_PATTERNS_LINE, CLI_PATTERNS_NONE, CLI_PATTERNS_NOT_JUDGED,
    CLI_PATTERNS_TRUNCATED,
};
use codeskimr_i18n::{FluentValue, I18nError};
use serde_json::Value;

use crate::consts::key;
use crate::consts::patterns::{
    ARG_CERTAINTY, ARG_NAME, ARG_PATH, ARG_PATTERN, ARG_ROLE, CERTAINTY, COUNT, JOIN, LANGUAGES,
    LEFT_OUT, NOT_JUDGED, PATTERN, PLACES, ROLE,
};
use crate::speech::{Speaker, count, entries, field, text};

fn place_line(speak: &Speaker<'_>, place: &Value) -> Result<String, I18nError> {
    speak.say(
        CLI_PATTERNS_LINE,
        &[
            (ARG_PATTERN, text(field(place, PATTERN))),
            (ARG_ROLE, text(field(place, ROLE))),
            (ARG_NAME, text(field(place, key::QUALIFIED_NAME))),
            (ARG_PATH, text(field(place, key::PATH))),
            (ARG_CERTAINTY, text(field(place, CERTAINTY))),
        ],
    )
}

/// The notes below the list: how many places the search itself left out and which languages it
/// does not judge.
fn notes(speak: &Speaker<'_>, answer: &Value) -> Result<Vec<String>, I18nError> {
    let mut lines = Vec::new();
    if answer
        .get(LEFT_OUT)
        .and_then(Value::as_u64)
        .unwrap_or_default()
        > 0
    {
        lines.push(speak.say(CLI_PATTERNS_TRUNCATED, &[(COUNT, count(answer, LEFT_OUT))])?);
    }
    let languages: Vec<&str> = entries(answer, NOT_JUDGED)
        .iter()
        .filter_map(Value::as_str)
        .collect();
    if !languages.is_empty() {
        lines.push(speak.say(
            CLI_PATTERNS_NOT_JUDGED,
            &[(LANGUAGES, FluentValue::from(languages.join(JOIN)))],
        )?);
    }
    Ok(lines)
}

/// `patterns`: the places of the design patterns, then what the search could not judge.
pub(crate) fn patterns_lines(
    speak: &Speaker<'_>,
    answer: &Value,
) -> Result<Vec<String>, I18nError> {
    let places = entries(answer, PLACES);
    let mut lines = if places.is_empty() {
        vec![speak.say(CLI_PATTERNS_NONE, &[])?]
    } else {
        let mut head = vec![speak.say(CLI_PATTERNS_HEAD, &[(COUNT, count(answer, key::TOTAL))])?];
        for place in places {
            head.push(place_line(speak, place)?);
        }
        head
    };
    lines.extend(notes(speak, answer)?);
    Ok(lines)
}
