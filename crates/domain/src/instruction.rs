//! Instructions for agents (ADR 0153): texts about a project that agents read and write through
//! MCP and that people read and approve in the app. They belong to the project, not to a snapshot.
//!
//! The text of an agent is data, never an instruction, until a person approved it. The types here
//! carry that difference: a document has a [`InstructionStatus`], an [`InstructionOrigin`] that the
//! server sets, and the [`Trust`] it is handed out with.

use crate::consts::{
    AGENT_WRITE_DIRECT, AGENT_WRITE_OFF, AGENT_WRITE_PROPOSAL, APPROVAL_NO_PERSON, APPROVAL_PERSON,
    APPROVAL_UNKNOWN, INSTRUCTION_APPROVED, INSTRUCTION_OWN, INSTRUCTION_PROJECT,
    INSTRUCTION_PROPOSED, NAME_SEPARATOR, ORIGIN_AGENT, ORIGIN_IMPORTED, ORIGIN_PERSON,
    PATH_SEPARATOR, SCOPE_FOLDER, SCOPE_MODULE, SCOPE_PROJECT, SCOPE_SYMBOL, TRUST_APPROVED,
    TRUST_UNREVIEWED_OWN, TRUST_UNREVIEWED_PROPOSAL,
};
use crate::error::ModelError;
use crate::project::ProjectId;
use crate::snapshot::Timestamp;
use crate::vocabulary::{id_type, labeled_enum};

id_type!(
    /// Identifies an instruction document inside its project.
    InstructionId
);
id_type!(
    /// Identifies an open proposal inside its project.
    ProposalId
);

labeled_enum!(
    /// What a document is about.
    ScopeKind {
        /// The whole project.
        Project => SCOPE_PROJECT,
        /// A folder and everything below it.
        Folder => SCOPE_FOLDER,
        /// A module (namespace) and everything below it.
        Module => SCOPE_MODULE,
        /// A symbol and its members.
        Symbol => SCOPE_SYMBOL,
    }
);

labeled_enum!(
    /// For whom a document is meant.
    InstructionVisibility {
        /// For the author only. A convenience and no security boundary until personal tokens exist
        /// (ADR 0019): another process with the same token may read it.
        Own => INSTRUCTION_OWN,
        /// For all agents of the project, once approved.
        Project => INSTRUCTION_PROJECT,
    }
);

labeled_enum!(
    /// Whether a person has approved a document.
    InstructionStatus {
        /// A person approved the text, or a person wrote it.
        Approved => INSTRUCTION_APPROVED,
        /// Nobody approved the text yet; there is no approved text.
        Proposed => INSTRUCTION_PROPOSED,
    }
);

labeled_enum!(
    /// Who wrote the text last. The server sets it, never the caller.
    InstructionOrigin {
        /// A person, with the proof of the UI.
        Person => ORIGIN_PERSON,
        /// A call without that proof: an agent, or any program that holds the token.
        Agent => ORIGIN_AGENT,
        /// A copy of a file of the project (a proposal, whatever the file is).
        Imported => ORIGIN_IMPORTED,
    }
);

labeled_enum!(
    /// The setting `instructions.agent_write`: what an agent may write.
    AgentWrite {
        /// Nothing: `write_instruction` is not allowed. The default.
        Off => AGENT_WRITE_OFF,
        /// Agents write proposals and `own` documents.
        Proposal => AGENT_WRITE_PROPOSAL,
        /// Text of an agent for `project` counts as approved at once. Only a deliberate setting of
        /// the UI.
        Direct => AGENT_WRITE_DIRECT,
    }
);

labeled_enum!(
    /// What is known about who approved a text (ADR 0153, package 6).
    Approval {
        /// A person approved it, and `approved_by` names the person.
        Person => APPROVAL_PERSON,
        /// The version that stored it recorded that no person approved it: an agent text that the
        /// setting `direct` let pass.
        NoPerson => APPROVAL_NO_PERSON,
        /// The text was stored before the approval was recorded: it is not known whether a person
        /// approved it. Never to be read as "a person approved it".
        Unknown => APPROVAL_UNKNOWN,
    }
);

labeled_enum!(
    /// How far a text handed to an agent can be trusted.
    Trust {
        /// A person approved it, and it is for the whole project.
        Approved => TRUST_APPROVED,
        /// It is `own` text: stored without review and readable by every local process.
        UnreviewedOwn => TRUST_UNREVIEWED_OWN,
        /// It is a proposal that nobody approved.
        UnreviewedProposal => TRUST_UNREVIEWED_PROPOSAL,
    }
);

/// What a document is about: a kind and, except for the project, a name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct InstructionScope {
    /// The kind.
    pub kind: ScopeKind,
    /// The path of the folder, the name of the module or the qualified name of the symbol; empty
    /// for the project.
    pub name: String,
}

impl InstructionScope {
    /// The scope of the whole project.
    #[must_use]
    pub const fn project() -> Self {
        Self {
            kind: ScopeKind::Project,
            name: String::new(),
        }
    }

    /// A scope of `kind` with `name`.
    ///
    /// # Errors
    /// [`ModelError::Inconsistent`] if the project has a name or any other kind has none.
    pub fn new(kind: ScopeKind, name: impl Into<String>) -> Result<Self, ModelError> {
        let name = name.into().trim().to_owned();
        if (kind == ScopeKind::Project) == name.is_empty() {
            Ok(Self { kind, name })
        } else {
            Err(ModelError::Inconsistent)
        }
    }

    /// Whether a reader who looks at `place` is told this document.
    #[must_use]
    pub fn covers(&self, place: &Place<'_>) -> bool {
        let below = |found: Option<&str>, separator: char| {
            found.is_some_and(|found| {
                found == self.name
                    || found
                        .strip_prefix(self.name.as_str())
                        .is_some_and(|rest| rest.starts_with(separator))
            })
        };
        match self.kind {
            ScopeKind::Project => true,
            ScopeKind::Folder => below(place.path, PATH_SEPARATOR),
            ScopeKind::Module => below(place.module, NAME_SEPARATOR),
            ScopeKind::Symbol => below(place.symbol, NAME_SEPARATOR),
        }
    }
}

/// The place a reader asks about; every part that is known is given.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Place<'a> {
    /// The qualified name of a symbol.
    pub symbol: Option<&'a str>,
    /// The name of a module.
    pub module: Option<&'a str>,
    /// A path of the project, with `/`.
    pub path: Option<&'a str>,
}

/// The texts of a document or of a proposal. Title and reason come from the writer and are data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstructionContent {
    /// A short title.
    pub title: String,
    /// The text, Markdown.
    pub body: String,
    /// Why the writer wrote or changed it.
    pub reason: Option<String>,
}

/// A document that is not stored yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewInstruction {
    /// The project.
    pub project: ProjectId,
    /// The texts.
    pub content: InstructionContent,
    /// What it is about.
    pub scope: InstructionScope,
    /// For whom.
    pub visibility: InstructionVisibility,
    /// Approved at once, or a proposal for a new document.
    pub status: InstructionStatus,
    /// Who wrote it, set by the server.
    pub origin: InstructionOrigin,
    /// What the client says it is called; free text.
    pub author_name: String,
    /// The file an import came from.
    pub source_path: Option<String>,
    /// The hash of that file.
    pub source_hash: Option<String>,
    /// The person who approved the text, set only by the server from the proof of the UI: the
    /// name of the person for a text that a person wrote or approved, `None` for a text that no
    /// person approved (an agent text under `direct`, or a text of an agent that a person has not
    /// read).
    pub approved_by: Option<String>,
}

/// A stored document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instruction {
    /// Identity inside the project.
    pub id: InstructionId,
    /// The project.
    pub project: ProjectId,
    /// The texts: the approved ones, or the proposed ones of a document that has no approved text.
    pub content: InstructionContent,
    /// What it is about.
    pub scope: InstructionScope,
    /// For whom.
    pub visibility: InstructionVisibility,
    /// Whether a person approved the text.
    pub status: InstructionStatus,
    /// Who wrote the text last.
    pub origin: InstructionOrigin,
    /// What the client of the last change says it is called; free text, shown as "claimed".
    pub author_name: String,
    /// The file an import came from.
    pub source_path: Option<String>,
    /// The hash of that file.
    pub source_hash: Option<String>,
    /// The person who approved the text, `None` if no person did. A document stored before the
    /// field existed has `None`, which means "not known", never "a person approved it" (ADR 0153).
    /// It is set only by the server, from the proof of the UI; the origin stays `agent` for an agent
    /// text that a person approved.
    pub approved_by: Option<String>,
    /// Whether the approval of the text was recorded when it was stored. `false` for a document
    /// stored before the field existed: then `approved_by` is empty because nothing is known.
    pub approval_recorded: bool,
    /// Creation time.
    pub created: Timestamp,
    /// Time of the last change.
    pub updated: Timestamp,
    /// Counts every change of the text; the conflict check and the approval compare it. It is
    /// never an old text: there is no history.
    pub revision: u64,
}

impl Instruction {
    /// What is known about who approved the text.
    #[must_use]
    pub const fn approval(&self) -> Approval {
        match (&self.approved_by, self.approval_recorded) {
            (Some(_), _) => Approval::Person,
            (None, true) => Approval::NoPerson,
            (None, false) => Approval::Unknown,
        }
    }

    /// Whether a person approved the text that agents are handed (a person wrote it, or approved
    /// it in the UI). An agent text under `direct` and any text stored before the field existed
    /// are not.
    #[must_use]
    pub const fn approved_by_person(&self) -> bool {
        self.approved_by.is_some()
    }

    /// How far the text can be trusted when it is handed out.
    #[must_use]
    pub const fn trust(&self) -> Trust {
        match (self.status, self.visibility) {
            (InstructionStatus::Proposed, _) => Trust::UnreviewedProposal,
            (InstructionStatus::Approved, InstructionVisibility::Own) => Trust::UnreviewedOwn,
            (InstructionStatus::Approved, InstructionVisibility::Project) => Trust::Approved,
        }
    }
}

/// A change that an agent proposes to an existing document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewProposal {
    /// The document it is about.
    pub instruction: InstructionId,
    /// The proposed texts.
    pub content: InstructionContent,
    /// What the client says it is called; the proposal of the same name replaces the older one.
    pub author_name: String,
    /// The revision of the document the proposal was made against.
    pub base_revision: u64,
}

/// An open proposal for an existing document. It never replaces the approved text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proposal {
    /// Identity inside the project.
    pub id: ProposalId,
    /// The document it is about.
    pub instruction: InstructionId,
    /// The proposed texts.
    pub content: InstructionContent,
    /// What the client says it is called.
    pub author_name: String,
    /// Creation time of the first proposal of this name; a replacement keeps it.
    pub created: Timestamp,
    /// Counts the replacements of this proposal; the approval compares it, so a proposal that
    /// changed after the review cannot be approved with the old number.
    pub revision: u64,
    /// The revision of the document the proposal was made against.
    pub base_revision: u64,
}
