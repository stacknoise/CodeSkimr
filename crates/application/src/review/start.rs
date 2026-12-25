//! Making a review from a comparison (ADR 0291): the symbols that the comparison lists become the
//! items, the ones that need the most attention first.
//!
//! The rules in short:
//! - **Added, changed and moved symbols are items.** A removed symbol has no state to look at; the
//!   tab "Impact" shows what it leaves behind.
//! - **The order is the level of attention** (high, medium, routine); inside a level the order of
//!   the comparison stays.
//! - **Every page of the comparison is read**, so a long list is not cut to the window of a screen.

use std::collections::HashSet;

use codeskimr_domain::{
    AnnotationTarget, ItemTarget, RelativePath, ReviewScope, SnapshotId, signature_parameters,
};

use crate::compare::{
    ComparisonRequest, ListWindow, RiskCause, RiskedSymbol, ScanComparison, ScanDiffs,
};
use crate::error::CodedError;

/// What a comparison gives a review: its scope and the symbols to look at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Started {
    /// The scope: the compared snapshots.
    pub scope: ReviewScope,
    /// The symbols, the ones that need the most attention first.
    pub items: Vec<ItemTarget>,
}

/// The items that one page of a comparison lists, in the order of the page.
#[must_use]
pub fn items_of(risk: &[RiskedSymbol]) -> Vec<(ItemTarget, codeskimr_domain::RiskLevel)> {
    risk.iter()
        .filter(|risked| risked.cause != RiskCause::Removed)
        .map(|risked| {
            let symbol = &risked.symbol;
            let target = AnnotationTarget {
                kind: symbol.kind,
                name: symbol.qualified_name.clone(),
                parameters: symbol
                    .signature
                    .as_deref()
                    .map(signature_parameters)
                    .unwrap_or_default(),
            };
            (ItemTarget::Symbol(target), risked.assessment.level)
        })
        .collect()
}

/// Whether one of the lists of the comparison has entries beyond the page that starts at `offset`.
fn has_more_pages(comparison: &ScanComparison, offset: usize) -> bool {
    let beyond = |total: usize, listed: usize| offset + listed < total;
    beyond(comparison.added.total, comparison.added.items.len())
        || beyond(comparison.changed.total, comparison.changed.items.len())
        || beyond(comparison.moved.total, comparison.moved.items.len())
}

/// Reads every page of the comparison and makes the scope and the items of a review. `first` is the
/// first page: the size of a page and how many usages per symbol are read, which decide the level of
/// a symbol whose interface changed.
///
/// # Errors
/// `CMP-201`, `CMP-101`, `CMP-301` or a failure of the `STO` group.
pub fn collect(
    comparer: &dyn ScanDiffs,
    request: &ComparisonRequest,
    first: ListWindow,
) -> Result<Started, CodedError> {
    let mut leveled = Vec::new();
    let mut seen = HashSet::new();
    let mut offset = 0;
    let (base, target) = loop {
        let mut next = request.clone();
        next.window = Some(ListWindow { offset, ..first });
        let comparison = comparer.compare(&next)?;
        for (target, level) in items_of(&comparison.risk) {
            if seen.insert(target.clone()) {
                leveled.push((target, level));
            }
        }
        if !has_more_pages(&comparison, offset) {
            break (comparison.base.snapshot, comparison.target.snapshot);
        }
        offset += first.limit;
    };
    leveled.sort_by_key(|(_, level)| std::cmp::Reverse(*level));
    Ok(Started {
        scope: scope_of(request, (base, target)),
        items: leveled.into_iter().map(|(target, _)| target).collect(),
    })
}

/// The scope of a review: the base, and the target snapshots with the newest last.
fn scope_of(request: &ComparisonRequest, (base, target): (SnapshotId, SnapshotId)) -> ReviewScope {
    let mut targets: Vec<SnapshotId> = request.more_targets.clone();
    targets.push(target);
    targets.sort();
    targets.dedup();
    ReviewScope {
        base,
        targets,
        base_label: None,
        target_label: None,
    }
}

/// The file items a caller names: paths of changed files that have no symbol (a workflow, a
/// setting, a lock file). A path is only looked up by its text in the files of a snapshot and never
/// read from disk, so one that names no file of the project shows as gone.
///
/// # Errors
/// `API-101` for an empty path.
pub fn file_items(paths: &[String]) -> Result<Vec<ItemTarget>, CodedError> {
    paths
        .iter()
        .map(|path| {
            RelativePath::new(path)
                .map(ItemTarget::File)
                .map_err(|_| CodedError::new(codeskimr_codes::ErrorCode::RequestInvalid))
        })
        .collect()
}
