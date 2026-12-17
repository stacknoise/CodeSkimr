//! Pure parts of the table "Rules and limits" (ADR 0134, ADR 0246): counting the findings that a
//! limit leaves, and the changes of the lists of allowed numbers and texts.

use codeskimr_application::config::{ConventionChange, ConventionValue};
use codeskimr_application::conventions::{Detail, Finding};
use codeskimr_application::error::CodedError;
use codeskimr_codes::ErrorCode;

use crate::consts::{ALLOWED_NUMBERS_KEY, ALLOWED_STRINGS_KEY, MAX_ALLOWED, MAX_ALLOWED_CHARS};

/// The measure a finding of a limit rule is about, `None` for the other findings.
fn measure(finding: &Finding) -> Option<u32> {
    match finding.detail {
        Detail::TooLong { lines, .. } => Some(lines),
        Detail::Over { value, .. } => Some(value),
        Detail::Duplicate {
            similarity_percent, ..
        } => Some(similarity_percent),
        _ => None,
    }
}

/// How many findings of `code` a limit of `limit` leaves; a copy counts from the limit on, the
/// other measures above it.
pub fn count_at(findings: &[Finding], code: ErrorCode, limit: u32) -> usize {
    let duplicate = code == ErrorCode::DuplicateBlock;
    findings
        .iter()
        .filter(|finding| finding.code == code)
        .filter_map(measure)
        .filter(|value| {
            if duplicate {
                *value >= limit
            } else {
                *value > limit
            }
        })
        .count()
}

/// The standard lists of allowed numbers and texts, as `config/default.toml` has them.
pub struct AllowedDefaults<'a> {
    /// The standard numbers.
    pub numbers: &'a [String],
    /// The standard texts.
    pub strings: &'a [String],
}

/// The changes of the lists of allowed numbers and texts that a change of the literal rule asks
/// for; a list that is left out stays. A list replaces the standard one (ADR 0246), so an empty
/// list is written as it is, and a list equal to the standard one takes its key out. Empty
/// numbers and repeats are dropped; the empty text is a valid entry of the texts.
///
/// # Errors
/// `CFG-101` for a list that is too long or an entry that is too long.
pub fn allowed_changes(
    (numbers, strings): (&Option<Vec<String>>, &Option<Vec<String>>),
    defaults: &AllowedDefaults<'_>,
) -> Result<Vec<ConventionChange>, CodedError> {
    let mut changes = Vec::new();
    for (key, list, standard, keeps_empty) in [
        (ALLOWED_NUMBERS_KEY, numbers, defaults.numbers, false),
        (ALLOWED_STRINGS_KEY, strings, defaults.strings, true),
    ] {
        let Some(list) = list else { continue };
        let too_long = list.len() > MAX_ALLOWED
            || list
                .iter()
                .any(|entry| entry.chars().count() > MAX_ALLOWED_CHARS);
        if too_long {
            return Err(CodedError::new(ErrorCode::ConfigInvalidValue));
        }
        let mut kept: Vec<String> = list
            .iter()
            .filter(|entry| keeps_empty || !entry.is_empty())
            .cloned()
            .collect();
        kept.sort();
        kept.dedup();
        let mut standard = standard.to_vec();
        standard.sort();
        changes.push(ConventionChange {
            key: key.to_owned(),
            value: (kept != standard).then_some(ConventionValue::List(kept)),
        });
    }
    Ok(changes)
}
