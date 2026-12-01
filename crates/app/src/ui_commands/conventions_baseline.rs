//! The command behind the button "Update baseline" of the screen "Conventions": it writes the
//! findings of a check of the whole project as the baseline of known findings, the way
//! `codeskimr check --update-baseline` does (ADR 0142).

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Permission, ProjectId, ProjectSource};
use serde::{Deserialize, Serialize};

use super::consts::{
    CONVENTIONS_BASELINE, CONVENTIONS_BASELINE_DESCRIPTION, CONVENTIONS_BASELINE_TITLE,
};
use super::conventions::ConventionsPorts;
use crate::check::{check_folder, write_baseline};

/// The input of `conventions.baseline`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BaselineInput {
    /// Id of the project.
    pub project: u64,
}

/// What `conventions.baseline` wrote.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Rewritten {
    /// How many findings the baseline lists now.
    pub written: usize,
    /// How many of them were new, not in the baseline before.
    pub added: usize,
    /// How many entries of the baseline before were dropped because nothing matches them any more.
    pub dropped: usize,
}

/// Writes the baseline of known convention findings of a folder project.
pub struct ConventionsBaseline {
    pub(super) ports: Arc<ConventionsPorts>,
}

impl Command for ConventionsBaseline {
    type Input = BaselineInput;
    type Output = Rewritten;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(CONVENTIONS_BASELINE),
        title_key: CONVENTIONS_BASELINE_TITLE,
        description_key: CONVENTIONS_BASELINE_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::Manage,
    };

    /// # Errors
    /// - `AUTH-401` without the right to manage or to read source.
    /// - `PRJ-304` if a check of the project is running already.
    /// - `PRJ-201` for an unknown project, `PRJ-101` for a Git project.
    /// - `CFG-102` if the baseline file is not valid, `CFG-108` if it cannot be written, and the
    ///   coded failures of the check.
    fn execute(&self, request: Request<'_, Self>) -> Result<Rewritten, CodedError> {
        access::require(request.principal, Permission::Manage)?;
        let project = self
            .ports
            .projects
            .project(ProjectId::new(request.input.project))?;
        let ProjectSource::Folder(root) = &project.source else {
            return Err(CodedError::new(ErrorCode::ProjectSourceInvalid));
        };
        let _run = self.ports.running.begin(request.input.project)?;
        let report = check_folder(
            root,
            &[],
            *request.principal,
            (&self.ports.global, &self.ports.locations),
        )?
        .report;
        let written = write_baseline(root, &report)?;
        Ok(Rewritten {
            written,
            added: report.findings.len(),
            dropped: report.baseline_entries.saturating_sub(report.known.len()),
        })
    }
}
