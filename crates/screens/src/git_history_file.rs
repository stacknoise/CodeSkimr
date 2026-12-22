//! The command `git_history.file`: the commits that changed one file (ADR 0263, package 3).
//!
//! Who wrote a commit is decided in one place, [`StoredAuthor::shown`]: the user interface shows
//! what the project chose, every other caller gets the pseudonym unless the project allowed names
//! in exports. The answer says that its lines are those of the file after the commit.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::registry::{Command, CommandDescriptor, Request, UiProof};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{GitHistorySettings, Permission, ProjectId, StoredFileCommit};
use serde::{Deserialize, Serialize};

use crate::consts::{
    GIT_FILE_LIMIT_MAX, GIT_FILE_LIMIT_STANDARD, GIT_HISTORY_FILE, GIT_HISTORY_FILE_DESCRIPTION,
    GIT_HISTORY_FILE_TITLE, GIT_PATH_MAX_CHARS,
};
use crate::diff_descriptor;
use crate::ports::GitHistoryPorts;

/// The input of `git_history.file`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GitFileInput {
    /// Id of the project.
    pub project: u64,
    /// The path of the file in the repository, with `/`.
    pub path: String,
    /// The most commits to answer; left out, it is the standard, and it is cut to the maximum.
    #[serde(default)]
    pub limit: Option<u32>,
}

/// A run of changed lines of the file, counted from one, both ends included.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct GitFileLines {
    /// The first line.
    pub first: u32,
    /// The last line.
    pub last: u32,
}

/// One commit that changed the file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GitFileCommit {
    /// The hash of the commit.
    pub commit: String,
    /// When it was committed, in seconds since the Unix epoch.
    pub committed: i64,
    /// The first line of its message.
    pub subject: String,
    /// Who wrote it, as far as the caller may see it; `null` if the project shows no author.
    pub author: Option<String>,
    /// Lines added in this file.
    pub added: u32,
    /// Lines removed from this file.
    pub removed: u32,
    /// The changed lines of the file after the commit; empty where they are not known (a binary
    /// or a big file).
    pub lines: Vec<GitFileLines>,
    /// The ticket numbers in the subject.
    pub tickets: Vec<String>,
}

/// The answer of `git_history.file`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GitFileAnswer {
    /// Whether the project reads its Git history; `false` means that `commits` is empty because
    /// nothing is read, not because the file never changed.
    pub enabled: bool,
    /// The commits, newest first.
    pub commits: Vec<GitFileCommit>,
}

fn commit_of(found: StoredFileCommit, settings: &GitHistorySettings, in_ui: bool) -> GitFileCommit {
    GitFileCommit {
        author: found.author.shown(settings, in_ui),
        commit: found.hash.as_str().to_owned(),
        committed: found.committed,
        subject: found.subject,
        added: found.added,
        removed: found.removed,
        lines: found
            .ranges
            .iter()
            .map(|range| GitFileLines {
                first: range.start,
                last: range.end,
            })
            .collect(),
        tickets: found.tickets,
    }
}

/// Whether `path` can be a path of the repository: not empty, not too long, no control character.
fn is_valid_path(path: &str) -> bool {
    !path.is_empty()
        && path.chars().count() <= GIT_PATH_MAX_CHARS
        && !path.chars().any(char::is_control)
}

/// Lists the commits that changed one file.
pub struct GitHistoryFile {
    pub(super) ports: Arc<GitHistoryPorts>,
}

impl Command for GitHistoryFile {
    type Input = GitFileInput;
    type Output = GitFileAnswer;

    /// Without the proof of the UI the caller is an agent and gets no name unless the project
    /// allowed names in exports.
    const UI_PROOF: UiProof = UiProof::Optional;

    const DESCRIPTOR: CommandDescriptor = diff_descriptor(
        GIT_HISTORY_FILE,
        GIT_HISTORY_FILE_TITLE,
        GIT_HISTORY_FILE_DESCRIPTION,
    );

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project, `PRJ-117` for a
    /// path that cannot be one.
    fn execute(&self, request: Request<'_, Self>) -> Result<GitFileAnswer, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let project = ProjectId::new(request.input.project);
        self.ports.projects.project(project)?;
        if !is_valid_path(&request.input.path) {
            return Err(CodedError::new(ErrorCode::GitHistoryPathInvalid));
        }
        let store = self.ports.store.as_ref();
        let settings = store.git_settings(project)?;
        if !settings.enabled {
            return Ok(GitFileAnswer {
                enabled: false,
                commits: Vec::new(),
            });
        }
        let limit = request
            .input
            .limit
            .unwrap_or(GIT_FILE_LIMIT_STANDARD)
            .clamp(1, GIT_FILE_LIMIT_MAX);
        let found = store.git_file_commits(project, &request.input.path, limit)?;
        let in_ui = request.ui_proven;
        Ok(GitFileAnswer {
            enabled: true,
            commits: found
                .into_iter()
                .map(|commit| commit_of(commit, &settings, in_ui))
                .collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use codeskimr_domain::{AuthorDisplay, ChangedLines, CommitHash, StoredAuthor};

    fn stored() -> StoredFileCommit {
        StoredFileCommit {
            hash: CommitHash::new("a".repeat(40)).unwrap(),
            committed: 5,
            subject: "fix #1".to_owned(),
            author: StoredAuthor {
                pseudonym: "P-00000001".to_owned(),
                name: Some("Grace Canary".to_owned()),
            },
            added: 2,
            removed: 1,
            ranges: vec![ChangedLines::new(3, 4).unwrap()],
            tickets: vec!["#1".to_owned()],
        }
    }

    #[test]
    fn the_screen_gets_the_name_and_an_agent_the_pseudonym() {
        let settings = GitHistorySettings {
            display: AuthorDisplay::Name,
            ..GitHistorySettings::default()
        };
        let in_ui = commit_of(stored(), &settings, true);
        let agent = commit_of(stored(), &settings, false);
        assert_eq!(in_ui.author.as_deref(), Some("Grace Canary"));
        assert_eq!(agent.author.as_deref(), Some("P-00000001"));
        assert_eq!(agent.lines, [GitFileLines { first: 3, last: 4 }]);
        assert!(!format!("{agent:?}").contains("Grace"));
    }

    #[test]
    fn a_path_must_be_text_of_a_sensible_length() {
        assert!(is_valid_path("src/a.rs"));
        assert!(!is_valid_path(""));
        assert!(!is_valid_path("a\u{0}b"));
        assert!(!is_valid_path(&"a".repeat(GIT_PATH_MAX_CHARS + 1)));
    }
}
