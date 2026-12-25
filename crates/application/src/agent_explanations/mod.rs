//! The explanations that agents write about changed symbols (ADR 0292): the rules of the work
//! list and of the write. The store and the clock come in as ports.
//!
//! The rules in short:
//! - **The agent is the AI, `CodeSkimr` only keeps the text.** Nothing here reads source or asks a
//!   provider.
//! - **The text must fit the scanned state.** The content hash the agent sends must be the one of
//!   the symbol in the newest snapshot (`XPL-302`); a later change of the code makes the text
//!   outdated without any further mechanism.
//! - **Every item stands alone.** A refused item does not stop the others.
//! - **Text of agents is data.** Plain text only, no control or invisible characters, within the
//!   limits of the constants; the name of the client is free text and no security boundary.

#[cfg(any(test, feature = "test-doubles"))]
pub mod memory;
mod rate;
#[cfg(test)]
mod tests;

pub use rate::WriteRate;

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{ProjectId, SnapshotId, SymbolKind};

use crate::consts::{
    AGENT_EXPLANATION_CLIENT_MAX_CHARS, AGENT_EXPLANATION_LINE_BREAK,
    AGENT_EXPLANATION_LINE_BREAK_AS, AGENT_EXPLANATION_LIST_DEFAULT, AGENT_EXPLANATION_LIST_MAX,
    AGENT_EXPLANATION_REVISION_MAX_CHARS, AGENT_EXPLANATIONS_MAX_PER_PROJECT, UNKNOWN_CLIENT_NAME,
};
use crate::error::CodedError;
use crate::level2::hides_text;
use crate::ports::{
    AgentExplanationStore, AgentExplanationToKeep, CandidatePage, CandidateQuery, Clock,
    ExplanationState, KeepOutcome,
};

pub use crate::consts::{
    AGENT_EXPLANATION_MAX_CHARS, AGENT_EXPLANATION_NOTE_MAX_CHARS, AGENT_EXPLANATIONS_PER_CALL,
};

/// The question for the work list.
#[derive(Debug, Clone, Copy)]
pub struct ListAsk<'a> {
    /// The project.
    pub project: ProjectId,
    /// The newest snapshot of the project.
    pub snapshot: SnapshotId,
    /// Only these states; none means `Missing` and `Outdated`, what an agent has to do.
    pub states: &'a [ExplanationState],
    /// Only files whose path starts with this.
    pub path_prefix: Option<&'a str>,
    /// Only these kinds; none means every kind that has an explanation.
    pub kinds: &'a [SymbolKind],
    /// Whether test code is listed.
    pub include_tests: bool,
    /// Entries to return; the default if `None`, never more than the maximum.
    pub limit: Option<u32>,
    /// Entries to skip.
    pub offset: u32,
    /// Only symbols that are new or changed since this older snapshot.
    pub changed_since: Option<SnapshotId>,
    /// Paths of the hotspot files, the worst first; symbols in them are listed first.
    pub hot_paths: &'a [String],
}

/// One explanation to write.
#[derive(Debug, Clone, Copy)]
pub struct Item<'a> {
    /// The id of the symbol, from the work list.
    pub symbol: u64,
    /// The content hash the list named for it.
    pub content_hash: &'a str,
    /// The explanation.
    pub text: &'a str,
    /// What changed and why, optional.
    pub change_note: Option<&'a str>,
    /// The revision the agent wrote it for, optional.
    pub revision: Option<&'a str>,
}

/// A write call.
#[derive(Debug, Clone, Copy)]
pub struct WriteAsk<'a> {
    /// The project.
    pub project: ProjectId,
    /// The newest snapshot of the project.
    pub snapshot: SnapshotId,
    /// The name the client reported.
    pub client_name: &'a str,
    /// The explanations, at most `AGENT_EXPLANATIONS_PER_CALL`.
    pub items: &'a [Item<'a>],
}

/// What happened to one item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// The text was stored.
    Written,
    /// The same client had stored the same text for the same state.
    Unchanged,
    /// Another client holds a text for this state; it stays.
    HeldByOther,
    /// The item was refused with this code (`XPL-302`, `XPL-101`, `XPL-504` or `XPL-205`).
    Refused(ErrorCode),
}

/// The result of one item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemResult {
    /// The symbol of the item.
    pub symbol: u64,
    /// What happened.
    pub verdict: Verdict,
}

/// The use case.
pub struct AgentExplainer<'a> {
    store: &'a dyn AgentExplanationStore,
    clock: &'a dyn Clock,
}

impl<'a> AgentExplainer<'a> {
    /// The use case over a store and a clock.
    #[must_use]
    pub fn new(store: &'a dyn AgentExplanationStore, clock: &'a dyn Clock) -> Self {
        Self { store, clock }
    }

    /// The work list: symbols of the newest snapshot with the state of their explanation, the
    /// most important first, and the count per state.
    ///
    /// # Errors
    /// A coded failure of the store.
    pub fn list(&self, ask: &ListAsk<'_>) -> Result<CandidatePage, CodedError> {
        let todo = [ExplanationState::Missing, ExplanationState::Outdated];
        let states = if ask.states.is_empty() {
            &todo[..]
        } else {
            ask.states
        };
        let limit = ask
            .limit
            .filter(|limit| *limit > 0)
            .unwrap_or(AGENT_EXPLANATION_LIST_DEFAULT)
            .min(AGENT_EXPLANATION_LIST_MAX);
        self.store.candidates(&CandidateQuery {
            project: ask.project,
            snapshot: ask.snapshot,
            states,
            path_prefix: ask.path_prefix.filter(|prefix| !prefix.is_empty()),
            kinds: ask.kinds,
            include_tests: ask.include_tests,
            limit,
            offset: ask.offset,
            changed_since: ask.changed_since,
            hot_paths: ask.hot_paths,
        })
    }

    /// Writes the items one by one. The call as a whole is refused with `XPL-101` if it carries
    /// more than `AGENT_EXPLANATIONS_PER_CALL` items; a single item is refused in its result.
    ///
    /// # Errors
    /// `XPL-101` for too many items, or a coded failure of the store that is no refusal of one
    /// item.
    pub fn write(&self, ask: &WriteAsk<'_>) -> Result<Vec<ItemResult>, CodedError> {
        if ask.items.len() > AGENT_EXPLANATIONS_PER_CALL {
            return Err(CodedError::new(ErrorCode::AgentExplanationTextNotAllowed));
        }
        let client = client_name(ask.client_name);
        let mut results = Vec::with_capacity(ask.items.len());
        for item in ask.items {
            results.push(ItemResult {
                symbol: item.symbol,
                verdict: self.write_one(ask, &client, item)?,
            });
        }
        Ok(results)
    }

    /// One item: checks the text, finds the symbol, compares the hash and stores.
    fn write_one(
        &self,
        ask: &WriteAsk<'_>,
        client: &str,
        item: &Item<'_>,
    ) -> Result<Verdict, CodedError> {
        let Some(checked) = Checked::of(item) else {
            return Ok(Verdict::Refused(ErrorCode::AgentExplanationTextNotAllowed));
        };
        let Some(target) = self.store.target(ask.snapshot, item.symbol)? else {
            return Ok(Verdict::Refused(ErrorCode::SymbolCannotBeExplained));
        };
        if target.content_hash != item.content_hash {
            return Ok(Verdict::Refused(ErrorCode::AgentExplanationStale));
        }
        let kept = self.store.keep(&AgentExplanationToKeep {
            project: ask.project,
            snapshot: ask.snapshot,
            target: &target,
            text: checked.text,
            change_note: checked.note,
            client_name: client,
            revision: checked.revision,
            now: self.clock.now(),
            max_rows: AGENT_EXPLANATIONS_MAX_PER_PROJECT,
        });
        match kept {
            Ok(KeepOutcome::Written) => Ok(Verdict::Written),
            Ok(KeepOutcome::Unchanged) => Ok(Verdict::Unchanged),
            Ok(KeepOutcome::HeldByOther) => Ok(Verdict::HeldByOther),
            Err(error) if is_limit(&error) => {
                Ok(Verdict::Refused(ErrorCode::TooManyAgentExplanations))
            }
            Err(error) => Err(error),
        }
    }
}

/// Whether a failure of the store is the limit of rows.
fn is_limit(error: &CodedError) -> bool {
    use codeskimr_codes::Coded;
    error.code() == ErrorCode::TooManyAgentExplanations
}

/// The texts of an item after the checks.
struct Checked<'a> {
    text: &'a str,
    note: Option<&'a str>,
    revision: Option<&'a str>,
}

impl<'a> Checked<'a> {
    /// The checked texts, or `None` if one is not allowed.
    fn of(item: &Item<'a>) -> Option<Self> {
        let text = plain(item.text, AGENT_EXPLANATION_MAX_CHARS)?;
        let note = optional(item.change_note, AGENT_EXPLANATION_NOTE_MAX_CHARS);
        let revision = optional(item.revision, AGENT_EXPLANATION_REVISION_MAX_CHARS);
        match (note, revision) {
            (Optional::Refused, _) | (_, Optional::Refused) => None,
            (note, revision) => Some(Self {
                text,
                note: note.present(),
                revision: revision.present(),
            }),
        }
    }
}

impl<'a> Optional<'a> {
    /// The text, if there is one.
    const fn present(self) -> Option<&'a str> {
        match self {
            Self::Present(text) => Some(text),
            Self::Absent | Self::Refused => None,
        }
    }
}

/// The text trimmed, if it is not empty, not longer than `max` characters and holds no control
/// or invisible character besides line breaks.
fn plain(text: &str, max: usize) -> Option<&str> {
    let text = text.trim();
    let fits = !text.is_empty() && text.chars().count() <= max;
    let shown = text.replace(
        AGENT_EXPLANATION_LINE_BREAK,
        AGENT_EXPLANATION_LINE_BREAK_AS,
    );
    (fits && !hides_text(&shown)).then_some(text)
}

/// An optional text that is checked when it is there.
enum Optional<'a> {
    /// There is none, or it is blank.
    Absent,
    /// There is one and it is allowed.
    Present(&'a str),
    /// There is one and it is not allowed.
    Refused,
}

/// Checks an optional text.
fn optional(text: Option<&str>, max: usize) -> Optional<'_> {
    match text.map(str::trim).filter(|text| !text.is_empty()) {
        None => Optional::Absent,
        Some(text) => plain(text, max).map_or(Optional::Refused, Optional::Present),
    }
}

/// The name of the client as it is kept: cut to the limit, and the fixed word if it is empty or
/// holds control or invisible characters.
fn client_name(name: &str) -> String {
    let name = name.trim();
    if name.is_empty() || hides_text(name) {
        return UNKNOWN_CLIENT_NAME.to_owned();
    }
    name.chars()
        .take(AGENT_EXPLANATION_CLIENT_MAX_CHARS)
        .collect()
}
