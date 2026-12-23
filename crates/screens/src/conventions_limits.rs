//! Pure parts of the table "Rules and limits" (ADR 0134, ADR 0246): counting the findings that a
//! limit leaves, and the changes of the lists of allowed numbers and texts.

use codeskimr_application::config::{Config, ConventionChange, ConventionValue, Conventions};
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

/// The lists of allowed numbers and texts as in effect, next to the standard ones (ADR 0246).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct AllowedOut {
    /// The numbers `CHK-101` allows.
    pub allowed_numbers: Vec<String>,
    /// The texts `CHK-101` allows.
    pub allowed_strings: Vec<String>,
    /// The standard numbers, which a project list replaces.
    pub default_allowed_numbers: Vec<String>,
    /// The standard texts, which a project list replaces.
    pub default_allowed_strings: Vec<String>,
}

impl AllowedOut {
    /// The lists of `effective` next to those of `default`.
    #[must_use]
    pub fn of(effective: &Conventions, default: &Conventions) -> Self {
        Self {
            allowed_numbers: effective.allowed_numbers.clone(),
            allowed_strings: effective.allowed_strings.clone(),
            default_allowed_numbers: default.allowed_numbers.clone(),
            default_allowed_strings: default.allowed_strings.clone(),
        }
    }
}

/// The changes of the lists of allowed numbers and texts that a change of the literal rule asks
/// for; a list that is left out stays. A list replaces the standard one (ADR 0246), so an empty
/// list is written as it is, and a list equal to the standard one takes its key out. Empty
/// numbers and repeats are dropped; the empty text is a valid entry of the texts.
///
/// # Errors
/// `CFG-101` for a list that is too long or an entry that is too long.
pub fn allowed_changes(
    numbers: &Option<Vec<String>>,
    strings: &Option<Vec<String>>,
) -> Result<Vec<ConventionChange>, CodedError> {
    let defaults = Config::resolve(&[])
        .map_err(CodedError::caused_by)?
        .conventions;
    let mut changes = Vec::new();
    for (key, list, standard, keeps_empty) in [
        (
            ALLOWED_NUMBERS_KEY,
            numbers,
            defaults.allowed_numbers,
            false,
        ),
        (ALLOWED_STRINGS_KEY, strings, defaults.allowed_strings, true),
    ] {
        if let Some(list) = list {
            changes.push(list_change(key, list, standard, keeps_empty)?);
        }
    }
    Ok(changes)
}

/// The change of one list: its entries sorted and without repeats, or the removal of the key if
/// they equal the `standard` list.
fn list_change(
    key: &str,
    list: &[String],
    mut standard: Vec<String>,
    keeps_empty: bool,
) -> Result<ConventionChange, CodedError> {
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
    standard.sort();
    Ok(ConventionChange {
        key: key.to_owned(),
        value: (kept != standard).then_some(ConventionValue::List(kept)),
    })
}
