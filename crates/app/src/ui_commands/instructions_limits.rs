//! The command `instructions.limits` (ADR 0153, issue 1146): the limits the server holds the
//! instructions to, so the page can show them next to the numbers they are measured against.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::instructions::InstructionLimits;
use codeskimr_application::registry::{Command, Request};
use codeskimr_domain::Permission;
use serde::Serialize;

use super::consts::{
    INSTRUCTIONS_LIMITS, INSTRUCTIONS_LIMITS_DESCRIPTION, INSTRUCTIONS_LIMITS_TITLE,
    INSTRUCTIONS_SCHEMA,
};
use super::instructions::{InstructionPorts, descriptor};

/// The answer of `instructions.limits`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LimitsOut {
    /// The version of this answer.
    pub schema: u32,
    /// Most bytes of the text of an instruction.
    pub body_bytes: usize,
    /// Most characters of a title.
    pub title_chars: usize,
    /// Most characters of a reason.
    pub reason_chars: usize,
    /// Most documents of a project.
    pub documents: u32,
    /// Most documents of all agents together.
    pub agent_documents: u32,
    /// Most documents of one agent name.
    pub agent_documents_per_author: u32,
    /// Most open proposals of one author name in a project.
    pub proposals_per_author: u32,
    /// Most open proposals of all authors together in a project.
    pub proposals_per_project: u32,
    /// Most writes of one author name in a minute.
    pub writes_per_minute: u32,
    /// Most writes of all agents together in a minute.
    pub writes_per_minute_all: u32,
    /// Most bytes of unreviewed text in one answer to an agent.
    pub unreviewed_bytes: usize,
}

impl From<&InstructionLimits> for LimitsOut {
    // codeskimr: allow CHK-102 maps the limits of the service into the wire shape of the answer
    fn from(limits: &InstructionLimits) -> Self {
        Self {
            schema: INSTRUCTIONS_SCHEMA,
            body_bytes: limits.body,
            title_chars: limits.title,
            reason_chars: limits.reason,
            documents: limits.documents,
            agent_documents: limits.agent_documents,
            agent_documents_per_author: limits.agent_documents_per_author,
            proposals_per_author: limits.proposals_per_author,
            proposals_per_project: limits.proposals_per_project,
            writes_per_minute: limits.writes_per_minute,
            writes_per_minute_all: limits.writes_per_minute_all,
            unreviewed_bytes: limits.unreviewed,
        }
    }
}

/// Shows the limits of the instructions. It needs only the right to read and hands out no text.
pub struct InstructionsLimits {
    pub(super) ports: Arc<InstructionPorts>,
}

impl Command for InstructionsLimits {
    type Input = ();
    type Output = LimitsOut;

    const DESCRIPTOR: codeskimr_application::registry::CommandDescriptor = descriptor(
        INSTRUCTIONS_LIMITS,
        (INSTRUCTIONS_LIMITS_TITLE, INSTRUCTIONS_LIMITS_DESCRIPTION),
        Permission::Read,
    );

    /// # Errors
    /// `AUTH-401` without the right to read.
    fn execute(&self, request: Request<'_, Self>) -> Result<LimitsOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        Ok(LimitsOut::from(self.ports.service.limits()))
    }
}
