//! What only a person decides (ADR 0153): approve, reject and delete. The command that calls these
//! has checked the proof of the UI; the service does not look at who asks, it only keeps the
//! revisions: nothing is approved that changed after the person looked at it.

use codeskimr_domain::{AgentWrite, Instruction, InstructionId, ProjectId, Proposal, ProposalId};

use super::{InstructionService, Writer};
use crate::error::CodedError;
use crate::ports::{Changed, DecidedInstruction, Decision};

/// What a person decided about, and the revision the person saw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Verdict {
    /// The document.
    pub id: InstructionId,
    /// The proposal; `None` if the document itself is the proposal (a new document).
    pub proposal: Option<ProposalId>,
    /// The revision of the proposal, or of the document if it is the proposal.
    pub revision: u64,
}

impl InstructionService {
    fn decision(&self, project: ProjectId, (verdict, person): (Verdict, Option<&str>)) -> Decision {
        Decision {
            project,
            id: verdict.id,
            proposal: verdict.proposal,
            revision: verdict.revision,
            approved_by: person.map(|name| self.author(&Writer::Person(name.to_owned()))),
            now: self.clock.now(),
        }
    }

    /// Approves a proposal: its text becomes the text of the document, every other open proposal
    /// of the document is rejected as outdated.
    ///
    /// # Errors
    /// `INS-201` if there is nothing to approve, `INS-301` if the proposal changed since the
    /// person looked at it: nothing is approved then. `person` is the name of the person who
    /// approves, as the server knows it from the proof of the UI; it is stored as `approved_by`.
    pub fn approve(
        &self,
        project: ProjectId,
        verdict: Verdict,
        person: &str,
    ) -> Result<Changed, CodedError> {
        self.store
            .approve(&self.decision(project, (verdict, Some(person))))
    }

    /// Rejects a proposal; the approved text stays. A proposed document is deleted.
    ///
    /// # Errors
    /// `INS-201` if there is nothing to reject, `INS-301` if the revision is not the current one.
    pub fn reject(&self, project: ProjectId, verdict: Verdict) -> Result<(), CodedError> {
        self.store.reject(&self.decision(project, (verdict, None)))
    }

    /// Deletes a document with its proposals. This is final.
    ///
    /// # Errors
    /// `INS-201` if the document does not exist.
    pub fn delete(&self, project: ProjectId, id: InstructionId) -> Result<(), CodedError> {
        self.store.delete_instruction(project, id)
    }

    /// What agents may write in the project.
    ///
    /// # Errors
    /// A coded failure of the catalog.
    pub fn agent_write(&self, project: ProjectId) -> Result<AgentWrite, CodedError> {
        self.settings.agent_write(project)
    }

    /// Sets what agents may write in the project.
    ///
    /// # Errors
    /// A coded failure of the catalog.
    pub fn set_agent_write(&self, project: ProjectId, value: AgentWrite) -> Result<(), CodedError> {
        self.settings.set_agent_write(project, value)
    }

    /// The documents of the project, for the person who decides.
    ///
    /// # Errors
    /// A coded failure of the store.
    pub fn everything(&self, project: ProjectId) -> Result<Vec<Instruction>, CodedError> {
        self.store.list_instructions(project)
    }
}

impl InstructionService {
    /// The open proposals of the project, for the person who reviews them.
    ///
    /// # Errors
    /// A coded failure of the store.
    pub fn open_proposals(&self, project: ProjectId) -> Result<Vec<Proposal>, CodedError> {
        self.store.list_proposals(project)
    }

    /// How many decisions wait in the project (open proposals and proposed documents), counted
    /// without reading the texts.
    ///
    /// # Errors
    /// A coded failure of the store.
    pub fn waiting(&self, project: ProjectId) -> Result<u32, CodedError> {
        self.store.count_waiting(project)
    }

    /// The decisions of people on proposals of the project, the newest first. The store keeps
    /// the titles only; the texts are gone with the proposals.
    ///
    /// # Errors
    /// A coded failure of the store.
    pub fn decided(&self, project: ProjectId) -> Result<Vec<DecidedInstruction>, CodedError> {
        self.store.list_decisions(project)
    }
}
