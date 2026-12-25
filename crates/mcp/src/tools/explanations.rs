//! `sync_explanations` (ADR 0292): an agent lists the symbols whose explanation is missing or
//! outdated and writes the explanations it made for them.
//!
//! `CodeSkimr` only keeps the text; the agent is the AI. The project must let agents write
//! (`explain.agent_write`), and a write call counts against a limit per minute. The text of an
//! agent is data: every text in an answer stands in a frame, with its trust and its writer.

use codeskimr_application::access;
use codeskimr_application::agent_explanations::{
    AgentExplainer, Item, ItemResult, ListAsk, Verdict, WriteAsk,
};
use codeskimr_application::compare::resolve_base;
use codeskimr_application::error::CodedError;
use codeskimr_application::hotspot_rank::{MIN_SCANS, rank, window_of};
use codeskimr_application::ports::{
    AgentExplanation, Candidate, CandidatePage, ExplanationState, StateCounts, SymbolDetail,
};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{ExplainAgentWrite, Principal, ProjectId, SnapshotId, SymbolKind};
use serde::Serialize;
use serde_json::Value;

use super::diff::parse_since;
use super::{Scope, SnapshotInfo, Tools, to_json};
use crate::args::{ExplanationItemArg, SyncExplanationsArgs};
use crate::consts::{
    ARG_KINDS, ARG_STATE, EXPLANATION_FRAME, EXPLANATION_HOT_FILES, EXPLANATION_SHOWN_BYTES,
    EXPLANATIONS_NOTE_LISTED, EXPLANATIONS_NOTE_WRITTEN, RESULT_HELD_BY_OTHER, RESULT_REFUSED,
    RESULT_UNCHANGED, RESULT_WRITTEN, STATE_CURRENT, STATE_MISSING, STATE_OUTDATED,
    SYNC_EXPLANATIONS_PERMISSION, TRUST_UNREVIEWED_AGENT,
};
use crate::error::McpError;

/// The text of an agent as another agent reads it: data in a frame.
#[derive(Serialize)]
pub(super) struct Kept {
    frame: &'static str,
    trust: &'static str,
    text: String,
    truncated: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    change_note: Option<String>,
    client_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    revision: Option<String>,
    written: i64,
    /// Whether the code changed after the text was written.
    outdated: bool,
}

impl Kept {
    fn of(kept: &AgentExplanation, outdated: bool) -> Self {
        let (text, truncated) = cut(&kept.text, EXPLANATION_SHOWN_BYTES);
        Self {
            frame: EXPLANATION_FRAME,
            trust: TRUST_UNREVIEWED_AGENT,
            text,
            truncated,
            change_note: kept.change_note.clone(),
            client_name: kept.client_name.clone(),
            revision: kept.revision.clone(),
            written: kept.written_at.0,
            outdated,
        }
    }
}

/// The text cut to at most `max` bytes at a character border, and whether it was cut.
fn cut(text: &str, max: usize) -> (String, bool) {
    if text.len() <= max {
        return (text.to_owned(), false);
    }
    let end = (0..=max)
        .rev()
        .find(|at| text.is_char_boundary(*at))
        .unwrap_or_default();
    (text[..end].to_owned(), true)
}

#[derive(Serialize)]
struct Entry {
    symbol: u64,
    qualified_name: String,
    kind: &'static str,
    path: String,
    first_line: u32,
    last_line: u32,
    content_hash: String,
    state: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    explanation: Option<Kept>,
}

impl Entry {
    fn of(candidate: &Candidate) -> Self {
        Self {
            symbol: candidate.symbol,
            qualified_name: candidate.qualified_name.clone(),
            kind: candidate.kind.label(),
            path: candidate.path.clone(),
            first_line: candidate.first_line,
            last_line: candidate.last_line,
            content_hash: candidate.content_hash.clone(),
            state: state_word(candidate.state),
            explanation: candidate
                .kept
                .as_ref()
                .map(|kept| Kept::of(kept, candidate.state == ExplanationState::Outdated)),
        }
    }
}

const fn state_word(state: ExplanationState) -> &'static str {
    match state {
        ExplanationState::Missing => STATE_MISSING,
        ExplanationState::Outdated => STATE_OUTDATED,
        ExplanationState::Current => STATE_CURRENT,
    }
}

#[derive(Serialize)]
struct Counts {
    missing: u32,
    outdated: u32,
    current: u32,
}

impl Counts {
    const fn of(counts: &StateCounts) -> Self {
        Self {
            missing: counts.missing,
            outdated: counts.outdated,
            current: counts.current,
        }
    }
}

#[derive(Serialize)]
struct ListAnswer {
    project: u64,
    snapshot: SnapshotInfo,
    counts: Counts,
    total: usize,
    items: Vec<Entry>,
    #[serde(skip_serializing_if = "Option::is_none")]
    next_offset: Option<u32>,
    note: &'static str,
}

#[derive(Serialize)]
struct ItemOut {
    symbol: u64,
    result: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    code: Option<&'static str>,
}

impl ItemOut {
    fn of(result: &ItemResult) -> Self {
        let (word, code) = match result.verdict {
            Verdict::Written => (RESULT_WRITTEN, None),
            Verdict::Unchanged => (RESULT_UNCHANGED, None),
            Verdict::HeldByOther => (RESULT_HELD_BY_OTHER, None),
            Verdict::Refused(code) => (RESULT_REFUSED, Some(code.id())),
        };
        Self {
            symbol: result.symbol,
            result: word,
            code,
        }
    }
}

#[derive(Serialize)]
struct WriteAnswer {
    project: u64,
    snapshot: SnapshotInfo,
    results: Vec<ItemOut>,
    note: &'static str,
}

/// The states a list asks for; none means the work: missing and outdated.
fn states_of(text: Option<&str>) -> Result<Vec<ExplanationState>, McpError> {
    match text {
        None => Ok(Vec::new()),
        Some(STATE_MISSING) => Ok(vec![ExplanationState::Missing]),
        Some(STATE_OUTDATED) => Ok(vec![ExplanationState::Outdated]),
        Some(STATE_CURRENT) => Ok(vec![ExplanationState::Current]),
        Some(_) => Err(McpError::ArgumentsInvalid(ARG_STATE.to_owned())),
    }
}

/// The kinds a list asks for.
fn kinds_of(kinds: Option<&[String]>) -> Result<Vec<SymbolKind>, McpError> {
    kinds
        .unwrap_or_default()
        .iter()
        .map(|kind| {
            kind.parse::<SymbolKind>()
                .map_err(|_| McpError::ArgumentsInvalid(ARG_KINDS.to_owned()))
        })
        .collect()
}

fn item_of(item: &ExplanationItemArg) -> Item<'_> {
    Item {
        symbol: item.symbol,
        content_hash: &item.content_hash,
        text: &item.text,
        change_note: item.change_note.as_deref(),
        revision: item.revision.as_deref(),
    }
}

impl Tools {
    /// Whether agents may write explanations in the project; the tool is not offered otherwise.
    pub(crate) fn explanations_off(&self, project: ProjectId) -> bool {
        matches!(
            self.explain_settings().explain_agent_write(project),
            Ok(ExplainAgentWrite::Off)
        )
    }

    /// The explanation an agent wrote for the symbol, as data in its frame, for `get_symbol` and
    /// `get_context` when the caller asks for unreviewed text. Nothing if the caller did not ask,
    /// if the project does not let agents write (a setting that cannot be read counts as off), or
    /// if there is no text; a failing store is an error.
    pub(super) fn agent_explanation(
        &self,
        scope: &Scope,
        detail: &SymbolDetail,
        asked: bool,
    ) -> Result<Option<Kept>, McpError> {
        if !asked {
            return Ok(None);
        }
        let setting = self
            .explain_settings()
            .explain_agent_write(scope.project.id);
        if !matches!(setting, Ok(ExplainAgentWrite::On)) {
            return Ok(None);
        }
        let store = self.explanation_store();
        let Some(target) = store.target(scope.snapshot.id, detail.symbol.id.get())? else {
            return Ok(None);
        };
        let kept = store.kept(scope.project.id, &target)?;
        Ok(kept.map(|text| {
            let outdated = text.content_hash != target.content_hash;
            Kept::of(&text, outdated)
        }))
    }

    /// Lists the symbols whose explanation is missing or outdated, or writes explanations.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not annotate, `MCP-201` and `MCP-202` for the project,
    /// `MCP-101` for a bad argument, `XPL-405` if the project does not let agents write,
    /// `XPL-505` for too many write calls in a minute and `XPL-101` for more items than a call
    /// may carry. A refused item is a result of its own, with the code `XPL-101`, `XPL-205`,
    /// `XPL-302` or `XPL-504`.
    pub fn sync_explanations(
        &self,
        principal: &Principal,
        args: &SyncExplanationsArgs,
        client: &str,
    ) -> Result<Value, McpError> {
        access::require(principal, SYNC_EXPLANATIONS_PERMISSION)?;
        let scope = self.scope(args.project)?;
        // Only a setting that was read and is `on` lets the call go on: a failed read refuses.
        let allowed = self
            .explain_settings()
            .explain_agent_write(scope.project.id)?;
        if allowed != ExplainAgentWrite::On {
            return Err(CodedError::new(ErrorCode::AgentExplanationsNotAllowed).into());
        }
        match &args.items {
            Some(items) => self.write_explanations(&scope, items, client),
            None => self.list_explanations(&scope, args),
        }
    }

    /// The write call: counts against the limit per minute, then stores the items one by one.
    fn write_explanations(
        &self,
        scope: &Scope,
        items: &[ExplanationItemArg],
        client: &str,
    ) -> Result<Value, McpError> {
        self.explain_rate()
            .admit(scope.project.id, self.clock().now())?;
        let items: Vec<Item<'_>> = items.iter().map(item_of).collect();
        let results = self.explainer().write(&WriteAsk {
            project: scope.project.id,
            snapshot: scope.snapshot.id,
            client_name: client,
            items: &items,
        })?;
        to_json(&WriteAnswer {
            project: scope.project.id.get(),
            snapshot: scope.info.clone(),
            results: results.iter().map(ItemOut::of).collect(),
            note: EXPLANATIONS_NOTE_WRITTEN,
        })
    }

    /// The work list of the newest snapshot.
    fn list_explanations(
        &self,
        scope: &Scope,
        args: &SyncExplanationsArgs,
    ) -> Result<Value, McpError> {
        let states = states_of(args.state.as_deref())?;
        let kinds = kinds_of(args.kinds.as_deref())?;
        let offset = args.offset.unwrap_or_default();
        let changed_since = self.changed_since(scope.project.id, args.since.as_deref())?;
        let page = self.explainer().list(&ListAsk {
            project: scope.project.id,
            snapshot: scope.snapshot.id,
            states: &states,
            path_prefix: args.path.as_deref(),
            kinds: &kinds,
            include_tests: args.include_tests.unwrap_or(false),
            limit: args.limit,
            offset,
            changed_since,
            hot_paths: &self.hot_paths(scope.project.id),
        })?;
        to_json(&list_answer(
            scope.project.id,
            scope.info.clone(),
            &page,
            (&states, offset),
        ))
    }

    /// The snapshot that `since` names: a snapshot id of the project or a branch, tag or commit
    /// that a retained scan read (`CMP-403`, `CMP-404`, as for `impact_of_diff`).
    fn changed_since(
        &self,
        project: ProjectId,
        since: Option<&str>,
    ) -> Result<Option<SnapshotId>, McpError> {
        let Some(since) = since else {
            return Ok(None);
        };
        if let Ok(id) = since.parse::<u64>() {
            let kept = self.index().scan_history(project)?;
            let found = kept.iter().any(|entry| entry.snapshot.get() == id);
            return found
                .then_some(Some(SnapshotId::new(id)))
                .ok_or_else(|| CodedError::new(ErrorCode::BaseNotFound).into());
        }
        let base = resolve_base(self.index(), project, parse_since(since)?)?;
        Ok(Some(SnapshotId::new(base.snapshot)))
    }

    /// The files that change often and are complex, the worst first, so that the list starts with
    /// the code that matters. Only the order of the list depends on it: a history that is too
    /// short or cannot be read gives no order.
    fn hot_paths(&self, project: ProjectId) -> Vec<String> {
        let window = window_of(None);
        match self
            .history_port()
            .hotspots(project, window, EXPLANATION_HOT_FILES, None)
        {
            Ok(found) if found.scans >= MIN_SCANS => rank(found.files)
                .into_iter()
                .map(|ranked| ranked.file.path)
                .collect(),
            _ => Vec::new(),
        }
    }

    fn explainer(&self) -> AgentExplainer<'_> {
        AgentExplainer::new(self.explanation_store(), self.clock())
    }
}

/// How many entries match the states of a list, over all pages.
fn matching(counts: &StateCounts, states: &[ExplanationState]) -> u32 {
    let work = [ExplanationState::Missing, ExplanationState::Outdated];
    let asked = if states.is_empty() { &work[..] } else { states };
    asked.iter().fold(0, |sum, state| {
        sum.saturating_add(match state {
            ExplanationState::Missing => counts.missing,
            ExplanationState::Outdated => counts.outdated,
            ExplanationState::Current => counts.current,
        })
    })
}

/// The answer of a list; `next_offset` is there while entries are left behind this page.
fn list_answer(
    project: ProjectId,
    snapshot: SnapshotInfo,
    page: &CandidatePage,
    (states, offset): (&[ExplanationState], u32),
) -> ListAnswer {
    let shown = u32::try_from(page.items.len()).unwrap_or(u32::MAX);
    let end = offset.saturating_add(shown);
    ListAnswer {
        project: project.get(),
        snapshot,
        counts: Counts::of(&page.counts),
        total: page.items.len(),
        items: page.items.iter().map(Entry::of).collect(),
        next_offset: (shown > 0 && end < matching(&page.counts, states)).then_some(end),
        note: EXPLANATIONS_NOTE_LISTED,
    }
}
