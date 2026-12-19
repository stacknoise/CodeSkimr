//! The language that a command is cut to, as its input names it.

use std::collections::BTreeSet;

use codeskimr_domain::{LanguageId, ProjectId};

use crate::error::CodedError;
use crate::ports::CodeIndex;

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

/// The paths of the files of `language` in the newest snapshot of a project; `None` for all
/// languages. A project without a scan has no file.
///
/// # Errors
/// A coded failure of the `STO` group.
pub fn language_paths(
    index: &dyn CodeIndex,
    project: ProjectId,
    language: Option<&LanguageId>,
) -> Result<Option<BTreeSet<String>>, CodedError> {
    let Some(language) = language else {
        return Ok(None);
    };
    match index.latest_snapshot(project)? {
        Some(snapshot) => index.language_files(snapshot.id, language).map(Some),
        None => Ok(Some(BTreeSet::new())),
    }
}
