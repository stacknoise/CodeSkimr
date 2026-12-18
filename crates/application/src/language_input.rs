//! The language that a command is cut to, as its input names it.

use codeskimr_domain::LanguageId;

use crate::error::CodedError;

/// The language an input names (the id of a language pack); `None` for all languages.
///
/// # Errors
/// The coded failure of an id that is not valid (an empty text).
pub fn language_of(language: Option<&str>) -> Result<Option<LanguageId>, CodedError> {
    language
        .map(LanguageId::new)
        .transpose()
        .map_err(CodedError::caused_by)
}
