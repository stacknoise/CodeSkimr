//! The wire forms of the commands of the instructions for agents (ADR 0153).

use std::collections::BTreeMap;

use codeskimr_application::error::CodedError;
use codeskimr_application::instructions::scope_of;
use codeskimr_domain::{Instruction, InstructionId, InstructionScope, Proposal};
use serde::{Deserialize, Serialize};

/// What an instruction is about.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScopeOut {
    /// `project`, `folder`, `module` or `symbol`.
    pub kind: &'static str,
    /// The folder, the module or the symbol; empty for the project.
    pub name: String,
}

impl From<&InstructionScope> for ScopeOut {
    fn from(scope: &InstructionScope) -> Self {
        Self {
            kind: scope.kind.label(),
            name: scope.name.clone(),
        }
    }
}

/// What an instruction is about, as a caller gives it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScopeIn {
    /// `project`, `folder`, `module` or `symbol`.
    pub kind: String,
    /// The folder, the module or the symbol; left out for the project.
    #[serde(default)]
    pub name: Option<String>,
}

impl ScopeIn {
    /// The scope.
    ///
    /// # Errors
    /// `INS-101` if the kind is unknown or the name does not fit it.
    pub fn scope(&self) -> Result<InstructionScope, CodedError> {
        scope_of(&self.kind, self.name.as_deref().unwrap_or_default())
    }
}

/// An instruction. Title, text, reason and author name were written by an agent or a person and
/// are data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InstructionOut {
    /// The id inside the project.
    pub id: u64,
    /// The title.
    pub title: String,
    /// The text; left out in the list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The size of the text in bytes.
    pub text_bytes: usize,
    /// What it is about.
    pub scope: ScopeOut,
    /// `own` or `project`.
    pub visibility: &'static str,
    /// `approved` or `proposed`.
    pub status: &'static str,
    /// `person`, `agent` or `imported`; the server sets it.
    pub origin: &'static str,
    /// `approved`, `unreviewed_own` or `unreviewed_proposal`.
    pub trust: &'static str,
    /// What the client of the last change says it is called; free text.
    pub author_name: String,
    /// The person who approved the text; left out if no person did (an agent text under `direct`,
    /// or a document stored before the field existed). Only the server sets it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approved_by: Option<String>,
    /// What is known about the approval: `person` (see `approved_by`), `no_person` (an agent text
    /// that `direct` let pass) or `unknown` (stored before the approval was recorded).
    pub approval: &'static str,
    /// Why it was written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The file an import came from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_path: Option<String>,
    /// How many open proposals the document has.
    pub proposals: u32,
    /// The revision; pass it as `base_revision` to change the document.
    pub revision: u64,
    /// Seconds since the Unix epoch.
    pub created: i64,
    /// Seconds since the Unix epoch.
    pub updated: i64,
}

impl InstructionOut {
    /// The wire form of `instruction`, with the text if `with_text`.
    #[must_use]
    pub fn of(instruction: &Instruction, with_text: bool, proposals: u32) -> Self {
        let content = &instruction.content;
        Self {
            id: instruction.id.get(),
            title: content.title.clone(),
            text: with_text.then(|| content.body.clone()),
            text_bytes: content.body.len(),
            visibility: instruction.visibility.label(),
            status: instruction.status.label(),
            origin: instruction.origin.label(),
            trust: instruction.trust().label(),
            scope: ScopeOut::from(&instruction.scope),
            source_path: instruction.source_path.clone(),
            reason: content.reason.clone(),
            author_name: instruction.author_name.clone(),
            approved_by: instruction.approved_by.clone(),
            approval: instruction.approval().label(),
            created: instruction.created.0,
            updated: instruction.updated.0,
            revision: instruction.revision,
            proposals,
        }
    }
}

/// An open proposal for a document that has approved text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProposalOut {
    /// The id of the proposal.
    pub id: u64,
    /// The revision of the proposal; the approval needs it.
    pub revision: u64,
    /// The revision of the document the proposal was made against.
    pub base_revision: u64,
    /// The proposed title.
    pub title: String,
    /// The proposed text.
    pub text: String,
    /// Why the agent proposes it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// What the client says it is called; free text.
    pub author_name: String,
    /// Seconds since the Unix epoch.
    pub created: i64,
}

impl From<&Proposal> for ProposalOut {
    fn from(proposal: &Proposal) -> Self {
        Self {
            id: proposal.id.get(),
            author_name: proposal.author_name.clone(),
            created: proposal.created.0,
            title: proposal.content.title.clone(),
            text: proposal.content.body.clone(),
            reason: proposal.content.reason.clone(),
            base_revision: proposal.base_revision,
            revision: proposal.revision,
        }
    }
}

/// How many open proposals each document has.
#[must_use]
pub fn proposal_counts(proposals: &[Proposal]) -> BTreeMap<InstructionId, u32> {
    let mut counts = BTreeMap::new();
    for proposal in proposals {
        *counts.entry(proposal.instruction).or_insert(0) += 1;
    }
    counts
}
