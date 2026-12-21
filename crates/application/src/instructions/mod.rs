//! Instructions for agents (ADR 0153): the rules that decide what an agent may write, what it is
//! handed and what only a person may do. The store, the setting and the redaction come in as
//! ports.
//!
//! The rules in short:
//! - **The server sets the origin.** A call that gives no proof of the UI is an agent, whatever
//!   it claims; the proof is the business of the command, not of the caller's input.
//! - **An agent never replaces approved text.** Its change to an approved document, to the text
//!   of a person, or its wish to make `own` text `project` becomes a proposal. Only the setting
//!   `direct` lets its new `project` text count as approved.
//! - **What a caller may not see does not exist** (ADR 0044): another agent's `own` text and
//!   proposals answer `INS-201`, before any revision is compared.

mod decide;
#[cfg(test)]
mod inherit_tests;
mod limits;
#[cfg(any(test, feature = "test-doubles"))]
pub mod memory;
mod rate;
mod read;
#[cfg(test)]
mod tests;
mod transfer;
mod write;

pub use crate::consts::INSTRUCTION_IMPORT_MAX;
pub use decide::Verdict;
pub use limits::{Budget, InstructionLimits};
pub use rate::WriteRate;
pub use read::{ForPlace, Handed, HandoutAsk, Inherited, ListFilter, Shown, Source, Unreviewed};
pub use transfer::{Exported, FileImport};
pub use write::{Saved, WriteRequest, Writer, Written, scope_of};

use std::sync::Arc;

use codeskimr_domain::{
    Instruction, InstructionOrigin, InstructionStatus, InstructionVisibility, Proposal,
};

use crate::ports::{Clock, InstructionSettings, InstructionStore, ProjectGroups, TextRedactor};

/// Who looks at the instructions. A person sees everything, an agent only what is meant for it:
/// the approved text of the project and its own text and proposals under the name it claims.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Viewer<'a> {
    /// A person in the UI, or the owner at the console.
    Person,
    /// An agent, with the name its client claims. The name is free text, so this is no security
    /// boundary until personal tokens exist (ADR 0019).
    Agent(&'a str),
}

impl Viewer<'_> {
    /// Whether the viewer may see the document.
    #[must_use]
    pub fn sees(&self, instruction: &Instruction) -> bool {
        match self {
            Self::Person => true,
            Self::Agent(name) => is_public(instruction) || is_written_by(instruction, name),
        }
    }

    /// Whether the viewer may see the proposal.
    #[must_use]
    pub fn sees_proposal(&self, proposal: &Proposal) -> bool {
        match self {
            Self::Person => true,
            Self::Agent(name) => proposal.author_name == *name,
        }
    }
}

/// Approved text for the whole project: what every agent is handed.
fn is_public(instruction: &Instruction) -> bool {
    instruction.status == InstructionStatus::Approved
        && instruction.visibility == InstructionVisibility::Project
}

/// Text that an agent wrote under this name: its own text and its proposals for new documents.
fn is_written_by(instruction: &Instruction, name: &str) -> bool {
    instruction.origin == InstructionOrigin::Agent && instruction.author_name == name
}

/// The rules of instructions over a store, a setting and a redaction.
pub struct InstructionService {
    store: Arc<dyn InstructionStore>,
    settings: Arc<dyn InstructionSettings>,
    redactor: Arc<dyn TextRedactor>,
    clock: Arc<dyn Clock>,
    rate: WriteRate,
    limits: InstructionLimits,
    groups: Option<Arc<dyn ProjectGroups>>,
}

impl InstructionService {
    /// A service with the limits of the program.
    #[must_use]
    pub fn new(
        (store, settings): (Arc<dyn InstructionStore>, Arc<dyn InstructionSettings>),
        redactor: Arc<dyn TextRedactor>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self::with_limits(
            (store, settings),
            redactor,
            clock,
            InstructionLimits::STANDARD,
        )
    }

    /// A service with other limits, for tests.
    #[must_use]
    pub fn with_limits(
        (store, settings): (Arc<dyn InstructionStore>, Arc<dyn InstructionSettings>),
        redactor: Arc<dyn TextRedactor>,
        clock: Arc<dyn Clock>,
        limits: InstructionLimits,
    ) -> Self {
        Self {
            store,
            settings,
            redactor,
            clock,
            rate: WriteRate::default(),
            limits,
            groups: None,
        }
    }

    /// The same service that also lets a sub project inherit the approved text of its main
    /// project (ADR 0269). Without it no project inherits anything.
    #[must_use]
    pub fn with_groups(mut self, groups: Arc<dyn ProjectGroups>) -> Self {
        self.groups = Some(groups);
        self
    }

    /// The limits in force.
    #[must_use]
    pub const fn limits(&self) -> &InstructionLimits {
        &self.limits
    }

    /// The settings port, for the commands that show and set the setting.
    #[must_use]
    pub fn settings(&self) -> &dyn InstructionSettings {
        self.settings.as_ref()
    }
}
