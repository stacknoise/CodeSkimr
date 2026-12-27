//! The commands `git_history.tickets` and `git_history.ticket`: the tickets that commit subjects
//! name, and the commits and files of one ticket (ADR 0263, package 3).
//!
//! The author is decided like in `git_history.file`: [`StoredAuthor::shown`].

use std::sync::Arc;

use codeskimr_application::{
    access,
    error::CodedError,
    registry::{Command, CommandDescriptor, Request, UiProof},
};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    AuthorDisplay, GitHistorySettings, GitTicketSettings, Permission, Principal, ProjectId,
    StoredCommit, StoredTicket,
};
use serde::{Deserialize, Serialize};

use crate::consts::{
    GIT_HISTORY_TICKET, GIT_HISTORY_TICKET_DESCRIPTION, GIT_HISTORY_TICKET_TITLE,
    GIT_HISTORY_TICKETS, GIT_HISTORY_TICKETS_DESCRIPTION, GIT_HISTORY_TICKETS_TITLE,
    GIT_TICKET_BUILT_IN_PATTERNS, GIT_TICKET_COUNTED_MAX, GIT_TICKET_MAX_CHARS,
};
use crate::diff_descriptor;
use crate::git_history_file::{limit_of, readable_project};
use crate::git_history_ticket_symbols::{FileSymbols, symbol_count};
use crate::ports::GitHistoryPorts;

/// The input of `git_history.tickets`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GitTicketsInput {
    /// Id of the project.
    pub project: u64,
    /// The most tickets to answer; left out, it is the standard, and it is cut to the maximum.
    #[serde(default)]
    pub limit: Option<u32>,
    /// Only the tickets that this pattern found: its position in `patterns` of the answer. Left
    /// out, all tickets are listed.
    #[serde(default)]
    pub pattern: Option<u32>,
}

/// One ticket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GitTicketRow {
    /// The ticket as written in the subjects.
    pub ticket: String,
    /// How many commits name it.
    pub commits: u64,
    /// When the newest of them was committed, in seconds since the Unix epoch.
    pub last: i64,
    /// How many different files they changed.
    pub files: u64,
    /// How many different people wrote them; only the number, never who. `null` if the project
    /// shows no author, for there it shows no author in any way.
    pub authors: Option<u64>,
    /// The subject of the oldest of them, which is what the ticket is called here.
    pub title: String,
    /// How many symbols of the newest scan their changed lines touch (the same match as
    /// `git_history.ticket_symbols`); `null` for a ticket beyond the first
    /// `GIT_TICKET_COUNTED_MAX` of the list and when there is no scan.
    pub symbols: Option<u32>,
}

/// The answer of `git_history.tickets`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GitTicketsAnswer {
    /// Whether the project reads its Git history; `false` means that the list is empty because
    /// nothing is read.
    pub enabled: bool,
    /// The tickets, the one named last first.
    pub tickets: Vec<GitTicketRow>,
    /// How many commits name no ticket at all; 0 when a pattern is chosen, for the question is
    /// then not about commits without a ticket.
    pub without_ticket: u64,
    /// The patterns the tickets can be filtered by, in the order of their positions: those of the
    /// project as written, or the two forms of the built-in rule.
    pub patterns: Vec<String>,
}

/// The input of `git_history.ticket`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GitTicketInput {
    /// Id of the project.
    pub project: u64,
    /// The ticket as `git_history.tickets` lists it.
    pub ticket: String,
    /// The most commits to answer; left out, it is the standard, and it is cut to the maximum.
    #[serde(default)]
    pub limit: Option<u32>,
}

/// One file a commit changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GitTicketChange {
    /// The path of the file.
    pub path: String,
    /// Lines added.
    pub added: u32,
    /// Lines removed.
    pub removed: u32,
}

/// One commit that names the ticket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GitTicketCommit {
    /// The hash of the commit.
    pub commit: String,
    /// When it was committed, in seconds since the Unix epoch.
    pub committed: i64,
    /// The first line of its message.
    pub subject: String,
    /// Who wrote it, as far as the caller may see it; `null` if the project shows no author.
    pub author: Option<String>,
    /// All the tickets in the subject.
    pub tickets: Vec<String>,
    /// The files it changed.
    pub files: Vec<GitTicketChange>,
}

/// The answer of `git_history.ticket`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GitTicketAnswer {
    /// Whether the project reads its Git history.
    pub enabled: bool,
    /// The commits, newest first.
    pub commits: Vec<GitTicketCommit>,
}

fn row_of(found: StoredTicket, shows_authors: bool) -> GitTicketRow {
    GitTicketRow {
        ticket: found.ticket,
        commits: found.commits,
        last: found.last,
        files: found.files,
        authors: shows_authors.then_some(found.authors),
        title: found.title,
        symbols: None,
    }
}

fn commit_of(found: StoredCommit, settings: &GitHistorySettings, in_ui: bool) -> GitTicketCommit {
    GitTicketCommit {
        author: found.author.shown(settings, in_ui),
        commit: found.hash.as_str().to_owned(),
        committed: found.committed,
        subject: found.subject,
        tickets: found.tickets,
        files: found
            .changes
            .into_iter()
            .map(|change| GitTicketChange {
                path: change.path,
                added: change.added,
                removed: change.removed,
            })
            .collect(),
    }
}

/// What the user can choose as a pattern: the patterns of the project as written, or the two forms
/// of the built-in rule.
fn pattern_labels(settings: GitTicketSettings) -> Vec<String> {
    if settings.patterns.is_empty() {
        return GIT_TICKET_BUILT_IN_PATTERNS
            .iter()
            .map(|label| (*label).to_owned())
            .collect();
    }
    settings.patterns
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

/// Lists the tickets that commit subjects name.
pub struct GitHistoryTickets {
    pub(super) ports: Arc<GitHistoryPorts>,
}

impl GitHistoryTickets {
    /// Fills the symbol counts of the first tickets of the list. A file that several tickets
    /// changed is read once.
    fn count_symbols(
        &self,
        project: ProjectId,
        tickets: &mut [GitTicketRow],
    ) -> Result<(), CodedError> {
        let mut cache = FileSymbols::new();
        for row in tickets.iter_mut().take(GIT_TICKET_COUNTED_MAX) {
            row.symbols = symbol_count(&self.ports, project, &row.ticket, &mut cache)?;
        }
        Ok(())
    }
}

impl Command for GitHistoryTickets {
    type Input = GitTicketsInput;
    type Output = GitTicketsAnswer;

    const DESCRIPTOR: CommandDescriptor = diff_descriptor(
        GIT_HISTORY_TICKETS,
        GIT_HISTORY_TICKETS_TITLE,
        GIT_HISTORY_TICKETS_DESCRIPTION,
    );

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project.
    fn execute(&self, request: Request<'_, Self>) -> Result<GitTicketsAnswer, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let project = ProjectId::new(request.input.project);
        self.ports.projects.project(project)?;
        let store = self.ports.store.as_ref();
        let settings = store.git_settings(project)?;
        if !settings.enabled {
            return Ok(GitTicketsAnswer {
                enabled: false,
                tickets: Vec::new(),
                without_ticket: u64::default(),
                patterns: Vec::new(),
            });
        }
        let pattern = request.input.pattern;
        let found = store.git_tickets(project, limit_of(request.input.limit), pattern)?;
        let shows_authors = settings.display != AuthorDisplay::Off;
        let without_ticket = match pattern {
            Some(_) => u64::default(),
            None => store.git_commits_without_ticket(project)?,
        };
        let mut tickets: Vec<GitTicketRow> = found
            .into_iter()
            .map(|ticket| row_of(ticket, shows_authors))
            .collect();
        self.count_symbols(project, &mut tickets)?;
        Ok(GitTicketsAnswer {
            enabled: true,
            tickets,
            without_ticket,
            patterns: pattern_labels(store.git_ticket_settings(project)?),
        })
    }
}

/// Shows the commits and the files of one ticket.
pub struct GitHistoryTicket {
    pub(super) ports: Arc<GitHistoryPorts>,
}

impl Command for GitHistoryTicket {
    type Input = GitTicketInput;
    type Output = GitTicketAnswer;

    /// Without the proof of the UI the caller is an agent and gets no name unless the project
    /// allowed names in exports.
    const UI_PROOF: UiProof = UiProof::Optional;

    const DESCRIPTOR: CommandDescriptor = diff_descriptor(
        GIT_HISTORY_TICKET,
        GIT_HISTORY_TICKET_TITLE,
        GIT_HISTORY_TICKET_DESCRIPTION,
    );

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project, `PRJ-118` for a
    /// ticket that cannot be one.
    fn execute(&self, request: Request<'_, Self>) -> Result<GitTicketAnswer, CodedError> {
        let project = checked_ticket(
            &self.ports,
            *request.principal,
            request.input.project,
            &request.input.ticket,
        )?;
        let store = self.ports.store.as_ref();
        let settings = store.git_settings(project)?;
        if !settings.enabled {
            return Ok(GitTicketAnswer {
                enabled: false,
                commits: Vec::new(),
            });
        }
        let limit = limit_of(request.input.limit);
        let found = store.git_ticket_commits(project, &request.input.ticket, limit)?;
        let in_ui = request.ui_proven;
        Ok(GitTicketAnswer {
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
    use crate::consts::{GIT_FILE_LIMIT_MAX, GIT_FILE_LIMIT_STANDARD};
    use codeskimr_domain::{AuthorDisplay, CommitHash, StoredAuthor, StoredChange};

    #[test]
    fn a_ticket_is_one_word_of_a_sensible_length() {
        assert!(is_valid_ticket("#412"));
        assert!(is_valid_ticket("ABC-7"));
        assert!(!is_valid_ticket(""));
        assert!(!is_valid_ticket("ABC 7"));
        assert!(!is_valid_ticket("a\u{0}b"));
        assert!(!is_valid_ticket(&"A".repeat(GIT_TICKET_MAX_CHARS + 1)));
    }

    #[test]
    fn the_screen_gets_the_name_and_an_agent_the_pseudonym() {
        let stored = || StoredCommit {
            hash: CommitHash::new("b".repeat(40)).unwrap(),
            committed: 9,
            subject: "fix #1".to_owned(),
            author: StoredAuthor {
                pseudonym: "P-00000002".to_owned(),
                name: Some("Grace Canary".to_owned()),
            },
            tickets: vec!["#1".to_owned()],
            changes: vec![StoredChange {
                path: "src/a.rs".to_owned(),
                added: 1,
                removed: 2,
            }],
        };
        let settings = GitHistorySettings {
            display: AuthorDisplay::Name,
            ..GitHistorySettings::default()
        };
        let seen = |in_ui| commit_of(stored(), &settings, in_ui);
        assert_eq!(seen(true).author.as_deref(), Some("Grace Canary"));
        assert_eq!(seen(false).author.as_deref(), Some("P-00000002"));
        assert_eq!(seen(false).files.len(), 1);
        assert!(!format!("{:?}", seen(false)).contains("Grace"));
    }

    #[test]
    fn the_patterns_to_choose_are_those_of_the_project_or_the_built_in_forms() {
        let own = GitTicketSettings {
            patterns: vec!["BUG(\\d+)".to_owned()],
            link: String::new(),
        };
        assert_eq!(pattern_labels(own), ["BUG(\\d+)"]);
        assert_eq!(
            pattern_labels(GitTicketSettings::default()),
            GIT_TICKET_BUILT_IN_PATTERNS
        );
    }

    #[test]
    fn the_limit_has_a_standard_and_a_maximum() {
        assert_eq!(limit_of(None), GIT_FILE_LIMIT_STANDARD);
        assert_eq!(limit_of(Some(0)), 1);
        assert_eq!(limit_of(Some(u32::MAX)), GIT_FILE_LIMIT_MAX);
    }
}
