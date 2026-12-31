//! The comparison of two scans and the impact of the difference: one use case for the screen, the
//! command line and the agent (ADR 0097).
//!
//! The use case reads two retained snapshots of one project through ports. Each read is one short
//! read transaction of its own, so a running scan is never blocked; after the reads the use case
//! checks once more that both scans are still retained, so a scan that retention removed in
//! between is reported as `CMP-201` and never as a half answer.

pub mod base;
pub mod base_request;
mod breakers;
mod combine;
mod complexity;
mod critical;
mod findings;
mod impact;
mod layers;
pub mod metrics;
mod metrics_wire;
pub mod report;
pub mod risk;
mod select;
use select::Order;
pub mod snapshots;
mod unreached;
mod wire;

use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    AnnotationKind, Comparison, ProjectId, RiskRules, SnapshotId, SymbolFact, compare_symbols,
};

use crate::bridge_uses::BridgeSource;
use crate::config::Compare;
pub use crate::consts::CROSSING_INTO_POOR;
use crate::error::CodedError;
use crate::ports::{
    AnnotationFilter, AnnotationStore, CodeIndex, ComparisonSource, HotFiles, ScanEntry,
    UnreachedSymbols, UsageIndex,
};
use crate::ports::{FindingPlace, NewFindings};
pub use base::{BaseAnswer, BaseKind, resolve_base};
pub use base_request::BaseRequest;
pub use metrics::{MetricComparison, MetricRules, MetricSorts, MetricsRequest};
pub use metrics_wire::{
    MetricChangeOut, MetricsAnswer, MetricsInput, MetricsWanted, MoveOut, metrics_request,
};
pub use report::{
    BridgedUsage, CompareInput, CompareSort, ComparisonRequest, CriticalChange, CriticalOutcome,
    FilterWanted, Impact, ImpactUsage, LayerChange, LayerChanges, ListWindow, Listed,
    ScanComparison, SymbolImpact, UsageStatus, change_filter, change_sort,
};
pub use risk::{RiskCause, RiskedSymbol};
pub use snapshots::{SnapshotLanguageOut, SnapshotListAnswer, SnapshotOut, snapshot_list};
pub use wire::{
    BridgedUsageOut, ComparisonAnswer, CriticalOut, HolderOut, LayerEdgeOut, LayersOut, ListedOut,
    MatchedOut, RiskOut, RiskReasonOut, ScanListAnswer, ScanOut, StepOut, SummaryOut,
    SymbolImpactOut, SymbolOut, UsageOut,
};

/// The limits of the lists of a comparison (`compare.*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompareLimits {
    /// Most entries of one list of symbols.
    pub max_symbols: usize,
    /// Most usages listed per symbol.
    pub max_usages: u32,
    /// The thresholds of the level of attention (ADR 0291).
    pub risk: RiskRules,
}

impl CompareLimits {
    /// The first entries of every list, as many as the limits say.
    #[must_use]
    pub const fn first_window(&self) -> ListWindow {
        ListWindow {
            offset: 0,
            limit: self.max_symbols,
            usages: self.max_usages,
        }
    }
}

impl From<&Compare> for CompareLimits {
    fn from(compare: &Compare) -> Self {
        Self {
            max_symbols: usize::try_from(compare.max_symbols).unwrap_or(usize::MAX),
            max_usages: compare.max_usages,
            risk: RiskRules {
                many_callers: usize::try_from(compare.risk_many_callers).unwrap_or(usize::MAX),
                soft_for_medium: usize::try_from(compare.risk_soft_for_medium)
                    .unwrap_or(usize::MAX),
            },
        }
    }
}

/// The ports the comparison reads through.
#[derive(Clone)]
pub struct ComparePorts {
    /// The retained scans of a project and the layer graph of each.
    pub index: Arc<dyn CodeIndex>,
    /// The symbols and the naming rules of a retained snapshot.
    pub source: Arc<dyn ComparisonSource>,
    /// The usages in a retained snapshot.
    pub usages: Arc<dyn UsageIndex>,
    /// The critical marks of the project.
    pub annotations: Arc<dyn AnnotationStore>,
    /// The bridges of the project: who uses a changed symbol over a bridge rule (ADR 0126).
    pub bridges: Arc<dyn BridgeSource>,
    /// The files that are hotspots now, for the level of attention (ADR 0291).
    pub hot: Arc<dyn HotFiles>,
    /// The symbols no test reaches, for the level of attention (ADR 0291).
    pub reach: Arc<dyn UnreachedSymbols>,
    /// The findings of the convention check that a scan stored (ADR 0291).
    pub findings: Arc<dyn NewFindings>,
}

/// What the surfaces ask: the comparison of two scans. [`ScanComparer`] answers it; a surface
/// that only needs the answer takes this trait, so a test can stand in for the stores.
pub trait ScanDiffs: Send + Sync {
    /// Compares the scans the request names; see [`ScanComparer::compare`].
    ///
    /// # Errors
    /// `CMP-201`, `CMP-101`, `CMP-301` or a failure of the `STO` group.
    fn compare(&self, request: &ComparisonRequest) -> Result<ScanComparison, CodedError>;

    /// Compares the metrics of the objects of two scans; see [`ScanComparer::compare_metrics`].
    ///
    /// # Errors
    /// `CMP-201`, `CMP-101`, `CMP-301` or a failure of the `STO` group.
    fn compare_metrics(&self, request: &MetricsRequest) -> Result<MetricComparison, CodedError>;
}

impl ScanDiffs for ScanComparer {
    fn compare(&self, request: &ComparisonRequest) -> Result<ScanComparison, CodedError> {
        Self::compare(self, request)
    }

    fn compare_metrics(&self, request: &MetricsRequest) -> Result<MetricComparison, CodedError> {
        Self::compare_metrics(self, request)
    }
}

/// Lists the scans of one work anew (ADR 0315).
pub type Listing<'a> = dyn Fn() -> Result<Vec<ScanEntry>, CodedError> + 'a;

/// Compares two retained scans of a project and lists what the difference hits.
pub struct ScanComparer {
    ports: ComparePorts,
    limits: CompareLimits,
    rules: MetricRules,
    /// The hot files as they were read for the newest snapshot of a project: a review reads the
    /// comparison page by page, and the hot files do not change between the pages.
    hot_cache: Mutex<Option<HotCache>>,
    /// The complex symbols of the pair of snapshots that was compared last, for the same reason.
    complex_cache: Mutex<Option<complexity::ComplexCache>>,
    /// The places of the new findings of the pair of snapshots that was judged last.
    findings_cache: Mutex<Option<findings::FindingsCache>>,
    /// The symbols with a new layer dependency of the snapshot that was judged last.
    breakers_cache: Mutex<Option<breakers::BreakersCache>>,
    /// The symbols no test reaches in the newest target that was compared last.
    unreached_cache: Mutex<Option<unreached::UnreachedCache>>,
}

/// The hot files of a project at the time of its newest snapshot.
struct HotCache {
    project: ProjectId,
    newest: SnapshotId,
    paths: Arc<HashSet<String>>,
}

impl ScanComparer {
    /// A use case over the ports and the limits of `compare.*`.
    #[must_use]
    pub const fn new(ports: ComparePorts, limits: CompareLimits, rules: MetricRules) -> Self {
        Self {
            ports,
            limits,
            rules,
            hot_cache: Mutex::new(None),
            complex_cache: Mutex::new(None),
            breakers_cache: Mutex::new(None),
            findings_cache: Mutex::new(None),
            unreached_cache: Mutex::new(None),
        }
    }

    /// The hot files of the project, read again only after a newer snapshot was written.
    fn hot_files(&self, project: ProjectId) -> Result<Arc<HashSet<String>>, CodedError> {
        let history = self.ports.index.scan_history(project)?;
        let newest = history
            .iter()
            .filter(|entry| !entry.base_scan)
            .map(|entry| entry.snapshot)
            .max();
        let mut cache = self
            .hot_cache
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let same = |held: &HotCache| held.project == project && Some(held.newest) == newest;
        if let Some(held) = cache.as_ref().filter(|held| same(held)) {
            return Ok(held.paths.clone());
        }
        let paths = Arc::new(self.ports.hot.hot_paths(project)?);
        if let Some(newest) = newest {
            *cache = Some(HotCache {
                project,
                newest,
                paths: paths.clone(),
            });
        }
        Ok(paths)
    }

    /// Compares the two scans the request names (or the newest and the one before it) and, if
    /// the request asks for it, lists the direct usages in the base scan of every symbol a
    /// change can break, as adapted or not touched.
    ///
    /// # Errors
    /// `API-101` for the filter in between without further targets, `CMP-201` if a scan is not
    /// retained or there is no scan to compare with, `CMP-101` if the base is not older than the
    /// target, `CMP-301` if the scans used different naming rules (a full scan makes them
    /// comparable), or a failure of the `STO` group.
    pub fn compare(&self, request: &ComparisonRequest) -> Result<ScanComparison, CodedError> {
        let history = self.ports.index.scan_history(request.project)?;
        self.compare_in(request, &history, None)
    }

    /// As [`Self::compare`], but the scans to choose from are `history` (newest first) instead of
    /// the history of the project: the states of one work are no part of it (ADR 0315). `again`
    /// lists them anew; it tells at the end whether retention removed one in the meantime.
    ///
    /// # Errors
    /// As [`Self::compare`].
    pub fn compare_among(
        &self,
        request: &ComparisonRequest,
        history: &[ScanEntry],
        again: &Listing<'_>,
    ) -> Result<ScanComparison, CodedError> {
        self.compare_in(request, history, Some(again))
    }

    /// The base and the targets the request names, from `history` (see [`Self::compare_in`]).
    fn choose_valid(
        &self,
        request: &ComparisonRequest,
        history: &[ScanEntry],
        among: Option<&Listing<'_>>,
    ) -> Result<(ScanEntry, Vec<ScanEntry>), CodedError> {
        if request.only_in_between && request.more_targets.is_empty() {
            return Err(CodedError::new(ErrorCode::RequestInvalid));
        }
        let rank = if among.is_some() {
            Order::ByPosition
        } else {
            Order::BySnapshot
        };
        let (base, targets) = self.choose_in(request, history, rank)?;
        if request
            .only_from
            .is_some_and(|from| !targets.iter().any(|entry| entry.snapshot == from))
        {
            return Err(CodedError::new(ErrorCode::RequestInvalid));
        }
        Ok((base, targets))
    }

    /// The comparison of the scans of `history`; `among` tells that they are no history of the
    /// project, so that the check that retention kept them reads no history of the project.
    fn compare_in(
        &self,
        request: &ComparisonRequest,
        history: &[ScanEntry],
        among: Option<&Listing<'_>>,
    ) -> Result<ScanComparison, CodedError> {
        let (base, targets) = self.choose_valid(request, history, among)?;
        let target = targets.first().cloned().ok_or_else(select::no_scan)?;
        let combined = self.combined_target(&targets)?;
        let comparison = compare_symbols(
            &self.ports.source.comparison_facts(base.snapshot)?,
            &combined.facts,
        );
        let kept = kept_part(request, &comparison, (&combined, &targets));
        let window = request.window.unwrap_or_else(|| self.limits.first_window());
        let origins = combined.snapshots_of(&targets);
        let impact = self.impact_of(request, (&base, &origins), (&comparison, &kept), &window)?;
        let layers = self.layer_changes(base.snapshot, target.snapshot)?;
        let critical = self.critical(request.project, &comparison)?;
        let snapshots = targets.iter().map(|entry| entry.snapshot);
        self.check_retained(request.project, among, snapshots.chain([base.snapshot]))?;
        let in_between = in_between_origins(&combined, &comparison, &targets);
        let sources = self.risk_facts(
            request.project,
            (base.snapshot, &targets),
            (&layers, &comparison),
        )?;
        Ok(answer(
            request.project,
            (base, target),
            (kept, &window),
            (layers, critical, impact, in_between),
            &sources.judging(&self.limits.risk, &combined.in_between),
        ))
    }

    /// The hot files, the complex symbols and the symbols no test reaches that the level of
    /// attention is judged by.
    fn risk_facts(
        &self,
        project: ProjectId,
        (base, targets): (SnapshotId, &[ScanEntry]),
        (layers, comparison): (&LayerChanges, &Comparison),
    ) -> Result<risk::RiskSources, CodedError> {
        let snapshots: Vec<SnapshotId> = targets.iter().map(|entry| entry.snapshot).collect();
        let newest = targets.first().map(|entry| entry.snapshot);
        Ok(risk::RiskSources {
            hot: self.hot_files(project)?,
            complex: self.complex_between(base, &snapshots)?,
            unreached: newest.map_or(Ok(None), |snapshot| self.unreached_in(snapshot))?,
            findings: newest.map_or(Ok(None), |snapshot| self.findings_between(base, snapshot))?,
            breakers: newest.map_or_else(
                || Ok(breakers::BreakingSymbols::default()),
                |snapshot| self.breakers_in(snapshot, layers, breakers::candidates(comparison)),
            )?,
        })
    }

    /// The symbols of the chosen target snapshots as one state (ADR 0278), newest first.
    fn combined_target(&self, targets: &[ScanEntry]) -> Result<combine::Combined, CodedError> {
        let lists = targets
            .iter()
            .map(|entry| self.ports.source.comparison_facts(entry.snapshot))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(combine::combine(lists))
    }

    /// The usages a change hits, if the request asks for them. They are read in the base snapshot;
    /// a symbol that moved is looked up in the target snapshot it comes from (ADR 0278).
    fn impact_of(
        &self,
        request: &ComparisonRequest,
        (base, targets): (&ScanEntry, &impact::TargetSnapshots),
        (comparison, kept): (&Comparison, &Comparison),
        window: &ListWindow,
    ) -> Result<Option<Impact>, CodedError> {
        if !request.with_impact {
            return Ok(None);
        }
        let view = self.ports.bridges.view_of(request.project, base.snapshot)?;
        impact::read(
            (&*self.ports.usages, &*self.ports.index, &view),
            (base.snapshot, targets),
            (comparison, kept),
            impact::ImpactAsk {
                window,
                only_open: request.filter.only_open,
                sort: request.sort,
            },
        )
        .map(Some)
    }

    /// `CMP-301` unless both scans named their symbols by the same rules.
    fn check_rules(&self, base: SnapshotId, target: SnapshotId) -> Result<(), CodedError> {
        let rules = |snapshot| self.ports.source.snapshot_naming_rules(snapshot);
        select::same_rules(rules(base)?.as_deref(), rules(target)?.as_deref())
    }

    /// The new layer violations and cycles of the target against the base.
    fn layer_changes(
        &self,
        base: SnapshotId,
        target: SnapshotId,
    ) -> Result<LayerChanges, CodedError> {
        Ok(layers::changes(
            &self.ports.index.layer_edges(base)?,
            &self.ports.index.layer_edges(target)?,
        ))
    }

    /// The critical symbols the comparison touches.
    fn critical(
        &self,
        project: ProjectId,
        comparison: &Comparison,
    ) -> Result<Vec<CriticalChange>, CodedError> {
        let marks = self.ports.annotations.list_annotations(&AnnotationFilter {
            project,
            target: None,
            kind: Some(AnnotationKind::Critical),
        })?;
        Ok(critical::touched(&marks, comparison))
    }

    /// `CMP-201` if retention removed one of the snapshots while they were read: the history of the
    /// project is read again, or the scans of the work are listed anew (`among`).
    fn check_retained(
        &self,
        project: ProjectId,
        among: Option<&Listing<'_>>,
        snapshots: impl Iterator<Item = SnapshotId>,
    ) -> Result<(), CodedError> {
        if let Some(again) = among {
            return Self::still_retained(&again()?, snapshots);
        }
        Self::still_retained(&self.ports.index.scan_history(project)?, snapshots)
    }

    /// `CMP-201` if retention removed one of the snapshots while they were read.
    fn still_retained(
        history: &[ScanEntry],
        snapshots: impl Iterator<Item = SnapshotId>,
    ) -> Result<(), CodedError> {
        let kept = |wanted: SnapshotId| history.iter().any(|entry| entry.snapshot == wanted);
        if snapshots.into_iter().all(kept) {
            Ok(())
        } else {
            Err(CodedError::new(ErrorCode::SnapshotNotFound))
        }
    }
}

/// The part of the difference the filter and the sort keep; with `only_in_between` only the symbols
/// that an older one of the target snapshots has (ADR 0278).
fn kept_part(
    request: &ComparisonRequest,
    comparison: &Comparison,
    (combined, targets): (&combine::Combined, &[ScanEntry]),
) -> Comparison {
    let mut filtered = comparison.filtered(&request.filter);
    if request.only_in_between {
        let between = |fact: &SymbolFact| combined.in_between.contains(&fact.identity());
        keep_targets(&mut filtered, between);
    }
    if let Some(from) = request.only_from {
        let comes_from = |fact: &SymbolFact| combined.snapshot_of(fact, targets) == Some(from);
        keep_targets(&mut filtered, comes_from);
    }
    match request.sort {
        Some(sort) => filtered.sorted(sort),
        None => filtered,
    }
}

/// Keeps of the lists only the symbols of the target side that `keep` accepts; a removed symbol
/// has none, so the list of the removed ones is emptied.
fn keep_targets(comparison: &mut Comparison, keep: impl Fn(&SymbolFact) -> bool) {
    comparison.added.retain(&keep);
    comparison.removed.clear();
    comparison.changed.retain(|matched| keep(&matched.target));
    comparison.moved.retain(|matched| keep(&matched.target));
}

/// The names of the symbols of the comparison that were only in between, each with the snapshot it
/// comes from (ADR 0278).
fn in_between_origins(
    combined: &combine::Combined,
    comparison: &Comparison,
    targets: &[ScanEntry],
) -> BTreeMap<String, SnapshotId> {
    let symbols = comparison
        .added
        .iter()
        .chain(comparison.changed.iter().map(|matched| &matched.target));
    symbols
        .filter(|fact| combined.in_between.contains(&fact.identity()))
        .filter_map(|fact| {
            let snapshot = combined.snapshot_of(fact, targets)?;
            Some((fact.qualified_name.as_str().to_owned(), snapshot))
        })
        .collect()
}

/// The answer over the symbols the filter kept, with every list cut to the window.
fn answer(
    project: ProjectId,
    (base, target): (ScanEntry, ScanEntry),
    (comparison, window): (Comparison, &ListWindow),
    (layers, critical, impact, in_between): (
        LayerChanges,
        Vec<CriticalChange>,
        Option<Impact>,
        BTreeMap<String, SnapshotId>,
    ),
    judging: &risk::Judging<'_>,
) -> ScanComparison {
    let ListWindow { offset, limit, .. } = *window;
    let mut answer = ScanComparison {
        project,
        base,
        target,
        added: Listed::window(comparison.added, offset, limit),
        removed: Listed::window(comparison.removed, offset, limit),
        changed: Listed::window(comparison.changed, offset, limit),
        moved: Listed::window(comparison.moved, offset, limit),
        critical,
        layers,
        impact,
        in_between,
        risk: Vec::new(),
        new_finding_checked: judging.findings.is_some(),
    };
    keep_listed_origins(&mut answer);
    answer.risk = risk::rank(&answer, judging);
    answer
}

/// Leaves in `in_between` only the symbols that stand in the listed rows: the surfaces need the
/// origin of a row they show, and a long range of snapshots would otherwise name every symbol of
/// the whole comparison.
fn keep_listed_origins(answer: &mut ScanComparison) {
    let listed: HashSet<&str> = answer
        .added
        .items
        .iter()
        .chain(answer.changed.items.iter().map(|matched| &matched.target))
        .map(|fact| fact.qualified_name.as_str())
        .collect();
    answer
        .in_between
        .retain(|name, _| listed.contains(name.as_str()));
}

/// No stored findings are available: no symbol has a new finding, and the answer says that the
/// signal was not checked.
pub struct NoFindings;

impl NewFindings for NoFindings {
    fn places(&self, _: SnapshotId) -> Result<Option<HashSet<FindingPlace>>, CodedError> {
        Ok(None)
    }
}

/// The reach of the tests is not known: for a comparison that has no counted reach to read, so no
/// symbol is called untested.
pub struct NoUnreached;

impl UnreachedSymbols for NoUnreached {
    fn unreached(
        &self,
        _: SnapshotId,
    ) -> Result<Option<HashSet<codeskimr_domain::SymbolId>>, CodedError> {
        Ok(None)
    }
}

/// No file is a hotspot: for a comparison that has no history to read.
pub struct NoHotFiles;

impl HotFiles for NoHotFiles {
    fn hot_paths(&self, _: ProjectId) -> Result<HashSet<String>, CodedError> {
        Ok(HashSet::new())
    }
}
