//! The name of a base that a base scan reads from the history of a clone (ADR 0305).
//!
//! The name comes from a person or a client and goes into a reference lookup. It is checked here,
//! before anything else happens: a name is a tag, a branch or the hash of a commit, never a path,
//! an option or a revision expression.

use codeskimr_codes::ErrorCode;

use super::BaseKind;
use crate::consts::{
    BASE_COMMIT_MAX_CHARS, BASE_COMMIT_MIN_CHARS, BASE_NAME_DOT, BASE_NAME_FORBIDDEN_CHARS,
    BASE_NAME_FORBIDDEN_PARTS, BASE_NAME_LOCK_SUFFIX, BASE_NAME_MAX_CHARS, BASE_NAME_OPTION_START,
    BASE_NAME_SEPARATOR,
};
use crate::error::CodedError;

/// A tag, a branch or a commit to scan as the base of a comparison, checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaseRequest {
    kind: BaseKind,
    name: String,
}

impl BaseRequest {
    /// Checks `name` as a name of `kind`: a tag or a branch follows the rules of a Git reference
    /// name (no leading `-`, no space, no `..`, no control character, no revision syntax), a
    /// commit is 7 to 40 hexadecimal characters. A release is stored already and is never
    /// scanned here.
    ///
    /// # Errors
    /// `API-101` for a name that breaks a rule or a kind that cannot be scanned.
    pub fn parse(kind: BaseKind, name: &str) -> Result<Self, CodedError> {
        let valid = match kind {
            BaseKind::Tag | BaseKind::Branch => is_ref_name(name),
            BaseKind::Commit => is_commit_start(name),
            BaseKind::Release => false,
        };
        if valid {
            Ok(Self {
                kind,
                name: name.to_owned(),
            })
        } else {
            Err(CodedError::new(ErrorCode::RequestInvalid))
        }
    }

    /// What the name names.
    #[must_use]
    pub const fn kind(&self) -> BaseKind {
        self.kind
    }

    /// The checked name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}

fn is_commit_start(name: &str) -> bool {
    (BASE_COMMIT_MIN_CHARS..=BASE_COMMIT_MAX_CHARS).contains(&name.len())
        && name.chars().all(|c| c.is_ascii_hexdigit())
}

fn is_ref_name(name: &str) -> bool {
    !name.is_empty()
        && name.chars().count() <= BASE_NAME_MAX_CHARS
        && !name.starts_with(BASE_NAME_OPTION_START)
        && !name.starts_with(BASE_NAME_SEPARATOR)
        && !name.ends_with(BASE_NAME_SEPARATOR)
        && !name.ends_with(BASE_NAME_DOT)
        && !BASE_NAME_FORBIDDEN_PARTS
            .iter()
            .any(|part| name.contains(part))
        && !name
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || BASE_NAME_FORBIDDEN_CHARS.contains(&c))
        && name.split(BASE_NAME_SEPARATOR).all(is_ref_part)
}

/// A part between two slashes: not empty, not hidden, not a lock file.
fn is_ref_part(part: &str) -> bool {
    !part.is_empty()
        && !part.starts_with(BASE_NAME_DOT)
        && !part.to_ascii_lowercase().ends_with(BASE_NAME_LOCK_SUFFIX)
}

#[cfg(test)]
mod tests;
