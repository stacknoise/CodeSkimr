//! A release is a snapshot with a name that is kept and protected (ADR 0290).

use crate::consts::{MAX_RELEASE_NAME_CHARS, MAX_RELEASE_NOTE_CHARS};
use crate::vocabulary::display_as;
use crate::{ModelError, Snapshot};

/// The trimmed text if it is not empty, has no control character and at most `max` characters.
pub(crate) fn one_line(value: &str, max: usize) -> Result<String, ModelError> {
    let text = value.trim();
    if text.is_empty() {
        Err(ModelError::EmptyText)
    } else if text.chars().any(char::is_control) {
        Err(ModelError::ControlCharacter)
    } else if text.chars().count() > max {
        Err(ModelError::TooLong)
    } else {
        Ok(text.to_owned())
    }
}

/// The name of a release, for example `v2.3.0`: trimmed, not empty, one line and at most
/// [`MAX_RELEASE_NAME_CHARS`] characters. Names are compared as written.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReleaseName(String);

impl ReleaseName {
    /// Creates the name from user input.
    ///
    /// # Errors
    ///
    /// [`ModelError::EmptyText`] if it is empty or only whitespace,
    /// [`ModelError::ControlCharacter`] if it holds a control character (also a line break) and
    /// [`ModelError::TooLong`] if it has more than [`MAX_RELEASE_NAME_CHARS`] characters.
    pub fn new(value: impl AsRef<str>) -> Result<Self, ModelError> {
        one_line(value.as_ref(), MAX_RELEASE_NAME_CHARS).map(Self)
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

display_as!(ReleaseName, value => value.0.as_str());

/// The note of a release: one line of at most [`MAX_RELEASE_NOTE_CHARS`] characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseNote(String);

impl ReleaseNote {
    /// Creates the note from user input.
    ///
    /// # Errors
    ///
    /// [`ModelError::EmptyText`] if it is empty or only whitespace,
    /// [`ModelError::ControlCharacter`] if it holds a control character and
    /// [`ModelError::TooLong`] if it has more than [`MAX_RELEASE_NOTE_CHARS`] characters.
    pub fn new(value: impl AsRef<str>) -> Result<Self, ModelError> {
        one_line(value.as_ref(), MAX_RELEASE_NOTE_CHARS).map(Self)
    }

    /// The note.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

display_as!(ReleaseNote, value => value.0.as_str());

/// A snapshot that has a name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    /// The snapshot, with its commit, time, mode and totals.
    pub snapshot: Snapshot,
    /// Its name, unique within the project.
    pub name: ReleaseName,
    /// Its note, if it has one.
    pub note: Option<ReleaseNote>,
}
