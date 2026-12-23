//! The command `instructions.waiting`: for every project, how many instructions wait for a
//! decision of a person. The bell of the top bar asks it once for all projects, so that it can
//! tell about a project that is not open. It answers numbers and names only, never a title or a
//! text: they were written by agents.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::instructions::InstructionService;
use codeskimr_application::ports::ProjectCatalog;
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_codes::Coded;
use codeskimr_domain::{InstructionStatus, Permission, ProjectId};
use serde::Serialize;

use crate::consts::{
    INSTRUCTIONS_WAITING, INSTRUCTIONS_WAITING_DESCRIPTION, INSTRUCTIONS_WAITING_SCHEMA,
    INSTRUCTIONS_WAITING_TITLE,
};

/// One project with decisions that wait.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WaitingProject {
    /// Id of the project.
    pub project: u64,
    /// Its name.
    pub name: String,
    /// How many proposals and new documents that are proposals wait for a decision.
    pub waiting: u32,
}

/// The answer of `instructions.waiting`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WaitingOut {
    /// The version of this answer.
    pub schema: u32,
    /// The projects with at least one decision that waits, in the order they were registered.
    pub projects: Vec<WaitingProject>,
}

/// Counts what waits for a decision in every project.
pub struct InstructionsWaiting {
    pub(super) service: Arc<InstructionService>,
    pub(super) catalog: Arc<dyn ProjectCatalog>,
}

impl InstructionsWaiting {
    /// What waits in one project: proposals for approved documents and documents that only are a
    /// proposal.
    fn waiting_in(&self, project: ProjectId) -> Result<u32, CodedError> {
        let proposed = self
            .service
            .everything(project)?
            .iter()
            .filter(|found| found.status == InstructionStatus::Proposed)
            .count();
        let proposals = self.service.open_proposals(project)?.len();
        Ok(u32::try_from(proposed.saturating_add(proposals)).unwrap_or(u32::MAX))
    }
}

impl Command for InstructionsWaiting {
    type Input = ();
    type Output = WaitingOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(INSTRUCTIONS_WAITING),
        title_key: INSTRUCTIONS_WAITING_TITLE,
        description_key: INSTRUCTIONS_WAITING_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    /// # Errors
    /// `AUTH-401`, or a coded failure of the store.
    fn execute(&self, request: Request<'_, Self>) -> Result<WaitingOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let mut projects = Vec::new();
        for overview in self.catalog.overviews()? {
            let project = overview.project.id;
            // One broken project must not take the answer for all the others down.
            let waiting = self.waiting_in(project).unwrap_or_else(|error| {
                tracing::warn!(project = project.get(), code = error.code().id());
                0
            });
            if waiting > 0 {
                projects.push(WaitingProject {
                    project: project.get(),
                    name: overview.project.name.as_str().to_owned(),
                    waiting,
                });
            }
        }
        Ok(WaitingOut {
            schema: INSTRUCTIONS_WAITING_SCHEMA,
            projects,
        })
    }
}
