//! The command `git_history.file`: the commits that changed one file (ADR 0263, package 3).
//!
//! Who wrote a commit is decided in one place, [`StoredAuthor::shown`]: the user interface shows
//! what the project chose, every other caller gets the pseudonym unless the project allowed names
//! in exports. The answer says that its lines are those of the file after the commit.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::ProjectRepository;
use codeskimr_application::registry::{Command, CommandDescriptor, Request, UiProof};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{GitHistorySettings, Permission, Principal, ProjectId, StoredFileCommit};
use serde::{Deserialize, Serialize};

use crate::consts::{
    GIT_FILE_LIMIT_MAX, GIT_FILE_LIMIT_STANDARD, GIT_HISTORY_FILE, GIT_HISTORY_FILE_DESCRIPTION,
    GIT_HISTORY_FILE_TITLE, GIT_PATH_MAX_CHARS, GIT_TICKET_MAX_CHARS,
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
    /// With `last_line`: only the commits that changed these lines of the file, which is how the
    /// history of one symbol is found (its first line in the newest scan).
    #[serde(default)]
    pub first_line: Option<u32>,
    /// With `first_line`: the last line of the symbol in the newest scan.
    #[serde(default)]
    pub last_line: Option<u32>,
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
    /// Whether the commits were chosen by the lines of a symbol. The lines of a commit are those
    /// of the file after it, the lines asked for are those of the newest scan, so lines that moved
    /// in between are matched wrongly: an approximation, and a commit whose lines are not known
    /// (a binary or a big file) is left out.
    pub approximate: bool,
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
pub(crate) fn is_valid_path(path: &str) -> bool {
    !path.is_empty()
        && path.chars().count() <= GIT_PATH_MAX_CHARS
        && !path.chars().any(char::is_control)
}

/// What every command of the Git history checks first: the right to read and that the project
/// exists.
///
/// # Errors
/// `AUTH-401` and `PRJ-201`.
pub(crate) fn readable_project(
    projects: &dyn ProjectRepository,
    principal: Principal,
    project: u64,
) -> Result<ProjectId, CodedError> {
    access::require(&principal, Permission::Read)?;
    let project = ProjectId::new(project);
    projects.project(project)?;
    Ok(project)
}

/// Whether `ticket` can be one: not empty, not too long, no control character and no blank.
pub(crate) fn is_valid_ticket(ticket: &str) -> bool {
    !ticket.is_empty()
        && ticket.chars().count() <= GIT_TICKET_MAX_CHARS
        && !ticket.chars().any(|c| c.is_control() || c.is_whitespace())
}

/// The project a caller may read, after the ticket was found to be one: `AUTH-401` without the
/// right to read, `PRJ-201` for an unknown project, `PRJ-118` for a ticket that cannot be one.
pub(crate) fn checked_ticket(
    ports: &GitHistoryPorts,
    principal: Principal,
    project: u64,
    ticket: &str,
) -> Result<ProjectId, CodedError> {
    let project = readable_project(ports.projects.as_ref(), principal, project)?;
    if is_valid_ticket(ticket) {
        Ok(project)
    } else {
        Err(CodedError::new(ErrorCode::GitHistoryTicketInvalid))
    }
}

/// What every command that reads the commits of a file checks first: the right to read, that the
/// project exists and that the path can be one.
///
/// # Errors
/// `AUTH-401`, `PRJ-201` and `PRJ-117`.
pub(crate) fn checked_file(
    projects: &dyn ProjectRepository,
    principal: Principal,
    project: u64,
    path: &str,
) -> Result<ProjectId, CodedError> {
    let project = readable_project(projects, principal, project)?;
    if !is_valid_path(path) {
        return Err(CodedError::new(ErrorCode::GitHistoryPathInvalid));
    }
    Ok(project)
}

impl GitHistoryPorts {
    /// [`checked_file`] over the projects of these ports.
    ///
    /// # Errors
    /// `AUTH-401`, `PRJ-201` and `PRJ-117`.
    pub(crate) fn checked_file(
        &self,
        principal: Principal,
        project: u64,
        path: &str,
    ) -> Result<ProjectId, CodedError> {
        checked_file(self.projects.as_ref(), principal, project, path)
    }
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
        let project = self.ports.checked_file(
            *request.principal,
            request.input.project,
            &request.input.path,
        )?;
        let store = self.ports.store.as_ref();
        let settings = store.git_settings(project)?;
        if !settings.enabled {
            return Ok(GitFileAnswer {
                enabled: false,
                approximate: false,
                commits: Vec::new(),
            });
        }
        let limit = limit_of(request.input.limit);
        let asked = lines_asked(&request.input);
        // With lines asked for, commits are taken before the choice by lines, so the limit counts
        // the commits that are chosen, not the ones of the whole file.
        let fetch = if asked.is_some() {
            GIT_FILE_LIMIT_MAX
        } else {
            limit
        };
        let found = store.git_file_commits(project, &request.input.path, fetch)?;
        let in_ui = request.ui_proven;
        Ok(GitFileAnswer {
            enabled: true,
            approximate: asked.is_some(),
            commits: choose(found, asked, limit)
                .into_iter()
                .map(|commit| commit_of(commit, &settings, in_ui))
                .collect(),
        })
    }
}

/// The limit of an answer: the standard if none is asked for, and never below one or above the
/// maximum.
pub(crate) fn limit_of(asked: Option<u32>) -> u32 {
    asked
        .unwrap_or(GIT_FILE_LIMIT_STANDARD)
        .clamp(1, GIT_FILE_LIMIT_MAX)
}

/// The lines asked for, if both ends are given and the first is not after the last.
fn lines_asked(input: &GitFileInput) -> Option<(u32, u32)> {
    let (first, last) = input.first_line.zip(input.last_line)?;
    (first >= 1 && last >= first).then_some((first, last))
}

/// The commits that changed the lines asked for (all of them if none are asked for), at most
/// `limit`. A commit whose lines are not known cannot be matched and is left out.
fn choose(
    found: Vec<StoredFileCommit>,
    asked: Option<(u32, u32)>,
    limit: u32,
) -> Vec<StoredFileCommit> {
    let wanted = usize::try_from(limit).unwrap_or(usize::MAX);
    found
        .into_iter()
        .filter(|commit| {
            asked.is_none_or(|(first, last)| {
                commit.ranges.iter().any(|range| range.touches(first, last))
            })
        })
        .take(wanted)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ticket_is_one_word_of_a_sensible_length() {
        assert!(is_valid_ticket("#412"));
        assert!(is_valid_ticket("ABC-7"));
        assert!(!is_valid_ticket(""));
        assert!(!is_valid_ticket("ABC 7"));
        assert!(!is_valid_ticket("a\u{0}b"));
        assert!(!is_valid_ticket(&"A".repeat(GIT_TICKET_MAX_CHARS + 1)));
    }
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

    fn changing(first: u32, last: u32) -> StoredFileCommit {
        StoredFileCommit {
            ranges: vec![ChangedLines::new(first, last).unwrap()],
            ..stored()
        }
    }

    #[test]
    fn the_lines_of_a_symbol_choose_the_commits_that_touched_them() {
        let all = vec![
            changing(1, 5),
            changing(10, 12),
            changing(5, 10),
            StoredFileCommit {
                ranges: Vec::new(),
                ..stored()
            },
        ];
        let kept = choose(all.clone(), Some((6, 9)), 10);
        let spans: Vec<_> = kept.iter().map(|c| c.ranges[0].start).collect();
        assert_eq!(spans, [5], "a commit without known lines is left out");
        assert_eq!(choose(all.clone(), None, 10).len(), 4);
        assert_eq!(
            choose(all, Some((1, 100)), 2).len(),
            2,
            "the limit counts the chosen"
        );
    }

    #[test]
    fn lines_are_asked_for_only_with_both_ends_in_order() {
        let input = |first, last| GitFileInput {
            project: 1,
            path: "a".to_owned(),
            limit: None,
            first_line: first,
            last_line: last,
        };
        assert_eq!(lines_asked(&input(Some(3), Some(9))), Some((3, 9)));
        assert_eq!(lines_asked(&input(Some(3), None)), None);
        assert_eq!(lines_asked(&input(Some(9), Some(3))), None);
        assert_eq!(lines_asked(&input(Some(0), Some(3))), None);
    }

    #[test]
    fn a_path_must_be_text_of_a_sensible_length() {
        assert!(is_valid_path("src/a.rs"));
        assert!(!is_valid_path(""));
        assert!(!is_valid_path("a\u{0}b"));
        assert!(!is_valid_path(&"a".repeat(GIT_PATH_MAX_CHARS + 1)));
    }
}
