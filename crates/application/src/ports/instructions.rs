//! Instructions for agents, their proposals and the setting that lets agents write them (ADR 0153;
//! adapter: `codeskimr_storage`).
//!
//! Every method names the project, so a call goes to the file of that project. The store checks
//! the revisions and the limits inside the same transaction that writes, so two processes that
//! write at once cannot both pass a check that only one of them may pass.

use codeskimr_domain::{
    AgentWrite, Instruction, InstructionContent, InstructionId, InstructionOrigin,
    InstructionScope, InstructionStatus, InstructionVisibility, NewInstruction, NewProposal,
    ProjectId, Proposal, ProposalId, Timestamp,
};

use crate::consts::{DECISION_APPROVED, DECISION_REJECTED};
use crate::error::CodedError;

/// The limits that a write must keep. The store counts inside its transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoreLimits {
    /// Most documents of a project.
    pub documents: u32,
    /// Most documents that agents wrote, all names together: agents cannot fill the project.
    pub agent_documents: u32,
    /// Most documents that one agent name wrote.
    pub agent_documents_per_author: u32,
    /// Most open proposals of one author name in a project, a proposal for a new document counted.
    pub proposals_per_author: u32,
    /// Most open proposals of all authors together in a project.
    pub proposals_per_project: u32,
}

/// A new document and the time it is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstructionCreation {
    /// What to store.
    pub new: NewInstruction,
    /// The creation time.
    pub now: Timestamp,
    /// The limits to keep.
    pub limits: StoreLimits,
}

/// New text for an existing document. It replaces the text; every open proposal of the document
/// was made against the old text and goes away with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Replacement {
    /// The project.
    pub project: ProjectId,
    /// The document.
    pub id: InstructionId,
    /// The revision the writer read; another one is a conflict (`INS-301`).
    pub base_revision: u64,
    /// The new texts.
    pub content: InstructionContent,
    /// The new scope; `None` keeps the stored one.
    pub scope: Option<InstructionScope>,
    /// For whom the document is meant from now on.
    pub visibility: InstructionVisibility,
    /// Whether the new text is approved.
    pub status: InstructionStatus,
    /// Who wrote the text.
    pub origin: InstructionOrigin,
    /// What the client says it is called.
    pub author_name: String,
    /// The person who approved the new text: `Some` only for a write of a person.
    pub approved_by: Option<String>,
    /// The time of the change.
    pub now: Timestamp,
}

/// A proposal for an existing document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProposalPut {
    /// The project.
    pub project: ProjectId,
    /// The proposal; one of the same author replaces the older one.
    pub new: NewProposal,
    /// The time it is written.
    pub now: Timestamp,
    /// The limits to keep.
    pub limits: StoreLimits,
}

/// What a person decided about a document or one of its proposals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
    /// The project.
    pub project: ProjectId,
    /// The document.
    pub id: InstructionId,
    /// The proposal, or `None` if the document itself is the proposal (a new document).
    pub proposal: Option<ProposalId>,
    /// The revision of the proposal, or of the document if it is the proposal, as the person saw
    /// it; another one is a conflict (`INS-301`) and nothing changes.
    pub revision: u64,
    /// The name of the person who approves; an approval stores it as `approved_by`. A rejection
    /// carries none.
    pub approved_by: Option<String>,
    /// The time of the decision.
    pub now: Timestamp,
}

/// What a person decided about a proposal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecisionResult {
    /// The text was approved.
    Approved,
    /// The text was rejected.
    Rejected,
}

impl DecisionResult {
    /// The word that is stored and sent: `approved` or `rejected`.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Approved => DECISION_APPROVED,
            Self::Rejected => DECISION_REJECTED,
        }
    }
}

/// One decision of a person on a proposal, kept after the proposal is gone (issue #2111). Only
/// the title, as the agent wrote it and the store masked it, is kept: never the text, never the
/// name of the person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecidedInstruction {
    /// The title of the proposal.
    pub title: String,
    /// What was decided.
    pub result: DecisionResult,
    /// The time of the decision.
    pub at: Timestamp,
}

/// A document after a change, and how many open proposals the change made outdated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changed {
    /// The document as it is now.
    pub instruction: Instruction,
    /// The proposals that were made against the old text and were rejected with it.
    pub outdated: u32,
}

/// Stores the instructions of a project and their proposals.
pub trait InstructionStore: Send + Sync {
    /// Stores a new document.
    ///
    /// # Errors
    /// `INS-501` if a limit is reached, `PRJ-201` if the project does not exist.
    fn create_instruction(&self, creation: &InstructionCreation)
    -> Result<Instruction, CodedError>;

    /// Replaces the text of a document, rejects its open proposals as outdated.
    ///
    /// # Errors
    /// `INS-201` if the document does not exist, `INS-301` if `base_revision` is not the current
    /// one (nothing is saved).
    fn replace_instruction(&self, replacement: &Replacement) -> Result<Changed, CodedError>;

    /// Stores a proposal for a document; the proposal of the same author name is replaced and
    /// its revision counts up.
    ///
    /// # Errors
    /// `INS-201` if the document does not exist, `INS-301` if `base_revision` is not the current
    /// revision of the document, `INS-501` if a limit is reached.
    fn put_proposal(&self, put: &ProposalPut) -> Result<Proposal, CodedError>;

    /// Approves a proposal or a proposed document: the proposal becomes the text of the document,
    /// the other proposals are rejected as outdated.
    ///
    /// # Errors
    /// `INS-201` if there is nothing to approve, `INS-301` if the revision is not the current one.
    fn approve(&self, decision: &Decision) -> Result<Changed, CodedError>;

    /// Rejects a proposal, or deletes a proposed document; the approved text stays.
    ///
    /// # Errors
    /// `INS-201` if there is nothing to reject, `INS-301` if the revision is not the current one.
    fn reject(&self, decision: &Decision) -> Result<(), CodedError>;

    /// Deletes a document with its proposals. This is final.
    ///
    /// # Errors
    /// `INS-201` if the document does not exist.
    fn delete_instruction(&self, project: ProjectId, id: InstructionId) -> Result<(), CodedError>;

    /// Every document of the project, oldest first.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn list_instructions(&self, project: ProjectId) -> Result<Vec<Instruction>, CodedError>;

    /// Every open proposal of the project, oldest first.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn list_proposals(&self, project: ProjectId) -> Result<Vec<Proposal>, CodedError>;

    /// The decisions of people on proposals of the project, the newest first; the store keeps the
    /// newest ones only.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn list_decisions(&self, project: ProjectId) -> Result<Vec<DecidedInstruction>, CodedError>;

    /// How many decisions wait in the project: the open proposals plus the documents that only
    /// are a proposal. A store that can count without reading the texts should do so; the default
    /// reads both lists.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn count_waiting(&self, project: ProjectId) -> Result<u32, CodedError> {
        let proposed = self
            .list_instructions(project)?
            .iter()
            .filter(|found| found.status == InstructionStatus::Proposed)
            .count();
        let proposals = self.list_proposals(project)?.len();
        Ok(u32::try_from(proposed.saturating_add(proposals)).unwrap_or(u32::MAX))
    }
}

/// The setting `instructions.agent_write` of each project. It lives in the catalog like the MCP
/// switch (ADR 0131), so a running stdio process sees a change at once, and a project file cannot
/// set it.
pub trait InstructionSettings: Send + Sync {
    /// What agents may write in the project; `off` while nothing was set.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn agent_write(&self, project: ProjectId) -> Result<AgentWrite, CodedError>;

    /// Sets what agents may write in the project.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn set_agent_write(&self, project: ProjectId, value: AgentWrite) -> Result<(), CodedError>;
}

/// Masks secrets in a text before it is stored (blueprint S-01). It works with patterns and so
/// catches what looks like a secret, not every secret.
pub trait TextRedactor: Send + Sync {
    /// The text with every recognised secret replaced by a placeholder.
    fn redact(&self, text: &str) -> String;
}
