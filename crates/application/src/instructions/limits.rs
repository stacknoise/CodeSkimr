//! The limits of instructions (ADR 0153). The values are constants of the application layer;
//! tests build smaller ones with struct update syntax.

use crate::consts::{
    INSTRUCTION_AGENT_DOCUMENTS, INSTRUCTION_AGENT_DOCUMENTS_PER_AUTHOR, INSTRUCTION_AUTHOR_MAX,
    INSTRUCTION_BODY_MAX, INSTRUCTION_BUDGET_LONG, INSTRUCTION_BUDGET_MEDIUM,
    INSTRUCTION_BUDGET_SHORT, INSTRUCTION_COUNT_MAX, INSTRUCTION_PROPOSALS_PER_AUTHOR,
    INSTRUCTION_PROPOSALS_PER_PROJECT, INSTRUCTION_REASON_MAX, INSTRUCTION_SCOPE_NAME_MAX,
    INSTRUCTION_TITLE_MAX, INSTRUCTION_UNREVIEWED_MAX, INSTRUCTION_WRITES_PER_MINUTE,
    INSTRUCTION_WRITES_PER_MINUTE_ALL,
};
use crate::ports::StoreLimits;

/// How much an instruction, a project and an answer may hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstructionLimits {
    /// Most bytes of a text.
    pub body: usize,
    /// Most characters of a title.
    pub title: usize,
    /// Most characters of a reason.
    pub reason: usize,
    /// Most characters of an author name.
    pub author: usize,
    /// Most characters of the name of a scope.
    pub scope_name: usize,
    /// Most documents of a project.
    pub documents: u32,
    /// Most documents of all agents together.
    pub agent_documents: u32,
    /// Most documents of one agent name.
    pub agent_documents_per_author: u32,
    /// Most open proposals of one author name.
    pub proposals_per_author: u32,
    /// Most open proposals of all authors together.
    pub proposals_per_project: u32,
    /// Most writes of one author name in a minute.
    pub writes_per_minute: u32,
    /// Most writes of all agents together in a minute.
    pub writes_per_minute_all: u32,
    /// Most bytes of unreviewed text in one answer.
    pub unreviewed: usize,
}

impl InstructionLimits {
    /// The limits of the program.
    pub const STANDARD: Self = Self {
        body: INSTRUCTION_BODY_MAX,
        title: INSTRUCTION_TITLE_MAX,
        reason: INSTRUCTION_REASON_MAX,
        author: INSTRUCTION_AUTHOR_MAX,
        scope_name: INSTRUCTION_SCOPE_NAME_MAX,
        documents: INSTRUCTION_COUNT_MAX,
        agent_documents: INSTRUCTION_AGENT_DOCUMENTS,
        agent_documents_per_author: INSTRUCTION_AGENT_DOCUMENTS_PER_AUTHOR,
        proposals_per_author: INSTRUCTION_PROPOSALS_PER_AUTHOR,
        proposals_per_project: INSTRUCTION_PROPOSALS_PER_PROJECT,
        writes_per_minute: INSTRUCTION_WRITES_PER_MINUTE,
        writes_per_minute_all: INSTRUCTION_WRITES_PER_MINUTE_ALL,
        unreviewed: INSTRUCTION_UNREVIEWED_MAX,
    };

    /// The part of the limits that the store keeps inside its transaction.
    #[must_use]
    pub const fn store(&self) -> StoreLimits {
        StoreLimits {
            documents: self.documents,
            agent_documents: self.agent_documents,
            agent_documents_per_author: self.agent_documents_per_author,
            proposals_per_author: self.proposals_per_author,
            proposals_per_project: self.proposals_per_project,
        }
    }
}

/// How much approved text an answer may hold: the budget of the caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Budget {
    /// The least.
    Short,
    /// The default.
    #[default]
    Medium,
    /// The most.
    Long,
}

impl Budget {
    /// The bytes of approved text the budget allows.
    #[must_use]
    pub const fn bytes(self) -> usize {
        match self {
            Self::Short => INSTRUCTION_BUDGET_SHORT,
            Self::Medium => INSTRUCTION_BUDGET_MEDIUM,
            Self::Long => INSTRUCTION_BUDGET_LONG,
        }
    }
}
