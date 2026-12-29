//! The usages that the changes of a comparison hit, read in the base scan (ADR 0097, decision 4).

use std::collections::{HashMap, HashSet};

use codeskimr_domain::{
    ChangeColumn, ChangeSort, Comparison, Direction, ImpactSubject, Matched, SnapshotId, SortKey,
    SymbolId, UsageQuery, sort_keyed, sorted_subjects,
};

use super::report::{
    BridgedUsage, Impact, ImpactUsage, ListWindow, Listed, SymbolImpact, UsageStatus,
};
use crate::bridge_uses::{BridgeNeighbour, neighbours};
use crate::bridges::BridgeView;
use crate::error::CodedError;
use crate::ports::{CodeIndex, UsageEntry, UsageIndex};

/// The target snapshots of a comparison: the newest one and, with several (ADR 0278), the one
/// each symbol of the combined state comes from, because a symbol id belongs to one snapshot.
#[derive(Debug, Clone)]
pub(super) struct TargetSnapshots {
    /// The newest target snapshot.
    pub newest: SnapshotId,
    /// The snapshot each symbol of the combined state comes from; a symbol that is not listed
    /// comes from the newest one.
    pub older: HashMap<SymbolId, SnapshotId>,
}

impl TargetSnapshots {
    /// The snapshot that holds the symbol with this id.
    fn holding(&self, symbol: SymbolId) -> SnapshotId {
        self.older.get(&symbol).copied().unwrap_or(self.newest)
    }
}

/// Only the references that point at the symbol itself are known and listed.
const DIRECT: u32 = 1;

/// Adapted if the symbol around the usage is touched itself, else on the checklist.
fn dress(entry: UsageEntry, touched: &HashSet<SymbolId>) -> ImpactUsage {
    let status = if touched.contains(&entry.from.id) {
        UsageStatus::Adapted
    } else {
        UsageStatus::NotTouched
    };
    ImpactUsage {
        from: entry.from,
        path: entry.path,
        reference: entry.reference,
        status,
        line_in_holder: None,
    }
}

/// Reads how far below the start of its holder each usage lies. The holders are read once, in one
/// lookup that skips everything but the first line (issue #1449). The line in the holder is an
/// addition to the usage: if the lookup fails, the usages are listed without it.
fn place_in_holders(index: &dyn CodeIndex, base: SnapshotId, items: &mut [ImpactUsage]) {
    let holders: Vec<SymbolId> = items
        .iter()
        .map(|usage| usage.from.id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let starts = index.symbol_start_lines(base, &holders).unwrap_or_default();
    for usage in items {
        usage.line_in_holder = starts
            .get(&usage.from.id)
            .and_then(|first| usage.reference.span.start().line.checked_sub(*first));
    }
}

/// The qualified names of the symbols that use `moved_to` in `target`: a usage of the old symbol
/// whose holder is among them has found the symbol in its new home (ADR 0225).
fn holders_in_target(
    usages: &dyn UsageIndex,
    target: SnapshotId,
    moved_to: SymbolId,
) -> Result<HashSet<String>, CodedError> {
    let query = UsageQuery {
        symbol: moved_to,
        direction: Direction::Incoming,
        depth: DIRECT,
        include_tests: true,
    };
    let page = usages.usages(target, &query, u32::MAX)?;
    Ok(page
        .entries
        .into_iter()
        .map(|entry| entry.from.qualified_name.as_str().to_owned())
        .collect())
}

/// The direct usages of one subject in `base`, as adapted or not touched. For a symbol that moved
/// by name and shape, a usage whose holder uses the symbol in `target` too is adapted.
fn usages_of(
    (usages, index): (&dyn UsageIndex, &dyn CodeIndex),
    (base, target): (SnapshotId, &TargetSnapshots),
    (subject, touched): (&ImpactSubject, &HashSet<SymbolId>),
    max_usages: u32,
) -> Result<Listed<ImpactUsage>, CodedError> {
    let still_used = match &subject.moved_to {
        Some(moved_to) => holders_in_target(usages, target.holding(moved_to.id), moved_to.id)?,
        None => HashSet::new(),
    };
    let query = UsageQuery {
        symbol: subject.symbol.id,
        direction: Direction::Incoming,
        depth: DIRECT,
        include_tests: true,
    };
    let page = usages.usages(base, &query, max_usages)?;
    let mut items: Vec<ImpactUsage> = page
        .entries
        .into_iter()
        .map(|entry| {
            let found = still_used.contains(entry.from.qualified_name.as_str());
            let mut usage = dress(entry, touched);
            if found {
                usage.status = UsageStatus::Adapted;
            }
            usage
        })
        .collect();
    place_in_holders(index, base, &mut items);
    Ok(Listed {
        total: page.total,
        items,
    })
}

/// The consumers of one subject over a bridge rule in `base`, as adapted or not touched.
fn bridged_of(
    (index, view): (&dyn CodeIndex, &BridgeView),
    base: SnapshotId,
    (subject, touched): (&ImpactSubject, &HashSet<SymbolId>),
    max_usages: u32,
) -> Result<Listed<BridgedUsage>, CodedError> {
    let (total, found) = neighbours(
        view,
        (index, base),
        (subject.symbol.id, Direction::Incoming),
        max_usages as usize,
    )?;
    let dress = |consumer: BridgeNeighbour| {
        let status = if touched.contains(&consumer.symbol.id) {
            UsageStatus::Adapted
        } else {
            UsageStatus::NotTouched
        };
        BridgedUsage { consumer, status }
    };
    Ok(Listed {
        total,
        items: found.into_iter().map(dress).collect(),
    })
}

/// Whether a symbol has a place that no change touches, found by the scan or declared by a bridge:
/// the symbol is on the checklist.
fn has_open_place(listed: &Listed<ImpactUsage>, bridged: &Listed<BridgedUsage>) -> bool {
    listed
        .items
        .iter()
        .any(|usage| usage.status == UsageStatus::NotTouched)
        || bridged
            .items
            .iter()
            .any(|usage| usage.status == UsageStatus::NotTouched)
}

/// Whether the symbol changed in its content alone, so that its usages cannot break.
fn content_only(matched: &Matched) -> bool {
    !matched.reasons.is_empty()
        && !matched
            .reasons
            .iter()
            .any(|reason| reason.can_break_usages())
}

/// How many direct usages the listed symbols have that changed in their content alone, read in
/// `base`. Only the symbols that are listed are read (the window).
fn content_counts(
    usages: &dyn UsageIndex,
    base: SnapshotId,
    (kept, window): (&Comparison, &ListWindow),
) -> Result<HashMap<SymbolId, usize>, CodedError> {
    let mut counts = HashMap::new();
    for matched in kept.changed.iter().skip(window.offset).take(window.limit) {
        if content_only(matched) {
            let query = UsageQuery {
                symbol: matched.base.id,
                direction: Direction::Incoming,
                depth: DIRECT,
                include_tests: true,
            };
            counts.insert(matched.base.id, usages.usages(base, &query, 0)?.total);
        }
    }
    Ok(counts)
}

/// The usages and the bridge places of one subject.
fn places_of(
    (usages, index, view): (&dyn UsageIndex, &dyn CodeIndex, &BridgeView),
    (base, target): (SnapshotId, &TargetSnapshots),
    (subject, touched, limit): (&ImpactSubject, &HashSet<SymbolId>, u32),
) -> Result<(Listed<ImpactUsage>, Listed<BridgedUsage>), CodedError> {
    let listed = usages_of((usages, index), (base, target), (subject, touched), limit)?;
    let bridged = bridged_of((index, view), base, (subject, touched), limit)?;
    Ok((listed, bridged))
}

/// The usages of one subject in `base`, as adapted or not touched, with those over a bridge rule;
/// `None` for a symbol without a place on the checklist if `only_open` asks for those alone.
fn impact_of(
    (usages, index, view): (&dyn UsageIndex, &dyn CodeIndex, &BridgeView),
    (base, target): (SnapshotId, &TargetSnapshots),
    (subject, touched): (ImpactSubject, &HashSet<SymbolId>),
    ask: &ImpactAsk<'_>,
) -> Result<Option<SymbolImpact>, CodedError> {
    let places = (&subject, touched, ask.window.usages);
    let (listed, bridged) = places_of((usages, index, view), (base, target), places)?;
    if ask.only_open && !has_open_place(&listed, &bridged) {
        return Ok(None);
    }
    Ok(Some(SymbolImpact {
        subject,
        usages: listed,
        bridged,
    }))
}

/// What the read of the impact is asked for beyond the filter.
#[derive(Debug, Clone, Copy)]
pub(super) struct ImpactAsk<'a> {
    /// The part of the list to return.
    pub window: &'a ListWindow,
    /// Keep only symbols with a place on the checklist.
    pub only_open: bool,
    /// How the symbols are sorted before the cut (ADR 0205).
    pub sort: Option<ChangeSort>,
}

/// The sort key of an impact that needs the usages: the number the column shows.
fn usage_key(impact: &SymbolImpact, column: ChangeColumn) -> SortKey {
    SortKey::Number(match column {
        ChangeColumn::Usages => impact.usages.total,
        _ => impact.not_touched(),
    })
}

/// The symbols of the impact sorted by a column of usages, and the window of them.
fn window_by_usages(
    symbols: Vec<SymbolImpact>,
    (sort, window): (ChangeSort, &ListWindow),
) -> Vec<SymbolImpact> {
    sort_keyed(symbols, sort.descending, |item| {
        Some(usage_key(item, sort.column))
    })
    .into_iter()
    .skip(window.offset)
    .take(window.limit)
    .collect()
}

/// The subjects in the order the sort asks for, if it does not need the usages.
fn ordered_subjects(kept: &Comparison, sort: Option<ChangeSort>) -> Vec<ImpactSubject> {
    let subjects = kept.impact_subjects();
    match sort {
        Some(one) if !one.column.needs_usages() => sorted_subjects(subjects, one),
        _ => subjects,
    }
}

/// The direct usages of the symbols whose usages a change can break, read in `base`. The symbols
/// are those of `kept`, the part of `whole` that the filter kept; `whole` tells which usages count
/// as adapted. With `only_open`, or a sort by a column of usages, every symbol is read before the
/// cut (a symbol without a place on the checklist is left out with `only_open` and the total
/// counts only the symbols that stay). Without them only the symbols that are listed are read.
///
/// # Errors
/// A coded failure of the `STO` group.
pub(super) fn read(
    (usages, index, view): (&dyn UsageIndex, &dyn CodeIndex, &BridgeView),
    (base, target): (SnapshotId, &TargetSnapshots),
    (whole, kept): (&Comparison, &Comparison),
    ask: ImpactAsk<'_>,
) -> Result<Impact, CodedError> {
    let (window, only_open, sort) = (ask.window, ask.only_open, ask.sort);
    let (ports, snapshots) = ((usages, index, view), (base, target));
    let touched = whole.touched_in_base();
    let by_usages = sort.is_some_and(|one| one.column.needs_usages());
    let subjects = ordered_subjects(kept, sort);
    let mut total = 0;
    let mut symbols = Vec::new();
    for subject in subjects {
        let listing = by_usages || (total >= window.offset && symbols.len() < window.limit);
        if !listing && !only_open {
            total += 1;
            continue;
        }
        let Some(item) = impact_of(ports, snapshots, (subject, &touched), &ask)? else {
            continue;
        };
        total += 1;
        if listing {
            symbols.push(item);
        }
    }
    if let Some(one) = sort.filter(|_| by_usages) {
        symbols = window_by_usages(symbols, (one, window));
    }
    Ok(Impact {
        symbols: Listed {
            total,
            items: symbols,
        },
        content_usages: content_counts(usages, base, (kept, window))?,
    })
}
