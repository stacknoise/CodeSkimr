//! The answer of a comparison as data that goes over the wire: the same shape, with `"schema": 1`,
//! for the registry commands `scans.compare` and `scans.impact`, the MCP tool `impact_of_diff`
//! and the commands `codeskimr compare` and `codeskimr change` (ADR 0097, decision 6).
//!
//! The types only copy what [`ScanComparison`] holds into plain fields; no decision is made here.

use codeskimr_codes::i18n::COMPARE_DIRECT_ONLY_NOTE;
use codeskimr_domain::{
    COLUMN_OFFSET, ChangeReason, CommitHash, ImpactCause, ImpactSubject, LINE_OFFSET, Matched,
    RiskReason, ScanOrigin, SymbolFact, Visibility,
};
use serde::Serialize;
use std::collections::BTreeMap;

use super::report::{
    BridgedUsage, CriticalChange, CriticalOutcome, ImpactUsage, LayerChange, Listed,
    ScanComparison, SymbolImpact, UsageStatus,
};
use super::risk::{RiskCause, RiskedSymbol};
use crate::config::BridgeKind;
use crate::consts::{
    CAUSE_ADDED, CAUSE_CHANGED, CAUSE_MOVED, CAUSE_REMOVED, COMPARE_SCHEMA, OUTCOME_CHANGED,
    OUTCOME_MOVED, OUTCOME_REMOVED, REASON_CONTENT, REASON_SIGNATURE, REASON_VALUE,
    REASON_VISIBILITY, STATUS_ADAPTED, STATUS_NOT_TOUCHED,
};
use crate::ports::{ScanEntry, StepTime, SymbolLabel};

/// One retained scan, as the list of scans and the head of a comparison show it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScanOut {
    /// Id of the snapshot the scan wrote; two of them can be compared.
    pub snapshot: u64,
    /// Identifies the scan itself; several scans that found nothing changed share one snapshot.
    pub scan: u64,
    /// When the scan ended, in seconds since the epoch.
    pub created: i64,
    /// Commit, if the source is a Git repository.
    pub commit: Option<String>,
    /// `full` or `incremental`.
    pub mode: &'static str,
    /// Number of files of the snapshot.
    pub files: u32,
    /// Number of symbols of the snapshot.
    pub symbols: u32,
    /// Wall time of the scan that wrote the snapshot in milliseconds; `None` for a snapshot
    /// written before the time was stored.
    pub duration_ms: Option<u64>,
    /// Files that scan changed against the previous snapshot; `None` for the first scan and for
    /// a snapshot written before this was stored.
    pub files_changed: Option<u32>,
    /// The version of the program that made the scan; `None` for a scan stored before it was kept.
    pub program_version: Option<String>,
    /// The channel that started the scan (`terminal`, `browser`, `watch` or `mcp`); `None` for a
    /// scan stored before it was kept.
    pub origin: Option<&'static str>,
    /// How long each step of writing the snapshot took, in the order of the write; empty for a
    /// scan that wrote nothing and for one stored before the times were kept.
    pub steps: Vec<StepOut>,
    /// Whether this scan wrote the snapshot (`true`) or confirmed it (`false`).
    pub wrote: bool,
    /// Whether the snapshot is only the base of a comparison and no part of the history (ADR 0305);
    /// left out when it is not.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub base_scan: bool,
}

/// The time one step of writing a snapshot took.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StepOut {
    /// Label of the step (`PersistStep::label`).
    pub step: &'static str,
    /// Wall time of the step in milliseconds.
    pub duration_ms: u64,
}

impl From<&StepTime> for StepOut {
    fn from(time: &StepTime) -> Self {
        Self {
            step: time.step.label(),
            duration_ms: time.duration_ms,
        }
    }
}

impl From<&ScanEntry> for ScanOut {
    fn from(entry: &ScanEntry) -> Self {
        Self {
            snapshot: entry.snapshot.get(),
            scan: entry.scan,
            created: entry.created.0,
            commit: entry.commit.as_ref().map(CommitHash::to_string),
            mode: entry.mode.label(),
            files: entry.files,
            symbols: entry.symbols,
            duration_ms: entry.duration_ms,
            files_changed: entry.files_changed,
            program_version: entry.program_version.clone(),
            origin: entry.origin.map(ScanOrigin::label),
            steps: entry.steps.iter().map(StepOut::from).collect(),
            wrote: entry.wrote,
            base_scan: entry.base_scan,
        }
    }
}

/// The list of the last scans of a project (`scans.list`, `codeskimr scans`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScanListAnswer {
    /// Version of this format.
    pub schema: u32,
    /// The newest `recent` scans, newest first; never more, whether or not a scan changed
    /// something.
    pub scans: Vec<ScanOut>,
    /// How many of the newest scans the log keeps (`scans.recent_count`, ADR 0155).
    pub recent: u32,
    /// Average duration in milliseconds of the scans that have one; `None` if none has.
    pub average_ms: Option<u64>,
}

impl ScanListAnswer {
    /// The list for the scans of `history`, newest first, of a project that lists `recent` last
    /// scans: only the newest `recent` are listed. The older rows that `history` holds stay in the
    /// store as the detail of their snapshot.
    #[must_use]
    pub fn new(history: &[ScanEntry], recent: u32) -> Self {
        let shown = usize::try_from(recent).unwrap_or(usize::MAX);
        // Base scans are listed with their mark but do not count into the window of `recent`.
        let mut counted = usize::default();
        let scans: Vec<ScanOut> = history
            .iter()
            .take_while(|entry| {
                counted += usize::from(!entry.base_scan);
                counted <= shown
            })
            .map(ScanOut::from)
            .collect();
        Self {
            schema: COMPARE_SCHEMA,
            average_ms: average(&scans),
            recent,
            scans,
        }
    }
}

fn average(scans: &[ScanOut]) -> Option<u64> {
    let times: Vec<u64> = scans
        .iter()
        .filter(|scan| !scan.base_scan)
        .filter_map(|scan| scan.duration_ms)
        .collect();
    let count = u64::try_from(times.len()).ok().filter(|count| *count > 0)?;
    Some(times.iter().sum::<u64>() / count)
}

/// A list that was cut to its limit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ListedOut<T> {
    /// How many entries there were before the cut.
    pub total: usize,
    /// Whether entries were left out.
    pub is_cut: bool,
    /// The entries that are listed.
    pub items: Vec<T>,
}

fn listed<T, U: for<'a> From<&'a T>>(list: &Listed<T>) -> ListedOut<U> {
    ListedOut {
        total: list.total,
        is_cut: list.is_cut(),
        items: list.items.iter().map(U::from).collect(),
    }
}

/// A symbol of one of the two scans.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SymbolOut {
    /// Id of the symbol within its snapshot.
    pub id: u64,
    /// Kind, for instance `class` or `method`.
    pub kind: &'static str,
    /// Fully qualified name.
    pub qualified_name: String,
    /// Signature as written, if any.
    pub signature: Option<String>,
    /// Visibility, if the language has one.
    pub visibility: Option<&'static str>,
    /// File that declares it.
    pub path: String,
}

impl From<&SymbolFact> for SymbolOut {
    fn from(fact: &SymbolFact) -> Self {
        Self {
            id: fact.id.get(),
            kind: fact.kind.label(),
            qualified_name: fact.qualified_name.as_str().to_owned(),
            signature: fact.signature.clone(),
            visibility: fact.visibility.map(Visibility::label),
            path: fact.path.as_str().to_owned(),
        }
    }
}

/// A symbol of both scans, as the base and as the target have it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MatchedOut {
    /// The symbol in the older scan.
    pub base: SymbolOut,
    /// The symbol in the newer scan.
    pub target: SymbolOut,
    /// `signature`, `visibility` or `content`; empty for a symbol that only moved.
    pub reasons: Vec<&'static str>,
    /// Whether the visibility got narrower.
    pub narrowed: bool,
    /// Whether the pair was found by name and shape, not by the key (ADR 0225).
    pub by_shape: bool,
    /// For a symbol whose content alone changed and that the impact read: how many direct usages
    /// it has in the older scan (for information, there is no checklist). Otherwise `None`.
    pub usages: Option<usize>,
}

const fn reason_label(reason: ChangeReason) -> &'static str {
    match reason {
        ChangeReason::Signature => REASON_SIGNATURE,
        ChangeReason::Visibility { .. } => REASON_VISIBILITY,
        ChangeReason::Content => REASON_CONTENT,
        ChangeReason::Value => REASON_VALUE,
    }
}

fn is_narrowed(reasons: &[ChangeReason]) -> bool {
    reasons
        .iter()
        .any(|reason| matches!(reason, ChangeReason::Visibility { narrowed: true }))
}

fn reasons_out(reasons: &[ChangeReason]) -> Vec<&'static str> {
    reasons.iter().copied().map(reason_label).collect()
}

impl From<&Matched> for MatchedOut {
    fn from(matched: &Matched) -> Self {
        Self {
            base: SymbolOut::from(&matched.base),
            target: SymbolOut::from(&matched.target),
            reasons: reasons_out(&matched.reasons),
            narrowed: is_narrowed(&matched.reasons),
            by_shape: matched.by_shape,
            usages: None,
        }
    }
}

/// The symbol that holds a usage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HolderOut {
    /// Id of the symbol in the base scan.
    pub id: u64,
    /// Kind of the symbol.
    pub kind: &'static str,
    /// Fully qualified name.
    pub qualified_name: String,
}

impl From<&SymbolLabel> for HolderOut {
    fn from(label: &SymbolLabel) -> Self {
        Self {
            id: label.id.get(),
            kind: label.kind.label(),
            qualified_name: label.qualified_name.as_str().to_owned(),
        }
    }
}

/// One direct usage of a symbol, in the base scan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UsageOut {
    /// The symbol that holds the usage.
    pub from: HolderOut,
    /// The file of the usage.
    pub path: String,
    /// Line, counted from 1.
    pub line: u32,
    /// Column, counted from 1.
    pub column: u32,
    /// How many lines the usage lies below the first line of its holder in the older scan; the
    /// code view marks the line by it, because the holder may stand elsewhere in the newest scan.
    pub line_in_holder: Option<u32>,
    /// How the symbol is used, for instance `call`.
    pub kind: &'static str,
    /// `certain` or `probable`.
    pub confidence: &'static str,
    /// Whether level 2 verified the usage (ADR 0033, ADR 0171).
    pub verified: bool,
    /// `adapted` if the holder is changed, moved or removed too, `not_touched` otherwise.
    pub status: &'static str,
}

impl From<&ImpactUsage> for UsageOut {
    fn from(usage: &ImpactUsage) -> Self {
        let start = usage.reference.span.start();
        Self {
            from: HolderOut::from(&usage.from),
            path: usage.path.as_str().to_owned(),
            line: start.line + LINE_OFFSET,
            column: start.column + COLUMN_OFFSET,
            line_in_holder: usage.line_in_holder,
            kind: usage.reference.kind.label(),
            confidence: usage.reference.confidence.label(),
            verified: usage.reference.verified,
            status: match usage.status {
                UsageStatus::Adapted => STATUS_ADAPTED,
                UsageStatus::NotTouched => STATUS_NOT_TOUCHED,
            },
        }
    }
}

/// A symbol of another language that uses a symbol over a bridge rule (ADR 0126). It is declared
/// by the project, so it has no line and no confidence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BridgedUsageOut {
    /// The consumer.
    pub from: HolderOut,
    /// The file of the consumer.
    pub path: String,
    /// The name of the rule that links them.
    pub rule: String,
    /// What the contract is made of.
    pub kind: BridgeKind,
    /// The contract in words.
    pub contract: String,
    /// `adapted` if the consumer is changed, moved or removed too, `not_touched` otherwise.
    pub status: &'static str,
}

impl From<&BridgedUsage> for BridgedUsageOut {
    fn from(usage: &BridgedUsage) -> Self {
        let consumer = &usage.consumer;
        Self {
            from: HolderOut::from(&consumer.symbol),
            path: consumer.path.as_str().to_owned(),
            rule: consumer.rule.clone(),
            kind: consumer.kind,
            contract: consumer.contract.clone(),
            status: match usage.status {
                UsageStatus::Adapted => STATUS_ADAPTED,
                UsageStatus::NotTouched => STATUS_NOT_TOUCHED,
            },
        }
    }
}

/// A symbol whose usages a change can break, with those usages.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SymbolImpactOut {
    /// The symbol as the base scan has it.
    pub symbol: SymbolOut,
    /// `removed` or `changed`.
    pub cause: &'static str,
    /// For `changed`: `signature` and/or `visibility`.
    pub reasons: Vec<&'static str>,
    /// Whether the visibility got narrower.
    pub narrowed: bool,
    /// Its direct usages, cut to `compare.max_usages`.
    pub usages: ListedOut<UsageOut>,
    /// How many of the listed usages are not touched: the checklist.
    pub not_touched: usize,
    /// Of those, how many are only probable (often a hit by name alone).
    pub not_touched_probable: usize,
    /// The symbols that use it over a bridge rule, cut to `compare.max_usages`. They are not in
    /// `usages` and are counted apart.
    pub bridged: ListedOut<BridgedUsageOut>,
    /// How many of the listed bridge uses are not touched.
    pub not_touched_bridged: usize,
}

fn subject_parts(subject: &ImpactSubject) -> (&'static str, &[ChangeReason]) {
    match &subject.cause {
        ImpactCause::Removed => (CAUSE_REMOVED, &[]),
        ImpactCause::Changed(reasons) => (CAUSE_CHANGED, reasons),
        ImpactCause::Moved => (CAUSE_MOVED, &[]),
    }
}

impl From<&SymbolImpact> for SymbolImpactOut {
    fn from(impact: &SymbolImpact) -> Self {
        let (cause, reasons) = subject_parts(&impact.subject);
        Self {
            symbol: SymbolOut::from(&impact.subject.symbol),
            cause,
            reasons: reasons_out(reasons),
            narrowed: is_narrowed(reasons),
            usages: listed(&impact.usages),
            not_touched: impact.not_touched(),
            not_touched_probable: impact.not_touched_probable(),
            bridged: listed(&impact.bridged),
            not_touched_bridged: impact.not_touched_bridged(),
        }
    }
}

/// A critical symbol that a change touches.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CriticalOut {
    /// Id of the critical annotation.
    pub annotation: u64,
    /// Kind of the marked symbol.
    pub kind: &'static str,
    /// Its qualified name in the base scan.
    pub qualified_name: String,
    /// `removed`, `moved` or `changed`.
    pub outcome: &'static str,
}

impl From<&CriticalChange> for CriticalOut {
    fn from(change: &CriticalChange) -> Self {
        Self {
            annotation: change.annotation.get(),
            kind: change.kind.label(),
            qualified_name: change.name.as_str().to_owned(),
            outcome: match change.outcome {
                CriticalOutcome::Removed => OUTCOME_REMOVED,
                CriticalOutcome::Moved => OUTCOME_MOVED,
                CriticalOutcome::Changed => OUTCOME_CHANGED,
            },
        }
    }
}

/// A dependency between two layers that is new in the target scan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LayerEdgeOut {
    /// The depending layer.
    pub from: String,
    /// The layer it depends on.
    pub to: String,
    /// How many references are behind the edge.
    pub count: u32,
}

impl From<&LayerChange> for LayerEdgeOut {
    fn from(edge: &LayerChange) -> Self {
        Self {
            from: edge.from.as_str().to_owned(),
            to: edge.to.as_str().to_owned(),
            count: edge.count,
        }
    }
}

/// The layer rules the target breaks and the base did not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LayersOut {
    /// Edges that break the declared layering.
    pub new_violations: Vec<LayerEdgeOut>,
    /// Edges that lie on a dependency cycle.
    pub new_cycles: Vec<LayerEdgeOut>,
}

/// One reason behind a level (ADR 0291).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RiskReasonOut {
    /// `critical`, `layer_break`, `open_usages`, `many_callers`, `complexity`, `new_finding`,
    /// `untested` or `hotspot`.
    pub reason: &'static str,
    /// Whether the reason alone makes the symbol high.
    pub hard: bool,
    /// The number behind the reason: the usages not adapted or the callers; `None` for the others.
    pub count: Option<usize>,
}

impl From<&RiskReason> for RiskReasonOut {
    fn from(reason: &RiskReason) -> Self {
        Self {
            reason: reason.label(),
            hard: reason.is_hard(),
            count: match *reason {
                RiskReason::OpenUsages { open } => Some(open),
                RiskReason::ManyCallers { callers } => Some(callers),
                _ => None,
            },
        }
    }
}

/// The level of attention of one listed symbol (ADR 0291).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RiskOut {
    /// Id of the symbol as listed (the base one for a removed symbol).
    pub id: u64,
    /// Kind of the symbol.
    pub kind: &'static str,
    /// Fully qualified name.
    pub qualified_name: String,
    /// The list it is in: `added`, `removed`, `changed` or `moved`.
    pub cause: &'static str,
    /// `high`, `medium` or `routine`.
    pub level: &'static str,
    /// Whether the usages were read where they matter; if not, the level may be too low.
    pub usages_read: bool,
    /// The reasons, hard before soft.
    pub reasons: Vec<RiskReasonOut>,
}

impl From<&RiskedSymbol> for RiskOut {
    fn from(risked: &RiskedSymbol) -> Self {
        Self {
            id: risked.symbol.id.get(),
            kind: risked.symbol.kind.label(),
            qualified_name: risked.symbol.qualified_name.as_str().to_owned(),
            cause: match risked.cause {
                RiskCause::Added => CAUSE_ADDED,
                RiskCause::Removed => CAUSE_REMOVED,
                RiskCause::Changed => CAUSE_CHANGED,
                RiskCause::Moved => CAUSE_MOVED,
            },
            level: risked.assessment.level.label(),
            usages_read: risked.usages_read,
            reasons: risked
                .assessment
                .reasons
                .iter()
                .map(RiskReasonOut::from)
                .collect(),
        }
    }
}

/// The numbers at the head of the answer, counted over the listed entries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SummaryOut {
    /// Symbols the change touches in their signature, visibility or content, or removes.
    pub changed_symbols: usize,
    /// Of those, the public ones in the listed entries.
    pub public_symbols: usize,
    /// Listed usages that are certain; `None` without the impact.
    pub usages_certain: Option<usize>,
    /// Listed usages that are probable; `None` without the impact.
    pub usages_probable: Option<usize>,
    /// Listed usages that are not touched: the checklist; `None` without the impact.
    pub usages_not_touched: Option<usize>,
    /// Of those, the probable ones; `None` without the impact.
    pub usages_not_touched_probable: Option<usize>,
    /// Listed uses over a bridge rule, apart from the usages above; `None` without the impact.
    pub usages_bridged: Option<usize>,
    /// Of those, the ones not touched; `None` without the impact.
    pub usages_not_touched_bridged: Option<usize>,
}

/// The answer to a comparison of two scans of one project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ComparisonAnswer {
    /// Version of this format.
    pub schema: u32,
    /// Id of the project.
    pub project: u64,
    /// The older scan.
    pub base: ScanOut,
    /// The newer scan.
    pub target: ScanOut,
    /// Counts for the head of the answer.
    pub summary: SummaryOut,
    /// The level of attention and the reasons of every listed symbol (ADR 0291).
    pub risk: Vec<RiskOut>,
    /// Whether the reason `new_finding` was checked: both snapshots hold the findings that the
    /// step after the scan stored. If not, no symbol has that reason, which says nothing about
    /// findings.
    pub new_finding_checked: bool,
    /// Symbols only the target has.
    pub added: ListedOut<SymbolOut>,
    /// Symbols only the base has.
    pub removed: ListedOut<SymbolOut>,
    /// Symbols that changed in signature, visibility or content.
    pub changed: ListedOut<MatchedOut>,
    /// Symbols that have the same key in another file.
    pub moved: ListedOut<MatchedOut>,
    /// Critical symbols a change touches.
    pub critical: Vec<CriticalOut>,
    /// New layer violations and cycles.
    pub layers: LayersOut,
    /// The symbols whose usages a change can break; `None` for a plain comparison.
    pub impact: Option<ListedOut<SymbolImpactOut>>,
    /// The qualified names of the listed symbols that were only in an older of several chosen
    /// target snapshots (ADR 0278); empty for one target.
    pub in_between: Vec<String>,
    /// For each of them the snapshot of the newest target snapshot that has it, so the list can say
    /// where a row comes from (ADR 0278); symbols of the newest target are not named.
    pub in_between_from: BTreeMap<String, u64>,
    /// Whether any list was cut to its limit.
    pub is_cut: bool,
    /// Always `true`: only direct usages are known.
    pub direct_usages_only: bool,
    /// Key of the Fluent text that says what the comparison does not see.
    pub note_key: &'static str,
    /// That text, if the surface that answers has a language to say it in.
    pub note: Option<String>,
}

/// The changed symbols; a symbol of a content change alone carries its number of usages.
fn changed_listed(comparison: &ScanComparison) -> ListedOut<MatchedOut> {
    let mut out: ListedOut<MatchedOut> = listed(&comparison.changed);
    if let Some(impact) = &comparison.impact {
        for (item, matched) in out.items.iter_mut().zip(&comparison.changed.items) {
            item.usages = impact.content_usages.get(&matched.base.id).copied();
        }
    }
    out
}

fn edges(list: &[LayerChange]) -> Vec<LayerEdgeOut> {
    list.iter().map(LayerEdgeOut::from).collect()
}

/// How many listed bridge uses `wanted` takes; `None` without the impact.
fn bridged(comparison: &ScanComparison, wanted: fn(&BridgedUsage) -> bool) -> Option<usize> {
    comparison.impact.as_ref().map(|impact| {
        impact
            .symbols
            .items
            .iter()
            .flat_map(|one| one.bridged.items.iter())
            .filter(|usage| wanted(usage))
            .count()
    })
}

fn summary(comparison: &ScanComparison) -> SummaryOut {
    let public = |fact: &SymbolFact| fact.visibility == Some(Visibility::Public);
    let public_symbols = comparison
        .removed
        .items
        .iter()
        .filter(|f| public(f))
        .count()
        + comparison
            .changed
            .items
            .iter()
            .filter(|matched| public(&matched.base))
            .count();
    let usages = comparison.impact.as_ref().map(|impact| {
        impact
            .symbols
            .items
            .iter()
            .flat_map(|one| one.usages.items.iter())
    });
    let count = |wanted: fn(&ImpactUsage) -> bool| {
        usages
            .clone()
            .map(|all| all.filter(|usage| wanted(usage)).count())
    };
    SummaryOut {
        changed_symbols: comparison.removed.total + comparison.changed.total,
        public_symbols,
        usages_certain: count(|usage| !usage.reference.confidence.is_probable()),
        usages_probable: count(|usage| usage.reference.confidence.is_probable()),
        usages_not_touched: count(|usage| usage.status == UsageStatus::NotTouched),
        usages_not_touched_probable: count(|usage| {
            usage.status == UsageStatus::NotTouched && usage.reference.confidence.is_probable()
        }),
        usages_bridged: bridged(comparison, |_| true),
        usages_not_touched_bridged: bridged(comparison, |usage| {
            usage.status == UsageStatus::NotTouched
        }),
    }
}

impl ComparisonAnswer {
    /// The answer for `comparison`; `note` is the text that says what the comparison does not see,
    /// in the language of the surface that answers.
    #[must_use]
    pub fn new(comparison: &ScanComparison, note: Option<String>) -> Self {
        Self {
            schema: COMPARE_SCHEMA,
            project: comparison.project.get(),
            base: ScanOut::from(&comparison.base),
            target: ScanOut::from(&comparison.target),
            summary: summary(comparison),
            risk: comparison.risk.iter().map(RiskOut::from).collect(),
            new_finding_checked: comparison.new_finding_checked,
            added: listed(&comparison.added),
            removed: listed(&comparison.removed),
            changed: changed_listed(comparison),
            moved: listed(&comparison.moved),
            critical: comparison.critical.iter().map(CriticalOut::from).collect(),
            layers: LayersOut {
                new_violations: edges(&comparison.layers.new_violations),
                new_cycles: edges(&comparison.layers.new_cycles),
            },
            impact: comparison
                .impact
                .as_ref()
                .map(|impact| listed(&impact.symbols)),
            in_between: comparison.in_between.keys().cloned().collect(),
            in_between_from: comparison
                .in_between
                .iter()
                .map(|(name, snapshot)| (name.clone(), snapshot.get()))
                .collect(),
            is_cut: comparison.is_cut(),
            direct_usages_only: true,
            note_key: COMPARE_DIRECT_ONLY_NOTE,
            note,
        }
    }
}
