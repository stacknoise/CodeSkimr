//! The command `instructions.decided`: what people approved or rejected on proposals for
//! instructions, newest first, for the tab "Dismissed" of the alert drawer (issue #2111). The
//! server keeps the newest decisions of each project, so every browser and the console see the
//! same list. An entry holds the title as the agent wrote it and the result, never the text of
//! the proposal and never the name of the person.

use std::sync::Arc;

use codeskimr_application::{
    access,
    error::CodedError,
    instructions::InstructionService,
    ports::ProjectRepository,
    registry::{Command, CommandDescriptor, CommandId, Request},
};
use codeskimr_domain::{Permission, ProjectId};
use serde::{Deserialize, Serialize};

use crate::consts::{
    INSTRUCTIONS_DECIDED, INSTRUCTIONS_DECIDED_DESCRIPTION, INSTRUCTIONS_DECIDED_SCHEMA,
    INSTRUCTIONS_DECIDED_TITLE,
};

/// The input of `instructions.decided`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecidedInput {
    /// Id of the project.
    pub project: u64,
}

/// One decision of a person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DecidedOut {
    /// The title of the proposal, as an agent wrote it: data, show it as plain text.
    pub title: String,
    /// `approved` or `rejected`.
    pub result: &'static str,
    /// When it was decided, in milliseconds since the Unix epoch.
    pub at: i64,
}

/// The answer of `instructions.decided`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DecidedAnswer {
    /// The version of this answer.
    pub schema: u32,
    /// The decisions, the newest first.
    pub decisions: Vec<DecidedOut>,
}

/// Lists the decisions of people on the proposals of a project.
pub struct InstructionsDecided {
    pub(super) service: Arc<InstructionService>,
    pub(super) projects: Arc<dyn ProjectRepository>,
}

impl Command for InstructionsDecided {
    type Input = DecidedInput;
    type Output = DecidedAnswer;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(INSTRUCTIONS_DECIDED),
        title_key: INSTRUCTIONS_DECIDED_TITLE,
        description_key: INSTRUCTIONS_DECIDED_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    /// # Errors
    /// `PRJ-201` for an unknown project, `AUTH-401`, or a coded failure of the store.
    fn execute(&self, request: Request<'_, Self>) -> Result<DecidedAnswer, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let project = ProjectId::new(request.input.project);
        self.projects.project(project)?;
        let decisions = self
            .service
            .decided(project)?
            .into_iter()
            .map(|found| DecidedOut {
                title: found.title,
                result: found.result.label(),
                at: found.at.0,
            })
            .collect();
        Ok(DecidedAnswer {
            schema: INSTRUCTIONS_DECIDED_SCHEMA,
            decisions,
        })
    }
}
