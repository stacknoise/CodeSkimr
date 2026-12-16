//! Pure parts of the table "Rules and limits" (ADR 0134, ADR 0246): counting the findings that a
//! limit leaves, and the changes of the lists of allowed numbers and texts.

use codeskimr_application::config::{ConventionChange, ConventionValue};
use codeskimr_application::conventions::{Detail, Finding};
use codeskimr_application::error::CodedError;
use codeskimr_codes::ErrorCode;

/// Key of the list of allowed numbers in the table `conventions` (ADR 0246).
const NUMBERS_KEY: &str = "allowed_numbers";
/// Key of the list of allowed texts in the table `conventions` (ADR 0246).
const STRINGS_KEY: &str = "allowed_strings";
/// Most entries one list of allowed numbers or texts holds. Fixed limit (ADR 0221): bounds what one write call may carry.
const MAX_ALLOWED: usize = 200;
/// Most characters one entry of those lists has. Fixed limit (ADR 0221): bounds what one write call may carry.
const MAX_ALLOWED_CHARS: usize = 200;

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

/// The changes of the lists of allowed numbers and texts that a change of the literal rule asks
/// for; a list that is left out stays, an empty one takes its key out and empty entries and
/// repeats are dropped.
///
/// # Errors
/// `CFG-101` for a list that is too long or an entry that is too long.
pub fn allowed_changes(
    numbers: &Option<Vec<String>>,
    strings: &Option<Vec<String>>,
) -> Result<Vec<ConventionChange>, CodedError> {
    let mut changes = Vec::new();
    for (key, list) in [(NUMBERS_KEY, numbers), (STRINGS_KEY, strings)] {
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
            .filter(|entry| !entry.is_empty())
            .cloned()
            .collect();
        kept.sort();
        kept.dedup();
        changes.push(ConventionChange {
            key: key.to_owned(),
            value: (!kept.is_empty()).then_some(ConventionValue::List(kept)),
        });
    }
    Ok(changes)
}
