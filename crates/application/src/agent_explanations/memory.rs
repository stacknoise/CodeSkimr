//! A store of agent explanations in memory, for the tests of the crates that use the use case
//! (`test-doubles`). It knows a fixed list of symbols and keeps the rules of the real store that
//! matter to a caller: a text is replaced by the client that wrote it or when it is outdated, and
//! the setting `explain.agent_write` of each project is kept apart.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, MutexGuard, PoisonError};

use codeskimr_domain::{ExplainAgentWrite, ProjectId, SnapshotId};

use codeskimr_codes::ErrorCode;

use crate::error::CodedError;
use crate::ports::{
    AgentExplanation, AgentExplanationSettings, AgentExplanationStore, AgentExplanationToKeep,
    Candidate, CandidatePage, CandidateQuery, ExplanationState, KeepOutcome, StateCounts,
    SymbolTarget,
};

#[derive(Default)]
struct State {
    symbols: Vec<(u64, SymbolTarget)>,
    kept: HashMap<(ProjectId, String), AgentExplanation>,
    /// The projects whose setting is `on`; every other project is `off`.
    writing: HashSet<ProjectId>,
    /// Whether reading the setting fails, as a catalog that cannot be read does.
    unreadable: bool,
    /// The symbols of the older snapshot that `changed_since` is measured against.
    older: Vec<SymbolTarget>,
}

/// The store and the setting in memory.
#[derive(Default)]
pub struct MemoryAgentExplanations {
    state: Mutex<State>,
}

impl MemoryAgentExplanations {
    /// A store whose newest snapshot holds these symbols (id and target).
    #[must_use]
    pub fn with_symbols(symbols: Vec<(u64, SymbolTarget)>) -> Self {
        let state = State {
            symbols,
            ..State::default()
        };
        Self {
            state: Mutex::new(state),
        }
    }

    /// A store whose setting cannot be read (`STO-601`).
    #[must_use]
    pub fn with_unreadable_setting() -> Self {
        let state = State {
            unreadable: true,
            ..State::default()
        };
        Self {
            state: Mutex::new(state),
        }
    }

    /// The same store, with this older snapshot: whatever any `changed_since` names.
    #[must_use]
    pub fn with_older(self, older: Vec<SymbolTarget>) -> Self {
        self.state().older = older;
        self
    }

    /// Sets the symbols of the newest snapshot.
    pub fn set_symbols(&self, symbols: Vec<(u64, SymbolTarget)>) {
        self.state().symbols = symbols;
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The key of a symbol in `kept`: its name, path and signature.
fn key_of(project: ProjectId, target: &SymbolTarget) -> (ProjectId, String) {
    let name = format!(
        "{}|{}|{}",
        target.qualified_name, target.path, target.signature
    );
    (project, name)
}

fn state_of(kept: Option<&AgentExplanation>, hash: &str) -> ExplanationState {
    match kept {
        None => ExplanationState::Missing,
        Some(text) if text.content_hash == hash => ExplanationState::Current,
        Some(_) => ExplanationState::Outdated,
    }
}

impl AgentExplanationStore for MemoryAgentExplanations {
    fn candidates(&self, query: &CandidateQuery<'_>) -> Result<CandidatePage, CodedError> {
        let state = self.state();
        let mut counts = StateCounts::default();
        let mut items = Vec::new();
        for (id, target) in &state.symbols {
            if query.changed_since.is_some() && state.older.contains(target) {
                continue;
            }
            let kept = state.kept.get(&key_of(query.project, target));
            let at = state_of(kept, &target.content_hash);
            match at {
                ExplanationState::Missing => counts.missing += 1,
                ExplanationState::Outdated => counts.outdated += 1,
                ExplanationState::Current => counts.current += 1,
            }
            if query.states.contains(&at) {
                items.push(Candidate {
                    symbol: *id,
                    qualified_name: target.qualified_name.clone(),
                    kind: target.kind,
                    path: target.path.clone(),
                    first_line: 1,
                    last_line: 1,
                    content_hash: target.content_hash.clone(),
                    state: at,
                    kept: kept.cloned(),
                });
            }
        }
        let items = items
            .into_iter()
            .skip(query.offset as usize)
            .take(query.limit as usize)
            .collect();
        Ok(CandidatePage { items, counts })
    }

    fn target(&self, _: SnapshotId, symbol: u64) -> Result<Option<SymbolTarget>, CodedError> {
        let state = self.state();
        Ok(state
            .symbols
            .iter()
            .find(|(id, _)| *id == symbol)
            .map(|(_, target)| target.clone()))
    }

    fn keep(&self, keep: &AgentExplanationToKeep<'_>) -> Result<KeepOutcome, CodedError> {
        let mut state = self.state();
        let key = key_of(keep.project, keep.target);
        let outcome = match state.kept.get(&key) {
            Some(old) if old.content_hash == keep.target.content_hash => {
                if old.client_name != keep.client_name {
                    return Ok(KeepOutcome::HeldByOther);
                }
                if old.text == keep.text {
                    return Ok(KeepOutcome::Unchanged);
                }
                KeepOutcome::Written
            }
            _ => KeepOutcome::Written,
        };
        state.kept.insert(
            key,
            AgentExplanation {
                text: keep.text.to_owned(),
                change_note: keep.change_note.map(str::to_owned),
                content_hash: keep.target.content_hash.clone(),
                client_name: keep.client_name.to_owned(),
                revision: keep.revision.map(str::to_owned),
                written_at: keep.now,
            },
        );
        Ok(outcome)
    }

    fn kept(
        &self,
        project: ProjectId,
        target: &SymbolTarget,
    ) -> Result<Option<AgentExplanation>, CodedError> {
        Ok(self.state().kept.get(&key_of(project, target)).cloned())
    }

    fn forget(&self, project: ProjectId, target: &SymbolTarget) -> Result<bool, CodedError> {
        Ok(self.state().kept.remove(&key_of(project, target)).is_some())
    }

    fn count(&self, project: ProjectId) -> Result<u32, CodedError> {
        let state = self.state();
        let rows = state.kept.keys().filter(|(owner, _)| *owner == project);
        Ok(u32::try_from(rows.count()).unwrap_or(u32::MAX))
    }
}

impl AgentExplanationSettings for MemoryAgentExplanations {
    fn explain_agent_write(&self, project: ProjectId) -> Result<ExplainAgentWrite, CodedError> {
        let state = self.state();
        if state.unreadable {
            return Err(CodedError::new(ErrorCode::DatabaseFailed));
        }
        let on = state.writing.contains(&project);
        Ok(if on {
            ExplainAgentWrite::On
        } else {
            ExplainAgentWrite::Off
        })
    }

    fn set_explain_agent_write(
        &self,
        project: ProjectId,
        value: ExplainAgentWrite,
    ) -> Result<(), CodedError> {
        let mut state = self.state();
        match value {
            ExplainAgentWrite::On => state.writing.insert(project),
            ExplainAgentWrite::Off => state.writing.remove(&project),
        };
        Ok(())
    }
}
