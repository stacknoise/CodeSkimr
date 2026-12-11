//! The text of the command `coupling` (ADR 0220), made from the same JSON answer as `--json`.

use codeskimr_codes::i18n::{
    CLI_COUPLING_HEAD, CLI_COUPLING_HIDDEN, CLI_COUPLING_IN_CODE, CLI_COUPLING_LINE,
    CLI_COUPLING_NONE, CLI_COUPLING_SCANS,
};
use codeskimr_i18n::{FluentValue, I18nError};
use serde_json::Value;

use crate::consts::coupling::{
    ARG_A, ARG_B, ARG_COUNT, ARG_COUPLING, ARG_KIND, ARG_SCANS, ARG_SHARED, ARG_SKIPPED, COUPLING,
    FILE_A, FILE_B, HIDDEN, PAIRS, SCANS, SHARED, SKIPPED,
};
use crate::consts::key;
use crate::speech::{Speaker, count, entries, field, text};

fn pair_line(speak: &Speaker<'_>, pair: &Value) -> Result<String, I18nError> {
    let hidden = pair
        .get(HIDDEN)
        .and_then(Value::as_bool)
        .unwrap_or_default();
    let kind = speak.say(
        if hidden {
            CLI_COUPLING_HIDDEN
        } else {
            CLI_COUPLING_IN_CODE
        },
        &[],
    )?;
    speak.say(
        CLI_COUPLING_LINE,
        &[
            (ARG_A, text(field(pair, FILE_A))),
            (ARG_B, text(field(pair, FILE_B))),
            (ARG_SHARED, count(pair, SHARED)),
            (ARG_COUPLING, count(pair, COUPLING)),
            (ARG_KIND, FluentValue::from(kind)),
        ],
    )
}

/// `coupling`: the pairs of files that changed in the same scans, then how many scans were read.
pub(crate) fn coupling_lines(
    speak: &Speaker<'_>,
    answer: &Value,
) -> Result<Vec<String>, I18nError> {
    let pairs = entries(answer, PAIRS);
    let mut lines = if pairs.is_empty() {
        vec![speak.say(CLI_COUPLING_NONE, &[])?]
    } else {
        let mut head =
            vec![speak.say(CLI_COUPLING_HEAD, &[(ARG_COUNT, count(answer, key::TOTAL))])?];
        for pair in pairs {
            head.push(pair_line(speak, pair)?);
        }
        head
    };
    lines.push(speak.say(
        CLI_COUPLING_SCANS,
        &[
            (ARG_SCANS, count(answer, SCANS)),
            (ARG_SKIPPED, count(answer, SKIPPED)),
        ],
    )?);
    Ok(lines)
}
