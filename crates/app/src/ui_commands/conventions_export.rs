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
    registry::{Command, CommandDescriptor, Request},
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
use super::scans::diff_descriptor;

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

/// Which text a command gives.
#[derive(Clone, Copy)]
enum Kind {
    Markdown,
    Sarif,
}

impl ExportPorts {
    /// The text of `kind` for the project of `request`, if the principal may read the source.
    fn serve(
        &self,
        principal: codeskimr_domain::Principal,
        input: ExportInput,
        kind: Kind,
    ) -> Result<ExportAnswer, CodedError> {
        access::require(&principal, Permission::ReadSource)?;
        self.export(
            (principal, input),
            |messages, language, (report, project)| match kind {
                Kind::Markdown => check_markdown(messages, language, (report, project)),
                Kind::Sarif => check_sarif(messages, language, (report, env!("CARGO_PKG_VERSION"))),
            },
        )
    }
}

/// Declares a command that gives one of the texts.
macro_rules! export_command {
    ($(#[$meta:meta])* $name:ident, $kind:expr, $id:expr, $title:expr, $description:expr) => {
        $(#[$meta])*
        pub struct $name {
            pub(super) ports: Arc<ExportPorts>,
        }

        impl Command for $name {
            type Input = ExportInput;
            type Output = ExportAnswer;

            const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
                permission: Permission::ReadSource,
                ..diff_descriptor($id, $title, $description)
            };

            /// # Errors
            /// The failures of `conventions.check`, and `I18N-201` if a text is missing.
            fn execute(&self, request: Request<'_, Self>) -> Result<ExportAnswer, CodedError> {
                self.ports.serve(*request.principal, request.input, $kind)
            }
        }
    };
}

export_command!(
    /// `conventions.markdown`: the check as the Markdown of `codeskimr check --format markdown`.
    ConventionsMarkdown,
    Kind::Markdown,
    CONVENTIONS_MARKDOWN,
    CONVENTIONS_MARKDOWN_TITLE,
    CONVENTIONS_MARKDOWN_DESCRIPTION
);

export_command!(
    /// `conventions.sarif`: the check as the SARIF of `codeskimr check --format sarif`.
    ConventionsSarif,
    Kind::Sarif,
    CONVENTIONS_SARIF,
    CONVENTIONS_SARIF_TITLE,
    CONVENTIONS_SARIF_DESCRIPTION
);
