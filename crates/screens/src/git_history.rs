//! The commands of the Git history settings of a project (ADR 0263): `git_history.get`,
//! `git_history.set` and `git_history.clear`.
//!
//! The history holds personal data, so changing the settings and deleting need the right to
//! manage the project, and letting names leave in exports needs a confirmation on top.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::GitHistoryStore;
use codeskimr_application::registry::{Command, CommandDescriptor, Request, UiProof};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    AuthorDisplay, GitHistoryCounts, GitHistorySettings, GitTicketSettings, Permission, ProjectId,
};
use serde::{Deserialize, Serialize};

use crate::consts::{
    GIT_HISTORY_CLEAR, GIT_HISTORY_CLEAR_DESCRIPTION, GIT_HISTORY_CLEAR_TITLE, GIT_HISTORY_GET,
    GIT_HISTORY_GET_DESCRIPTION, GIT_HISTORY_GET_TITLE, GIT_HISTORY_SET,
    GIT_HISTORY_SET_DESCRIPTION, GIT_HISTORY_SET_TITLE,
};
use crate::diff_descriptor;
use crate::ports::GitHistoryPorts;

/// The input of `git_history.get` and `git_history.clear`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GitHistoryProject {
    /// Id of the project.
    pub project: u64,
}

/// The input of `git_history.set`: every setting at once, so a request never leaves one open.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GitHistoryInput {
    /// Id of the project.
    pub project: u64,
    /// Whether the history is read.
    pub enabled: bool,
    /// How many months back; left out or `null` reads all of the history.
    #[serde(default)]
    pub depth_months: Option<u32>,
    /// `off`, `pseudonym`, `initials` or `name`.
    pub display: String,
    /// Whether names may leave in REST, MCP and exports.
    pub names_in_exports: bool,
    /// The owner confirms that names may leave; needed when `names_in_exports` is switched on.
    #[serde(default)]
    pub confirm_names: bool,
    /// The ticket patterns, one regular expression each; left out keeps the stored ones, an empty
    /// list returns to the built-in rule (`#123` and `KEY-123`).
    #[serde(default)]
    pub ticket_patterns: Option<Vec<String>>,
    /// The template of the link of a ticket, with `{id}`; left out keeps the stored one, an empty
    /// text means no link. Only the screen builds a link from it, the program calls no tracker.
    #[serde(default)]
    pub ticket_link: Option<String>,
}

/// The settings of a project and what it stores; no name and no author is part of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GitHistoryAnswer {
    /// Whether the history is read.
    pub enabled: bool,
    /// How many months back; `null` reads all of it.
    pub depth_months: Option<u32>,
    /// How the user interface shows authors.
    pub display: &'static str,
    /// Whether names may leave in REST, MCP and exports.
    pub names_in_exports: bool,
    /// The ticket patterns; none means the built-in rule.
    pub ticket_patterns: Vec<String>,
    /// The template of the link of a ticket; empty means no link.
    pub ticket_link: String,
    /// Number of stored commits.
    pub commits: u64,
    /// Number of stored authors.
    pub authors: u64,
}

impl GitHistoryAnswer {
    fn new(
        settings: &GitHistorySettings,
        tickets: GitTicketSettings,
        held: GitHistoryCounts,
    ) -> Self {
        Self {
            enabled: settings.enabled,
            depth_months: settings.depth_months,
            display: settings.display.label(),
            names_in_exports: settings.names_in_exports,
            ticket_patterns: tickets.patterns,
            ticket_link: tickets.link,
            commits: held.commits,
            authors: held.authors,
        }
    }
}

/// What `git_history.clear` removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct GitHistoryCleared {
    /// Number of commits that were stored.
    pub commits: u64,
    /// Number of authors that were stored.
    pub authors: u64,
}

fn answer(store: &dyn GitHistoryStore, project: ProjectId) -> Result<GitHistoryAnswer, CodedError> {
    let settings = store.git_settings(project)?;
    let tickets = store.git_ticket_settings(project)?;
    Ok(GitHistoryAnswer::new(
        &settings,
        tickets,
        store.git_counts(project)?,
    ))
}

/// Shows the settings of a project.
pub struct GitHistoryGet {
    pub(super) ports: Arc<GitHistoryPorts>,
}

impl Command for GitHistoryGet {
    type Input = GitHistoryProject;
    type Output = GitHistoryAnswer;

    const DESCRIPTOR: CommandDescriptor = diff_descriptor(
        GIT_HISTORY_GET,
        GIT_HISTORY_GET_TITLE,
        GIT_HISTORY_GET_DESCRIPTION,
    );

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project.
    fn execute(&self, request: Request<'_, Self>) -> Result<GitHistoryAnswer, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let project = ProjectId::new(request.input.project);
        self.ports.projects.project(project)?;
        answer(self.ports.store.as_ref(), project)
    }
}

/// The descriptor of a command that changes the history and needs the right to manage.
const fn manage_descriptor(
    id: &'static str,
    title_key: &'static str,
    description_key: &'static str,
) -> CommandDescriptor {
    CommandDescriptor {
        read_only: false,
        permission: Permission::Manage,
        ..diff_descriptor(id, title_key, description_key)
    }
}

/// Checks the input and makes the settings of it; `names_in_exports` that is newly on needs the
/// confirmation, and the depth must be in range.
fn checked(
    before: &GitHistorySettings,
    input: &GitHistoryInput,
) -> Result<GitHistorySettings, CodedError> {
    let invalid = || CodedError::new(ErrorCode::GitHistorySettingsInvalid);
    let display = input
        .display
        .parse::<AuthorDisplay>()
        .map_err(|_| invalid())?;
    let settings = GitHistorySettings {
        enabled: input.enabled,
        depth_months: input.depth_months,
        display,
        names_in_exports: input.names_in_exports,
    };
    let newly_out = settings.names_in_exports && !before.names_in_exports;
    if !settings.depth_is_valid() || (newly_out && !input.confirm_names) {
        return Err(invalid());
    }
    Ok(settings)
}

/// The ticket settings that the input asks for on top of the stored ones; a part that the input
/// leaves out stays as it is.
fn checked_tickets(
    stored: GitTicketSettings,
    input: &GitHistoryInput,
) -> Result<GitTicketSettings, CodedError> {
    let settings = GitTicketSettings {
        patterns: input.ticket_patterns.clone().unwrap_or(stored.patterns),
        link: input.ticket_link.clone().unwrap_or(stored.link),
    };
    if settings.rules().is_none() {
        return Err(CodedError::new(ErrorCode::GitTicketSettingsInvalid));
    }
    Ok(settings)
}

/// Changes the settings of a project.
pub struct GitHistorySet {
    pub(super) ports: Arc<GitHistoryPorts>,
}

impl Command for GitHistorySet {
    type Input = GitHistoryInput;
    type Output = GitHistoryAnswer;

    /// The history holds personal data: only the screen changes who sees it (ADR 0263, 12 d).
    const UI_PROOF: UiProof = UiProof::Required;

    const DESCRIPTOR: CommandDescriptor = manage_descriptor(
        GIT_HISTORY_SET,
        GIT_HISTORY_SET_TITLE,
        GIT_HISTORY_SET_DESCRIPTION,
    );

    /// # Errors
    /// `AUTH-401` without the right to manage, `PRJ-201` for an unknown project, `PRJ-114` for
    /// settings that are not valid.
    fn execute(&self, request: Request<'_, Self>) -> Result<GitHistoryAnswer, CodedError> {
        access::require(request.principal, Permission::Manage)?;
        let project = ProjectId::new(request.input.project);
        self.ports.projects.project(project)?;
        let store = self.ports.store.as_ref();
        let settings = checked(&store.git_settings(project)?, &request.input)?;
        let tickets = checked_tickets(store.git_ticket_settings(project)?, &request.input)?;
        store.store_git_settings(project, &settings)?;
        store.store_git_ticket_settings(project, &tickets)?;
        answer(store, project)
    }
}

/// Deletes the stored history of a project.
pub struct GitHistoryClear {
    pub(super) ports: Arc<GitHistoryPorts>,
}

impl Command for GitHistoryClear {
    type Input = GitHistoryProject;
    type Output = GitHistoryCleared;

    /// Deleting is for the screen, like the settings.
    const UI_PROOF: UiProof = UiProof::Required;

    const DESCRIPTOR: CommandDescriptor = manage_descriptor(
        GIT_HISTORY_CLEAR,
        GIT_HISTORY_CLEAR_TITLE,
        GIT_HISTORY_CLEAR_DESCRIPTION,
    );

    /// # Errors
    /// `AUTH-401` without the right to manage, `PRJ-201` for an unknown project.
    fn execute(&self, request: Request<'_, Self>) -> Result<GitHistoryCleared, CodedError> {
        access::require(request.principal, Permission::Manage)?;
        let project = ProjectId::new(request.input.project);
        self.ports.projects.project(project)?;
        let removed = self.ports.store.clear_git_history(project)?;
        Ok(GitHistoryCleared {
            commits: removed.commits,
            authors: removed.authors,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(changes: impl FnOnce(&mut GitHistoryInput)) -> GitHistoryInput {
        let mut input = GitHistoryInput {
            project: 1,
            enabled: true,
            depth_months: Some(12),
            display: "name".to_owned(),
            names_in_exports: false,
            confirm_names: false,
            ticket_patterns: None,
            ticket_link: None,
        };
        changes(&mut input);
        input
    }

    fn refused(input: &GitHistoryInput, before: &GitHistorySettings) -> bool {
        checked(before, input).is_err_and(|error| {
            codeskimr_codes::Coded::code(&error) == ErrorCode::GitHistorySettingsInvalid
        })
    }

    #[test]
    fn a_depth_out_of_range_and_an_unknown_display_are_refused() {
        let before = GitHistorySettings::default();
        assert!(refused(&input(|i| i.depth_months = Some(0)), &before));
        assert!(refused(&input(|i| i.depth_months = Some(100_000)), &before));
        assert!(refused(
            &input(|i| i.display = "everything".to_owned()),
            &before
        ));
        assert!(checked(&before, &input(|i| i.depth_months = None)).is_ok());
    }

    #[test]
    fn names_in_exports_need_the_confirmation_only_when_they_are_newly_on() {
        let off = GitHistorySettings::default();
        let on = GitHistorySettings {
            names_in_exports: true,
            ..off
        };
        assert!(refused(&input(|i| i.names_in_exports = true), &off));
        assert!(
            checked(
                &off,
                &input(|i| {
                    i.names_in_exports = true;
                    i.confirm_names = true;
                })
            )
            .is_ok()
        );
        assert!(checked(&on, &input(|i| i.names_in_exports = true)).is_ok());
        assert!(
            checked(&on, &input(|_| ())).is_ok(),
            "switching off needs none"
        );
    }

    #[test]
    fn ticket_settings_that_are_left_out_stay_and_bad_ones_are_refused() {
        let stored = GitTicketSettings {
            patterns: vec!["BUG(\\d+)".to_owned()],
            link: "https://t.example/{id}".to_owned(),
        };
        let kept = checked_tickets(stored.clone(), &input(|_| ())).expect("kept");
        assert_eq!(kept, stored);
        let reset = checked_tickets(
            stored.clone(),
            &input(|i| i.ticket_patterns = Some(Vec::new())),
        )
        .expect("reset");
        assert_eq!(reset.patterns.len(), 0);
        let bad = |change: fn(&mut GitHistoryInput)| {
            checked_tickets(stored.clone(), &input(change)).is_err_and(|error| {
                codeskimr_codes::Coded::code(&error) == ErrorCode::GitTicketSettingsInvalid
            })
        };
        assert!(bad(|i| i.ticket_patterns = Some(vec!["(".to_owned()])));
        assert!(bad(|i| i.ticket_link = Some("javascript://{id}".to_owned())));
    }
}
