//! What a comparison of two scans answers (ADR 0097): the same result for the screen, the command
//! line and the agent.

use std::collections::{BTreeMap, HashMap};

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    AnnotationId, ChangeFilter, ChangeSort, ImpactSubject, LayerName, Matched, ProjectId,
    QualifiedName, Reference, RelativePath, SnapshotId, SymbolFact, SymbolId, SymbolKind,
};
use serde::Deserialize;

use super::risk::RiskedSymbol;
use crate::bridge_uses::BridgeNeighbour;
use crate::error::CodedError;
use crate::ports::{ScanEntry, SymbolLabel};

/// A list cut to a limit: the total tells how many there were before.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed<T> {
    /// How many entries there were before the cut.
    pub total: usize,
    /// The first entries, at most the limit.
    pub items: Vec<T>,
}

impl<T> Listed<T> {
    /// The first `limit` of `items`, with the total of all.
    #[must_use]
    pub fn cut(mut items: Vec<T>, limit: usize) -> Self {
        let total = items.len();
        items.truncate(limit);
        Self { total, items }
    }

    /// The entries from `offset` on, at most `limit` of them, with the total of all.
    #[must_use]
    pub fn window(items: Vec<T>, offset: usize, limit: usize) -> Self {
        let total = items.len();
        Self {
            total,
            items: items.into_iter().skip(offset).take(limit).collect(),
        }
    }

    /// Whether entries were left out.
    #[must_use]
    pub fn is_cut(&self) -> bool {
        self.total > self.items.len()
    }
}

/// Which part of the lists of a comparison is listed: every list of symbols from `offset` on, at
/// most `limit` entries, and at most `usages` usages per symbol whose usages a change can break.
/// A request without a window lists the first `compare.max_symbols` and `compare.max_usages`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListWindow {
    /// How many entries of each list are skipped.
    pub offset: usize,
    /// Most entries of one list.
    pub limit: usize,
    /// Most usages per symbol.
    pub usages: u32,
}

/// Which two scans of a project to compare. A snapshot left out is chosen: the target is the
/// newest scan, the base the scan before the target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComparisonRequest {
    /// The project.
    pub project: ProjectId,
    /// The older scan; `None` takes the one before the target.
    pub base: Option<SnapshotId>,
    /// The newer scan; `None` takes the newest.
    pub target: Option<SnapshotId>,
    /// More snapshots that form one target together with `target` (ADR 0278); empty for the
    /// comparison of two snapshots.
    pub more_targets: Vec<SnapshotId>,
    /// Keep only the symbols that an older one of the target snapshots has (ADR 0278).
    pub only_in_between: bool,
    /// Keep only the symbols whose state of the combined target comes from this one of the target
    /// snapshots (ADR 0278); it must be one of the targets.
    pub only_from: Option<SnapshotId>,
    /// Whether to read the usages of the symbols a change can break. Without them the answer is
    /// the plain comparison, which costs no usage reads.
    pub with_impact: bool,
    /// Which symbols of the difference to list; it is applied before the lists are cut to
    /// `compare.max_symbols` (#826).
    pub filter: ChangeFilter,
    /// Which part of the lists to list; `None` lists the first ones, as `compare.*` says.
    pub window: Option<ListWindow>,
    /// How the lists are sorted before they are cut (ADR 0205); `None` keeps the order of file,
    /// name and id.
    pub sort: Option<ChangeSort>,
}

impl CompareInput {
    /// The plain comparison of the snapshots `(base, target)` and `more_targets`, without a filter
    /// and in the default order; `None` takes the snapshot the input documents.
    #[must_use]
    pub fn between(
        project: u64,
        (base, target): (Option<u64>, Option<u64>),
        more_targets: Vec<u64>,
    ) -> Self {
        Self {
            project,
            base,
            target,
            more_targets,
            only_in_between: false,
            only_from: None,
            name: None,
            cause: None,
            kind: None,
            public_only: false,
            only_open: false,
            sort: None,
        }
    }

    /// The request this input asks for, with or without the usages the difference hits.
    ///
    /// # Errors
    /// `API-101` for a cause, a kind or a sort column that is not known.
    pub fn request(&self, with_impact: bool) -> Result<ComparisonRequest, CodedError> {
        Ok(ComparisonRequest {
            project: ProjectId::new(self.project),
            base: self.base.map(SnapshotId::new),
            target: self.target.map(SnapshotId::new),
            more_targets: self.more_snapshots(),
            only_in_between: self.only_in_between,
            only_from: self.only_from.map(SnapshotId::new),
            with_impact,
            filter: self.change_filter()?,
            window: None,
            sort: self
                .sort
                .as_ref()
                .map(|sort| change_sort(&sort.column, sort.descending))
                .transpose()?,
        })
    }

    /// The further target snapshots as ids (ADR 0278).
    #[must_use]
    pub fn more_snapshots(&self) -> Vec<SnapshotId> {
        self.more_targets
            .iter()
            .copied()
            .map(SnapshotId::new)
            .collect()
    }

    /// The filter the input names.
    ///
    /// # Errors
    /// `API-101` for a cause or a kind that is not known.
    pub fn change_filter(&self) -> Result<ChangeFilter, CodedError> {
        change_filter(FilterWanted {
            name: self.name.as_deref(),
            cause: self.cause.as_deref(),
            kind: self.kind.as_deref(),
            public_only: self.public_only,
            only_open: self.only_open,
        })
    }
}

/// The filter as a surface names it, in labels and text: `codeskimr change --match TEXT --cause ...`,
/// the tool `impact_of_diff` and the commands `scans.compare` and `scans.impact` take the same.
#[derive(Debug, Clone, Copy, Default)]
pub struct FilterWanted<'a> {
    /// Text that the qualified name contains, ignoring case.
    pub name: Option<&'a str>,
    /// `added`, `changed`, `removed` or `moved`.
    pub cause: Option<&'a str>,
    /// The kind of the symbol, such as `method` or `class`.
    pub kind: Option<&'a str>,
    /// Only symbols that are visible everywhere.
    pub public_only: bool,
    /// Only symbols with places no change touches (with the usages only).
    pub only_open: bool,
}

/// The filter of a request as the caller named it.
///
/// # Errors
/// `API-101` for a cause or a kind that is not known.
pub fn change_filter(wanted: FilterWanted<'_>) -> Result<ChangeFilter, CodedError> {
    let invalid = || CodedError::new(ErrorCode::RequestInvalid);
    Ok(ChangeFilter {
        name: wanted.name.unwrap_or_default().to_owned(),
        cause: wanted
            .cause
            .map(|text| text.parse().map_err(|_| invalid()))
            .transpose()?,
        kind: wanted
            .kind
            .map(|text| text.parse().map_err(|_| invalid()))
            .transpose()?,
        public_only: wanted.public_only,
        only_open: wanted.only_open,
    })
}

/// The sort of a request as the caller named it: a column of the lists and the direction.
///
/// # Errors
/// `API-101` for a column that is not known.
pub fn change_sort(column: &str, descending: bool) -> Result<ChangeSort, CodedError> {
    Ok(ChangeSort {
        column: column
            .parse()
            .map_err(|_| CodedError::new(ErrorCode::RequestInvalid))?,
        descending,
    })
}

/// Whether a usage sits in a symbol that the comparison changes, moves or removes itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsageStatus {
    /// The symbol around the usage is changed, moved or removed too: the usage is adapted.
    Adapted,
    /// The symbol around the usage is untouched: the usage is on the checklist.
    NotTouched,
}

/// One usage of a symbol of the base scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImpactUsage {
    /// The symbol that holds the usage, as the base scan has it.
    pub from: SymbolLabel,
    /// The file of the usage.
    pub path: RelativePath,
    /// The reference with its kind, place and confidence (sure or probable).
    pub reference: Reference,
    /// Adapted or not touched.
    pub status: UsageStatus,
    /// How many lines the usage lies below the first line of the symbol that holds it, in the
    /// base scan; `None` if the holder could not be read. The code of a holder that no change
    /// touched is the same in the newest scan, but it may stand on another line there.
    pub line_in_holder: Option<u32>,
}

/// A symbol of another language that uses a symbol of the base scan over a bridge rule (ADR 0126).
/// The project declared the link, no scan found it, so it has no confidence and is counted apart
/// from the sure and the probable usages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BridgedUsage {
    /// The consumer, the rule that links it and its file.
    pub consumer: BridgeNeighbour,
    /// Adapted or not touched, by the symbol of the consumer itself.
    pub status: UsageStatus,
}

/// The direct usages of one symbol that a change can break, in the base scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymbolImpact {
    /// The symbol and why its usages are looked at.
    pub subject: ImpactSubject,
    /// Its direct usages, cut to `compare.max_usages`.
    pub usages: Listed<ImpactUsage>,
    /// The symbols that use it over a bridge rule, cut to `compare.max_usages`.
    pub bridged: Listed<BridgedUsage>,
}

impl SymbolImpact {
    /// How many of the listed usages are not touched: the checklist.
    #[must_use]
    pub fn not_touched(&self) -> usize {
        self.usages
            .items
            .iter()
            .filter(|usage| usage.status == UsageStatus::NotTouched)
            .count()
    }

    /// How many of the not touched usages are only probable: often a hit by name alone.
    #[must_use]
    pub fn not_touched_probable(&self) -> usize {
        self.usages
            .items
            .iter()
            .filter(|usage| {
                usage.status == UsageStatus::NotTouched && usage.reference.confidence.is_probable()
            })
            .count()
    }

    /// How many of the listed bridge uses are not touched: places the scan cannot see.
    #[must_use]
    pub fn not_touched_bridged(&self) -> usize {
        self.bridged
            .items
            .iter()
            .filter(|usage| usage.status == UsageStatus::NotTouched)
            .count()
    }
}

/// The usages that the changes of a comparison hit. Only direct usages are known: calls by
/// reflection, in strings or from other repositories are not seen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Impact {
    /// The symbols whose usages can break, cut to `compare.max_symbols`.
    pub symbols: Listed<SymbolImpact>,
    /// How many direct usages the listed symbols have whose content alone changed, by their id in
    /// the base scan. It is for information only: those usages cannot break, so there is no
    /// checklist for them.
    pub content_usages: HashMap<SymbolId, usize>,
}

/// A dependency between two layers that is new in the target scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerChange {
    /// The depending layer.
    pub from: LayerName,
    /// The layer it depends on.
    pub to: LayerName,
    /// How many references are behind the edge in the target scan.
    pub count: u32,
}

/// The layer rules that the target breaks and the base did not.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LayerChanges {
    /// Edges that break the declared layering in the target and not in the base.
    pub new_violations: Vec<LayerChange>,
    /// Edges that lie on a dependency cycle in the target and not in the base.
    pub new_cycles: Vec<LayerChange>,
}

/// What happened to a symbol that carries a critical mark.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CriticalOutcome {
    /// It is gone.
    Removed,
    /// It is in another file now.
    Moved,
    /// Its signature, visibility or content changed.
    Changed,
}

/// A critical symbol that a change touches (ADR 0068).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CriticalChange {
    /// The critical annotation.
    pub annotation: AnnotationId,
    /// Kind of the marked symbol.
    pub kind: SymbolKind,
    /// Its qualified name in the base scan.
    pub name: QualifiedName,
    /// Its parameter types as written, which tell overloads apart.
    pub parameters: Vec<String>,
    /// What happened to it.
    pub outcome: CriticalOutcome,
}

/// The answer to a comparison of two scans of one project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanComparison {
    /// The project.
    pub project: ProjectId,
    /// The older scan.
    pub base: ScanEntry,
    /// The newer scan.
    pub target: ScanEntry,
    /// Symbols only the target has, cut to `compare.max_symbols`.
    pub added: Listed<SymbolFact>,
    /// Symbols only the base has, cut likewise.
    pub removed: Listed<SymbolFact>,
    /// Symbols that changed in signature, visibility or content, cut likewise.
    pub changed: Listed<Matched>,
    /// Symbols that have the same key in another file, cut likewise.
    pub moved: Listed<Matched>,
    /// Critical symbols a change touches, all of them.
    pub critical: Vec<CriticalChange>,
    /// New layer violations and cycles.
    pub layers: LayerChanges,
    /// The usages a change hits; `None` if the request did not ask for them.
    pub impact: Option<Impact>,
    /// The qualified names of the symbols of the list that are only in an older chosen snapshot
    /// and not in the newest one (ADR 0278), each with the newest snapshot that has it; empty for
    /// one target.
    pub in_between: BTreeMap<String, SnapshotId>,
    /// The level of attention and the reasons of every listed symbol (ADR 0291).
    pub risk: Vec<RiskedSymbol>,
    /// Whether the signal `new_finding` was checked: only the newest scan is, because the
    /// convention check reads the files of the project as they are now. If not, no symbol has the
    /// reason, and that does not say that no finding is new.
    pub new_finding_checked: bool,
}

impl ScanComparison {
    /// Whether any of the lists was cut to its limit.
    #[must_use]
    pub fn is_cut(&self) -> bool {
        self.added.is_cut()
            || self.removed.is_cut()
            || self.changed.is_cut()
            || self.moved.is_cut()
            || self.impact.as_ref().is_some_and(|impact| {
                impact.symbols.is_cut()
                    || impact.symbols.items.iter().any(|one| one.usages.is_cut())
            })
    }
}

/// The input of `scans.compare` and `scans.impact`. Without `base` and `target` the newest scan is
/// compared with the one before it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CompareInput {
    /// Id of the project.
    pub project: u64,
    /// Snapshot id of the older scan; the scan before the target if left out.
    #[serde(default)]
    pub base: Option<u64>,
    /// Snapshot id of the newer scan; the newest scan if left out.
    #[serde(default)]
    pub target: Option<u64>,
    /// More snapshots that form one target together with `target` (ADR 0278).
    #[serde(default)]
    pub more_targets: Vec<u64>,
    /// Only the symbols that an older one of the target snapshots has (ADR 0278).
    #[serde(default)]
    pub only_in_between: bool,
    /// Only the symbols whose state of the combined target comes from this snapshot, one of the
    /// targets (ADR 0278); `API-101` for one that is not.
    #[serde(default)]
    pub only_from: Option<u64>,
    /// Text that the qualified name contains, ignoring case (#826).
    #[serde(default)]
    pub name: Option<String>,
    /// `added`, `changed`, `removed` or `moved`: only the symbols to which this happened.
    #[serde(default)]
    pub cause: Option<String>,
    /// Only symbols of this kind, such as `method` or `class`.
    #[serde(default)]
    pub kind: Option<String>,
    /// Only symbols that are visible everywhere.
    #[serde(default)]
    pub public_only: bool,
    /// Only symbols with places that no change touches; counts in the usages of `scans.impact`.
    #[serde(default)]
    pub only_open: bool,
    /// How the lists are sorted before they are cut to the window (ADR 0205); the order of file,
    /// name and id if left out.
    #[serde(default)]
    pub sort: Option<CompareSort>,
}

/// The sort of `scans.compare` and `scans.impact`: a column and the direction.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CompareSort {
    /// `change`, `symbol`, `owner`, `code`, `path`, `visibility`, `usages` or `state`; another
    /// word is `API-101`.
    pub column: String,
    /// Largest value (or last text) first.
    #[serde(default)]
    pub descending: bool,
}
