//! A stored commit as a query shows it, and how its author may be shown (ADR 0263, package 3).
//!
//! The store hands over the pseudonym and, where it still holds one, the name. What a caller sees
//! of them is decided here, in one place: the user interface shows what the project chose, every
//! other channel shows the pseudonym unless the project allowed names in exports (point 8).

use crate::consts::{
    AUTHOR_NO_INITIALS, INITIALS_MAX_CHARS, STORED_AUTHOR_DEBUG_NAME, STORED_AUTHOR_DEBUG_PSEUDONYM,
};
use crate::git_changes::ChangedLines;
use crate::git_history::{AuthorDisplay, GitHistorySettings};
use crate::snapshot::CommitHash;

/// The author of a stored commit: the pseudonym always, the name only while it is stored.
#[derive(Clone, PartialEq, Eq)]
pub struct StoredAuthor {
    /// The pseudonym, `P-` and eight hex digits.
    pub pseudonym: String,
    /// The name, if the project stores names.
    pub name: Option<String>,
}

impl std::fmt::Debug for StoredAuthor {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct(STORED_AUTHOR_DEBUG_NAME)
            .field(STORED_AUTHOR_DEBUG_PSEUDONYM, &self.pseudonym)
            .finish_non_exhaustive()
    }
}

impl StoredAuthor {
    /// The text that a caller may see. `in_ui` is true only for a call that carries the proof of
    /// the user interface. Never more than the pseudonym leaves the UI unless the project allowed
    /// names in exports; a missing name falls back to the pseudonym. A project that shows no
    /// authors shows none in any channel.
    #[must_use]
    pub fn shown(&self, settings: &GitHistorySettings, in_ui: bool) -> Option<String> {
        let allowed = in_ui || (settings.names_in_exports && settings.display.keeps_names());
        let display = if allowed || settings.display == AuthorDisplay::Off {
            settings.display
        } else {
            AuthorDisplay::Pseudonym
        };
        match (display, self.name.as_deref()) {
            (AuthorDisplay::Off, _) => None,
            (AuthorDisplay::Name, Some(name)) => Some(name.to_owned()),
            (AuthorDisplay::Initials, Some(name)) => Some(initials(name)),
            _ => Some(self.pseudonym.clone()),
        }
    }
}

/// The first letters of the words of a name, at most [`INITIALS_MAX_CHARS`] of them; the
/// pseudonym-free placeholder [`AUTHOR_NO_INITIALS`] if the name has no letter.
fn initials(name: &str) -> String {
    let letters: String = name
        .split_whitespace()
        .filter_map(|word| word.chars().next())
        .filter(|letter| letter.is_alphabetic())
        .flat_map(char::to_uppercase)
        .take(INITIALS_MAX_CHARS)
        .collect();
    if letters.is_empty() {
        AUTHOR_NO_INITIALS.to_owned()
    } else {
        letters
    }
}

/// A stored commit that changed one file, with the lines it changed there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredFileCommit {
    /// The commit.
    pub hash: CommitHash,
    /// When it was committed, in seconds since the Unix epoch.
    pub committed: i64,
    /// The first line of its message, masked when it was read.
    pub subject: String,
    /// Who wrote it.
    pub author: StoredAuthor,
    /// Lines added in the file.
    pub added: u32,
    /// Lines removed from the file.
    pub removed: u32,
    /// The changed lines of the file after the commit; empty where they are not known.
    pub ranges: Vec<ChangedLines>,
    /// The ticket numbers in the subject.
    pub tickets: Vec<String>,
}

/// A ticket number that stands in the subject of stored commits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredTicket {
    /// The ticket as written in the subject, for example `#412` or `ABC-7`.
    pub ticket: String,
    /// How many stored commits name it.
    pub commits: u64,
    /// When the newest of them was committed, in seconds since the Unix epoch.
    pub last: i64,
    /// How many different files those commits changed.
    pub files: u64,
    /// How many different people wrote them; only the number, never who.
    pub authors: u64,
    /// The subject of the oldest of them, which is what the ticket is called here.
    pub title: String,
}

/// One file a commit changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredChange {
    /// The path of the file.
    pub path: String,
    /// Lines added.
    pub added: u32,
    /// Lines removed.
    pub removed: u32,
}

/// The lines one commit of a ticket changed in one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredTicketRanges {
    /// The path of the file.
    pub path: String,
    /// The commit.
    pub commit: CommitHash,
    /// The changed lines of the file after the commit; never empty.
    pub ranges: Vec<ChangedLines>,
}

/// A stored commit with the files it changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredCommit {
    /// The commit.
    pub hash: CommitHash,
    /// When it was committed, in seconds since the Unix epoch.
    pub committed: i64,
    /// The first line of its message, masked when it was read.
    pub subject: String,
    /// Who wrote it.
    pub author: StoredAuthor,
    /// The ticket numbers in the subject.
    pub tickets: Vec<String>,
    /// The files it changed; empty for a merge or a commit over the file limit.
    pub changes: Vec<StoredChange>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn author() -> StoredAuthor {
        StoredAuthor {
            pseudonym: "P-1a2b3c4d".to_owned(),
            name: Some("Ada Byron Lovelace Extra".to_owned()),
        }
    }

    fn settings(display: AuthorDisplay, names_in_exports: bool) -> GitHistorySettings {
        GitHistorySettings {
            display,
            names_in_exports,
            ..GitHistorySettings::default()
        }
    }

    #[test]
    fn the_ui_shows_what_the_project_chose() {
        let shown = |display| author().shown(&settings(display, false), true);
        assert_eq!(
            shown(AuthorDisplay::Name).as_deref(),
            Some("Ada Byron Lovelace Extra")
        );
        assert_eq!(shown(AuthorDisplay::Initials).as_deref(), Some("ABL"));
        assert_eq!(
            shown(AuthorDisplay::Pseudonym).as_deref(),
            Some("P-1a2b3c4d")
        );
        assert_eq!(shown(AuthorDisplay::Off), None);
    }

    #[test]
    fn every_other_channel_shows_the_pseudonym_unless_names_are_allowed() {
        let other = |names| author().shown(&settings(AuthorDisplay::Name, names), false);
        assert_eq!(other(false).as_deref(), Some("P-1a2b3c4d"));
        assert_eq!(other(true).as_deref(), Some("Ada Byron Lovelace Extra"));
        let off = author().shown(&settings(AuthorDisplay::Off, true), false);
        assert_eq!(
            off, None,
            "a project that shows no author shows none anywhere"
        );
    }

    #[test]
    fn a_missing_name_falls_back_to_the_pseudonym() {
        let nameless = StoredAuthor {
            name: None,
            ..author()
        };
        let shown = nameless.shown(&settings(AuthorDisplay::Name, false), true);
        assert_eq!(shown.as_deref(), Some("P-1a2b3c4d"));
    }

    #[test]
    fn the_debug_text_shows_no_name() {
        assert!(!format!("{:?}", author()).contains("Ada"));
    }
}
