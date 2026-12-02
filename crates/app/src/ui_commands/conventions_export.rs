//! The commands behind the buttons "Copy as Markdown" and "Save as SARIF" of the screen
//! Conventions (ADR 0159): the same texts that `codeskimr check --format markdown|sarif` prints,
//! built by the same functions of `codeskimr_cli`, so the console and the screen cannot differ.
//!
//! Like `conventions.check` they read the files as they are now, so they need the right to read
//! source, and they store nothing.

use std::sync::Arc;

use codeskimr_application::{
    access,
    error::CodedError,
    registry::{Command, CommandDescriptor, CommandId, Request},
};
use codeskimr_cli::{check_markdown, check_sarif};
use codeskimr_domain::{Permission, ProjectId};
use codeskimr_i18n::{DEFAULT_LANGUAGE, I18nError, Messages};
use serde::{Deserialize, Serialize};

use super::consts::{
    CONVENTIONS_MARKDOWN, CONVENTIONS_MARKDOWN_DESCRIPTION, CONVENTIONS_MARKDOWN_TITLE,
    CONVENTIONS_SARIF, CONVENTIONS_SARIF_DESCRIPTION, CONVENTIONS_SARIF_TITLE,
};
use super::conventions::ConventionsPorts;
use super::preferences::PreferencesFile;

/// The input of `conventions.markdown` and `conventions.sarif`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExportInput {
    /// Id of the project.
    pub project: u64,
    /// Language of the text; the one of the stored preferences, or English, if left out.
    #[serde(default)]
    pub language: Option<String>,
}

/// The answer of both commands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExportAnswer {
    /// The text: Markdown for a comment, or the SARIF document.
    pub text: String,
}

/// What the commands read: the check, the texts and the preferences of the user.
pub struct ExportPorts {
    pub(super) checks: Arc<ConventionsPorts>,
    pub(super) messages: Messages,
    pub(super) preferences: PreferencesFile,
}

impl ExportPorts {
    /// Checks the project and builds the text with `make` from the report and the project name.
    fn export(
        &self,
        (principal, input): (codeskimr_domain::Principal, ExportInput),
        make: impl FnOnce(
            &Messages,
            &str,
            (&codeskimr_application::conventions::CheckReport, &str),
        ) -> Result<String, I18nError>,
    ) -> Result<ExportAnswer, CodedError> {
        let run = self.checks.check_project(principal, input.project)?;
        let name = self
            .checks
            .projects
            .project(ProjectId::new(input.project))?
            .name;
        let language = input
            .language
            .or_else(|| self.preferences.read().language)
            .unwrap_or_else(|| DEFAULT_LANGUAGE.to_owned());
        let text = make(
            &self.messages,
            &language,
            (&run.checked.report, name.as_str()),
        )
        .map_err(CodedError::caused_by)?;
        Ok(ExportAnswer { text })
    }
}

const fn descriptor(
    id: &'static str,
    title_key: &'static str,
    description_key: &'static str,
) -> CommandDescriptor {
    CommandDescriptor {
        id: CommandId::new(id),
        title_key,
        description_key,
        shortcut: None,
        read_only: true,
        permission: Permission::ReadSource,
    }
}

/// `conventions.markdown`: the check as the Markdown of `codeskimr check --format markdown`.
pub struct ConventionsMarkdown {
    pub(super) ports: Arc<ExportPorts>,
}

impl Command for ConventionsMarkdown {
    type Input = ExportInput;
    type Output = ExportAnswer;

    const DESCRIPTOR: CommandDescriptor = descriptor(
        CONVENTIONS_MARKDOWN,
        CONVENTIONS_MARKDOWN_TITLE,
        CONVENTIONS_MARKDOWN_DESCRIPTION,
    );

    /// # Errors
    /// The failures of `conventions.check`, and `I18N-201` if a text is missing.
    fn execute(&self, request: Request<'_, Self>) -> Result<ExportAnswer, CodedError> {
        access::require(request.principal, Permission::ReadSource)?;
        self.ports.export(
            (*request.principal, request.input),
            |messages, language, (report, project)| {
                check_markdown(messages, language, (report, project))
            },
        )
    }
}

/// `conventions.sarif`: the check as the SARIF of `codeskimr check --format sarif`.
pub struct ConventionsSarif {
    pub(super) ports: Arc<ExportPorts>,
}

impl Command for ConventionsSarif {
    type Input = ExportInput;
    type Output = ExportAnswer;

    const DESCRIPTOR: CommandDescriptor = descriptor(
        CONVENTIONS_SARIF,
        CONVENTIONS_SARIF_TITLE,
        CONVENTIONS_SARIF_DESCRIPTION,
    );

    /// # Errors
    /// The failures of `conventions.check`, and `I18N-201` if a text is missing.
    fn execute(&self, request: Request<'_, Self>) -> Result<ExportAnswer, CodedError> {
        access::require(request.principal, Permission::ReadSource)?;
        self.ports.export(
            (*request.principal, request.input),
            |messages, language, (report, _)| {
                check_sarif(messages, language, (report, env!("CARGO_PKG_VERSION")))
            },
        )
    }
}
