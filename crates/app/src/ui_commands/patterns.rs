//! The command behind the tab "Patterns in the project" (ADR 0152): the design patterns that
//! the structure of the newest scan shows. It reads the same answer as `codeskimr patterns` and
//! the MCP tool `find_patterns` (`codeskimr_application::patterns`). Nothing is stored.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::patterns::{PatternsOut, PlaceSortInput, find_in_project_sorted};
use codeskimr_application::ports::{PatternLanguages, ProjectRepository};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_domain::Permission;
use serde::Deserialize;

use super::consts::{PATTERNS_FIND, PATTERNS_FIND_DESCRIPTION, PATTERNS_FIND_TITLE};

/// The input of `patterns.find`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PatternsInput {
    /// Id of the project.
    pub project: u64,
    /// How the places are sorted before the cut at the limit (ADR 0205).
    #[serde(flatten)]
    pub sort: PlaceSortInput,
}

/// Finds the design patterns in the newest scan of a project.
pub struct PatternsFind {
    pub(super) projects: Arc<dyn ProjectRepository>,
    pub(super) languages: Arc<dyn PatternLanguages>,
}

impl Command for PatternsFind {
    type Input = PatternsInput;
    type Output = PatternsOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(PATTERNS_FIND),
        title_key: PATTERNS_FIND_TITLE,
        description_key: PATTERNS_FIND_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project.
    fn execute(&self, request: Request<'_, Self>) -> Result<PatternsOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let sort = request.input.sort.place_sort()?;
        find_in_project_sorted(
            (self.projects.as_ref(), self.languages.as_ref()),
            request.input.project,
            sort.as_ref(),
        )
    }
}
