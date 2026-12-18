//! The command behind the screen "Conventions": the convention check of the
//! console (`codeskimr check`) for a project that is a folder on this machine (ADR 0116).
//!
//! The check reads the files as they are now, so it needs the right to read source, like the
//! MCP tool `check_conventions` (ADR 0035). It stores nothing and takes no path from the caller:
//! the folder is the one the project was registered with.

use std::sync::Arc;

use codeskimr_application::{
    access,
    error::CodedError,
    ports::{CodeIndex, ProjectRepository},
    registry::{Command, CommandDescriptor, CommandId, Request},
};
use codeskimr_cli::GlobalOptions;
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{FolderPath, Permission, Principal, ProjectId, ProjectSource, SnapshotId};
use codeskimr_mcp::conventions_answer;
use codeskimr_screens::conventions_findings::{Found, KeptFindings, split_findings};
use codeskimr_screens::conventions_runs::{RunGuard, Runs};
use codeskimr_screens::symbol_refs::attach_symbol_refs;
use serde::Deserialize;
use serde_json::{Value, json};

use super::consts::{CONVENTIONS_CHECK, CONVENTIONS_CHECK_DESCRIPTION, CONVENTIONS_CHECK_TITLE};
use super::rules::SymbolRef;
use crate::check::{FolderCheck, check_folder};
use crate::locations::Locations;
use crate::project_roots::ProjectRoots;
use codeskimr_application::locate::locate;

/// The input of `conventions.check`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckInput {
    /// Id of the project.
    pub project: u64,
}

/// What the check needs besides the project: the settings of the program.
pub struct ConventionsPorts {
    /// The registered projects.
    pub(super) projects: Arc<dyn ProjectRepository>,
    /// The index, which names the symbol of the newest scan that a finding stands in.
    pub(super) index: Arc<dyn CodeIndex>,
    /// The options of the command line, which the configuration is resolved with.
    pub(super) global: GlobalOptions,
    /// Where the language packs and the settings are.
    pub(super) locations: Locations,
    /// The projects being checked right now: a project is checked by one run at a time.
    pub(super) running: Runs,
    /// The findings of the last check of each project, which the windows of the screen are cut from.
    pub(super) found: Found,
}

/// A folder project that is being checked: its folder and what the check found. The project stays
/// marked as running until this is dropped.
pub(super) struct ProjectCheck {
    /// The project.
    pub(super) id: ProjectId,
    /// The folder the project was registered with.
    pub(super) root: FolderPath,
    /// What the check of the folder found.
    pub(super) checked: FolderCheck,
    _run: RunGuard,
}

impl ConventionsPorts {
    /// The folder of a project: its own, or for a Git project the clone of the last fetch.
    ///
    /// # Errors
    /// `PRJ-101` for a Git project that has no clone yet.
    pub(super) fn root_of(&self, source: &ProjectSource) -> Result<FolderPath, CodedError> {
        ProjectRoots::new(&self.locations)
            .of(source)
            .ok_or_else(|| CodedError::new(ErrorCode::ProjectSourceInvalid))
    }

    /// The folder of a folder project, for the functions that write into it.
    ///
    /// # Errors
    /// `PRJ-201` for an unknown project, `PRJ-101` for a Git project.
    pub(super) fn folder_of(&self, project: u64) -> Result<FolderPath, CodedError> {
        match self.projects.project(ProjectId::new(project))?.source {
            ProjectSource::Folder(root) => Ok(root),
            ProjectSource::Git { .. } => Err(CodedError::new(ErrorCode::ProjectSourceInvalid)),
        }
    }

    /// Checks the whole folder of a project, with one run per project at a time.
    ///
    /// # Errors
    /// `PRJ-201` for an unknown project, `PRJ-101` for a Git project without a clone, `PRJ-304` for a second run,
    /// and the coded failures of the check.
    pub(super) fn check_project(
        &self,
        principal: Principal,
        project: u64,
    ) -> Result<ProjectCheck, CodedError> {
        let project = self.projects.project(ProjectId::new(project))?;
        let root = self.root_of(&project.source)?;
        let run = self.running.begin(project.id.get())?;
        let checked = check_folder(&root, &[], principal, (&self.global, &self.locations))?;
        Ok(ProjectCheck {
            id: project.id,
            root,
            checked,
            _run: run,
        })
    }
}

/// Checks the files of a folder project against the code rules.
pub struct ConventionsCheck {
    pub(super) ports: Arc<ConventionsPorts>,
}

impl Command for ConventionsCheck {
    type Input = CheckInput;
    type Output = Value;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(CONVENTIONS_CHECK),
        title_key: CONVENTIONS_CHECK_TITLE,
        description_key: CONVENTIONS_CHECK_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::ReadSource,
    };

    /// # Errors
    /// - `AUTH-401` without the right to read source.
    /// - `PRJ-304` if a check of the project is running already.
    /// - `PRJ-201` for an unknown project, `PRJ-101` for a Git project that was not fetched yet (it
    ///   is checked in its clone).
    /// - The coded failure of the configuration, the language packs or the file discovery.
    fn execute(&self, request: Request<'_, Self>) -> Result<Value, CodedError> {
        access::require(request.principal, Permission::ReadSource)?;
        self.ports
            .check_and_keep(*request.principal, request.input.project)
    }
}

impl KeptFindings for ConventionsPorts {
    fn findings(&self, principal: Principal, project: u64) -> Result<Arc<Vec<Value>>, CodedError> {
        if self.found.of(project).is_none() {
            self.check_and_keep(principal, project)?;
        }
        Ok(self.found.of(project).unwrap_or_default())
    }
}

impl ConventionsPorts {
    /// Checks the project and keeps its findings for `conventions.findings` (ADR 0244); the answer
    /// holds the figures and the gaps, not the findings.
    ///
    /// # Errors
    /// The failures of `check_project`.
    pub(super) fn check_and_keep(
        &self,
        principal: Principal,
        project: u64,
    ) -> Result<Value, CodedError> {
        let run = self.check_project(principal, project)?;
        // The whole list is kept: the cap `mcp.max_limit` is for agents over MCP, not for the screen.
        let mut answer = conventions_answer(run.checked.report, u32::MAX, true)
            .map_err(CodedError::caused_by)?;
        let snapshot = self
            .index
            .latest_snapshot(run.id)
            .inspect_err(|error| tracing::warn!(code = error.code().id()))
            .ok()
            .flatten()
            .map(|snapshot| snapshot.id);
        attach_symbols(self.index.as_ref(), snapshot, &mut answer);
        self.found.store(project, split_findings(&mut answer));
        Ok(answer)
    }
}

/// Sets `symbol_ref` of every finding and of the function a copy copies to the symbol of the newest
/// scan with the same qualified name (`null` if there is none).
fn attach_symbols(index: &dyn CodeIndex, snapshot: Option<SnapshotId>, answer: &mut Value) {
    let resolve = |name: &str| {
        let found = locate(index, snapshot?, name)?;
        Some(json!(SymbolRef::from(found)))
    };
    attach_symbol_refs(answer, &resolve);
}
