//! The explanations that agents write about symbols (ADR 0292; adapter: `codeskimr_storage`).
//!
//! The store keeps text and says where it belongs. It never holds source text. The rules about
//! who may write and what fits the scanned state are those of the use case in
//! `crate::agent_explanations`; the store only checks inside its write transaction what two
//! callers at once could get wrong: the limit of rows and who may replace a row.

use codeskimr_domain::{ExplainAgentWrite, ProjectId, SnapshotId, SymbolKind, Timestamp};

use crate::error::CodedError;

/// Where an explanation stands against the newest snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExplanationState {
    /// No explanation of an agent is kept for the symbol.
    Missing,
    /// One is kept, but the symbol has another content hash now.
    Outdated,
    /// One is kept for the content hash of the newest snapshot.
    Current,
}

/// The text an agent wrote, with where it comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentExplanation {
    /// The explanation, plain text.
    pub text: String,
    /// What changed and why, if the agent said.
    pub change_note: Option<String>,
    /// The content hash of the symbol the text was written for.
    pub content_hash: String,
    /// The name the writing client reported. Free text of the client, so no security boundary.
    pub client_name: String,
    /// The revision (for example a commit) the agent named, if any.
    pub revision: Option<String>,
    /// When the text was written.
    pub written_at: Timestamp,
}

/// A symbol of the newest snapshot with the state of its explanation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    /// The id of the symbol in the snapshots.
    pub symbol: u64,
    /// Qualified name of the symbol.
    pub qualified_name: String,
    /// Kind of the symbol.
    pub kind: SymbolKind,
    /// Path of its file, relative to the project root.
    pub path: String,
    /// First line of the symbol, counted from 1.
    pub first_line: u32,
    /// Last line of the symbol.
    pub last_line: u32,
    /// Its content hash in the newest snapshot.
    pub content_hash: String,
    /// Where its explanation stands.
    pub state: ExplanationState,
    /// The kept explanation, if there is one.
    pub kept: Option<AgentExplanation>,
}

/// One question for the work list.
#[derive(Debug, Clone, Copy)]
pub struct CandidateQuery<'a> {
    /// The project.
    pub project: ProjectId,
    /// The snapshot the list is built from (the newest).
    pub snapshot: SnapshotId,
    /// Only symbols in one of these states; none lists nothing (the counts are not affected).
    pub states: &'a [ExplanationState],
    /// Only files whose path starts with this.
    pub path_prefix: Option<&'a str>,
    /// Only symbols of these kinds; none means every kind that has an explanation.
    pub kinds: &'a [SymbolKind],
    /// Whether test code is listed.
    pub include_tests: bool,
    /// Entries to return.
    pub limit: u32,
    /// Entries to skip.
    pub offset: u32,
    /// Only symbols that are new or whose content hash differs from the one in this older
    /// snapshot of the project; the counts follow the same filter. The store does not check that
    /// the snapshot belongs to the project: the caller must have (the MCP tool takes it from the
    /// scan history of the project).
    pub changed_since: Option<SnapshotId>,
    /// Paths of the files that change often and are complex, the worst first; symbols in them
    /// come first in the list, in this order. Only the order changes, not what is listed.
    pub hot_paths: &'a [String],
}

/// How many symbols stand in each state, for the same filter without the states.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StateCounts {
    /// Symbols without an explanation.
    pub missing: u32,
    /// Symbols whose explanation is outdated.
    pub outdated: u32,
    /// Symbols whose explanation is current.
    pub current: u32,
}

/// A page of the work list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CandidatePage {
    /// The entries, the most important first: public symbols, then the longest.
    pub items: Vec<Candidate>,
    /// The count per state over all entries that match the filters, whatever the page.
    pub counts: StateCounts,
}

/// A symbol as a write finds it in the newest snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymbolTarget {
    /// Qualified name.
    pub qualified_name: String,
    /// Path of the file.
    pub path: String,
    /// The signature as scanned, empty if it has none; it tells overloads apart.
    pub signature: String,
    /// Kind of the symbol.
    pub kind: SymbolKind,
    /// Its content hash in the newest snapshot.
    pub content_hash: String,
}

/// A text to keep.
#[derive(Debug, Clone, Copy)]
pub struct AgentExplanationToKeep<'a> {
    /// The project.
    pub project: ProjectId,
    /// The newest snapshot of the project; a kept text whose symbol is not in it any more is
    /// deleted. The store deletes nothing for a snapshot that is not the project's newest.
    pub snapshot: SnapshotId,
    /// The symbol the text is for.
    pub target: &'a SymbolTarget,
    /// The text, already checked.
    pub text: &'a str,
    /// The change note, already checked.
    pub change_note: Option<&'a str>,
    /// The name the client reported, already cut.
    pub client_name: &'a str,
    /// The revision, already checked.
    pub revision: Option<&'a str>,
    /// The time of the write.
    pub now: Timestamp,
    /// The most rows a project keeps.
    pub max_rows: u32,
}

/// What a write did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeepOutcome {
    /// The text was stored (new or replaced).
    Written,
    /// The same client had stored the same text for the same hash.
    Unchanged,
    /// Another client holds a text for this very state; it was not replaced.
    HeldByOther,
}

/// Keeps the explanations of agents.
pub trait AgentExplanationStore: Send + Sync {
    /// A page of the symbols of the snapshot that can be explained, with their state.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn candidates(&self, query: &CandidateQuery<'_>) -> Result<CandidatePage, CodedError>;

    /// The symbol `symbol` of the snapshot, if it is there and can be explained.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn target(&self, snapshot: SnapshotId, symbol: u64)
    -> Result<Option<SymbolTarget>, CodedError>;

    /// Keeps the text and, in the same transaction, deletes the texts of symbols that the
    /// snapshot no longer has. A symbol's text is replaced by the client that wrote it, or by
    /// any client if the kept one is outdated; a text that is current for another client stays.
    /// A new row beyond `max_rows` is refused with `XPL-504`.
    ///
    /// # Errors
    /// `XPL-504`, or a coded failure of the `STO` group.
    fn keep(&self, keep: &AgentExplanationToKeep<'_>) -> Result<KeepOutcome, CodedError>;

    /// The text kept for the symbol, if there is one.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn kept(
        &self,
        project: ProjectId,
        target: &SymbolTarget,
    ) -> Result<Option<AgentExplanation>, CodedError>;

    /// Deletes the text kept for the symbol; `true` if there was one.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn forget(&self, project: ProjectId, target: &SymbolTarget) -> Result<bool, CodedError>;

    /// How many texts the project keeps.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn count(&self, project: ProjectId) -> Result<u32, CodedError>;
}

/// The setting `explain.agent_write` of each project. It lives in the catalog like
/// `instructions.agent_write`, and a project file cannot set it (ADR 0292).
pub trait AgentExplanationSettings: Send + Sync {
    /// Whether agents may write explanations; `off` while nothing was set.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn explain_agent_write(&self, project: ProjectId) -> Result<ExplainAgentWrite, CodedError>;

    /// Sets whether agents may write explanations.
    ///
    /// # Errors
    /// `STO-601` and the other `STO` codes of the catalog.
    fn set_explain_agent_write(
        &self,
        project: ProjectId,
        value: ExplainAgentWrite,
    ) -> Result<(), CodedError>;
}

/// The store and the setting together: what the MCP tool needs to list, write and tell whether
/// the project lets agents write. Every type that is both is one.
pub trait AgentExplanations: AgentExplanationStore + AgentExplanationSettings {}

impl<T: AgentExplanationStore + AgentExplanationSettings> AgentExplanations for T {}
