//! The sort of a comparison (ADR 0205): the lists of a difference are sorted by a column before
//! they are cut to their window, so a sort shows the top of all symbols and not of the first ones.

use std::cmp::Ordering;

use crate::compare::{ChangeReason, Comparison, ImpactCause, ImpactSubject, Matched, SymbolFact};
use crate::consts::{
    CAUSE_RANK_MOVED, FIGURE_SIGN_BIT, MEMBER_ARROW_SEPARATOR, METRIC_COLUMN_CHANGE,
    METRIC_COLUMN_FILE, METRIC_COLUMN_METRIC, METRIC_COLUMN_OBJECT, METRIC_COLUMN_OWNER,
    METRIC_COLUMN_VALUES, MODULE_NAME_SEPARATOR, NAME_SEPARATOR_TEXT, REASON_RANK_CONTENT,
    REASON_RANK_VALUE, REASON_RANK_VISIBILITY, SORT_COLUMN_CHANGE, SORT_COLUMN_CODE,
    SORT_COLUMN_OWNER, SORT_COLUMN_PATH, SORT_COLUMN_STATE, SORT_COLUMN_SYMBOL, SORT_COLUMN_USAGES,
    SORT_COLUMN_VISIBILITY,
};
use crate::metric::MetricKind;
use crate::metric_change::{MetricChange, MetricMove, MoveDirection};
use crate::text_order::{TextKey, text_key};
use crate::vocabulary::labeled_enum;

labeled_enum!(
    /// The columns of the lists of a comparison that can be sorted on the server.
    ChangeColumn {
        /// What happened to the symbol, and why.
        Change => SORT_COLUMN_CHANGE,
        /// The name of the symbol itself, then its whole name.
        Symbol => SORT_COLUMN_SYMBOL,
        /// The owner: the qualified name without the name of the symbol itself.
        Owner => SORT_COLUMN_OWNER,
        /// The signature as written.
        Code => SORT_COLUMN_CODE,
        /// The file.
        Path => SORT_COLUMN_PATH,
        /// The visibility.
        Visibility => SORT_COLUMN_VISIBILITY,
        /// The direct usages of the symbol (impact only).
        Usages => SORT_COLUMN_USAGES,
        /// The places no change touches (impact only).
        State => SORT_COLUMN_STATE,
    }
);

impl ChangeColumn {
    /// Whether the column needs the usages of every symbol read before the cut.
    #[must_use]
    pub const fn needs_usages(self) -> bool {
        matches!(self, Self::Usages | Self::State)
    }
}

/// How the lists of a comparison are sorted: by this column, from the smallest or the largest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChangeSort {
    /// The column to sort by.
    pub column: ChangeColumn,
    /// Largest value (or last text) first.
    pub descending: bool,
}

/// What a row holds in a column; a row without a value comes last in either direction.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum SortKey {
    /// A text, compared like the browser does (case, marks, digits by value).
    Text(TextKey),
    /// A name: the symbol itself first, then the whole name.
    Name(TextKey, TextKey),
    /// A figure or a rank.
    Number(usize),
    /// A figure with a fraction, as bits that compare like the figure (see `SortKey::figure`).
    Figure(u64),
}

impl SortKey {
    /// The key of a figure with a fraction: the bits of the figure, turned so that they compare
    /// like the figure does (the total order of `f64::total_cmp`).
    #[must_use]
    pub fn figure(value: f64) -> Self {
        let bits = value.to_bits();
        Self::Figure(if bits & FIGURE_SIGN_BIT == 0 {
            bits | FIGURE_SIGN_BIT
        } else {
            !bits
        })
    }
}

/// Where a qualified name is cut: the part after the last separator is the symbol itself.
fn cut_of(name: &str) -> Option<(usize, usize)> {
    let separators = [
        MODULE_NAME_SEPARATOR,
        MEMBER_ARROW_SEPARATOR,
        NAME_SEPARATOR_TEXT,
    ];
    separators
        .iter()
        .filter_map(|separator| name.rfind(*separator).map(|at| (at, separator.len())))
        .max_by_key(|(at, _)| *at)
}

/// The name of the symbol itself: the part of a qualified name after its last separator.
#[must_use]
pub fn short_of(name: &str) -> &str {
    cut_of(name).map_or(name, |(at, length)| &name[at + length..])
}

/// Where the symbol lives: the qualified name without the name of the symbol itself; empty for a
/// name without a separator.
#[must_use]
pub fn owner_of(name: &str) -> &str {
    cut_of(name).map(|(at, _)| &name[..at]).unwrap_or_default()
}

fn reason_rank(reason: Option<&ChangeReason>) -> usize {
    match reason {
        None => 0,
        Some(ChangeReason::Signature) => 1,
        Some(ChangeReason::Visibility { .. }) => REASON_RANK_VISIBILITY,
        Some(ChangeReason::Content) => REASON_RANK_CONTENT,
        Some(ChangeReason::Value) => REASON_RANK_VALUE,
    }
}

/// What a symbol holds in a column; `change` is the rank of what happened to it.
fn key_of(column: ChangeColumn, fact: &SymbolFact, change: usize) -> Option<SortKey> {
    let name = fact.qualified_name.as_str();
    match column {
        ChangeColumn::Change => Some(SortKey::Number(change)),
        ChangeColumn::Symbol => Some(SortKey::Name(text_key(short_of(name)), text_key(name))),
        ChangeColumn::Owner => Some(SortKey::Text(text_key(owner_of(name)))),
        ChangeColumn::Code => fact
            .signature
            .as_ref()
            .map(|text| SortKey::Text(text_key(text))),
        ChangeColumn::Path => Some(SortKey::Text(text_key(fact.path.as_str()))),
        ChangeColumn::Visibility => fact
            .visibility
            .map(|one| SortKey::Text(text_key(one.label()))),
        ChangeColumn::Usages | ChangeColumn::State => None,
    }
}

fn compare_keys(a: Option<&SortKey>, b: Option<&SortKey>, descending: bool) -> Ordering {
    match (a, b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(x), Some(y)) if descending => y.cmp(x),
        (Some(x), Some(y)) => x.cmp(y),
    }
}

/// Sorts `items` by their keys. The sort is stable, so rows with equal keys keep the order they
/// have (file, name and id) and the result does not change from call to call.
pub fn sort_keyed<T>(
    items: Vec<T>,
    descending: bool,
    key: impl Fn(&T) -> Option<SortKey>,
) -> Vec<T> {
    let mut keyed: Vec<(Option<SortKey>, T)> =
        items.into_iter().map(|item| (key(&item), item)).collect();
    keyed.sort_by(|a, b| compare_keys(a.0.as_ref(), b.0.as_ref(), descending));
    keyed.into_iter().map(|(_, item)| item).collect()
}

fn pair_key(column: ChangeColumn, matched: &Matched) -> Option<SortKey> {
    key_of(
        column,
        &matched.target,
        reason_rank(matched.reasons.first()),
    )
}

impl Comparison {
    /// The same difference with every list sorted by `sort`. The lists of usages and of open
    /// places hold no value of a symbol list and stay as they are.
    #[must_use]
    pub fn sorted(&self, sort: ChangeSort) -> Self {
        let ChangeSort { column, descending } = sort;
        let facts = |list: &[SymbolFact]| {
            sort_keyed(list.to_vec(), descending, |fact| key_of(column, fact, 0))
        };
        let pairs = |list: &[Matched]| {
            sort_keyed(list.to_vec(), descending, |matched| {
                pair_key(column, matched)
            })
        };
        Self {
            added: facts(&self.added),
            removed: facts(&self.removed),
            changed: pairs(&self.changed),
            moved: pairs(&self.moved),
        }
    }
}

/// The subjects of the impact sorted by a column that does not need the usages.
#[must_use]
pub fn sorted_subjects(subjects: Vec<ImpactSubject>, sort: ChangeSort) -> Vec<ImpactSubject> {
    sort_keyed(subjects, sort.descending, |subject| {
        let change = match &subject.cause {
            ImpactCause::Removed => 0,
            ImpactCause::Changed(reasons) => reason_rank(reasons.first()),
            ImpactCause::Moved => CAUSE_RANK_MOVED,
        };
        key_of(sort.column, &subject.symbol, change)
    })
}

labeled_enum!(
    /// The columns of the lists of the metric changes that can be sorted on the server.
    MetricColumn {
        /// The object itself, then its whole name.
        Object => METRIC_COLUMN_OBJECT,
        /// The owner: the qualified name without the name of the object itself.
        Owner => METRIC_COLUMN_OWNER,
        /// The file.
        File => METRIC_COLUMN_FILE,
        /// The metric of its first move.
        Metric => METRIC_COLUMN_METRIC,
        /// The value after the first move.
        Values => METRIC_COLUMN_VALUES,
        /// The size of the first move.
        Change => METRIC_COLUMN_CHANGE,
    }
);

/// How one list of metric changes is sorted: by this column, from the smallest or the largest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MetricSort {
    /// The column to sort by.
    pub column: MetricColumn,
    /// Largest value (or last text) first.
    pub descending: bool,
}

/// The move that a row of the list shows for the object: the first one of this side that the
/// metrics asked for hold (every metric if none is asked for).
fn shown_move(
    change: &MetricChange,
    direction: MoveDirection,
    only: &[MetricKind],
) -> Option<MetricMove> {
    let wanted = |m: &MetricMove| only.is_empty() || only.contains(&m.kind);
    change
        .moves_of(direction)
        .into_iter()
        .find(|m| m.direction == direction && wanted(m))
        .or_else(|| change.moves.iter().copied().find(wanted))
}

/// How two metric changes of one list compare in a column; an object without a value in the
/// column comes last in either direction.
#[must_use]
pub fn compare_metric_changes(
    (a, b): (&MetricChange, &MetricChange),
    sort: MetricSort,
    (direction, only): (MoveDirection, &[MetricKind]),
) -> Ordering {
    let toward = |ordering: Ordering| {
        if sort.descending {
            ordering.reverse()
        } else {
            ordering
        }
    };
    match sort.column {
        MetricColumn::Metric | MetricColumn::Values | MetricColumn::Change => {
            match (
                shown_move(a, direction, only),
                shown_move(b, direction, only),
            ) {
                (Some(x), Some(y)) => toward(move_key(sort.column, &x, &y)),
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                (None, None) => Ordering::Equal,
            }
        }
        column => toward(object_key(column, a).cmp(&object_key(column, b))),
    }
}

/// What an object holds in a column that belongs to the object and not to a move.
fn object_key(column: MetricColumn, change: &MetricChange) -> (TextKey, TextKey) {
    let name = change.target.qualified_name.as_str();
    let whole = text_key(name);
    match column {
        MetricColumn::Object => (text_key(short_of(name)), whole),
        MetricColumn::Owner => (text_key(owner_of(name)), whole),
        _ => (text_key(change.target.path.as_str()), whole),
    }
}

fn move_key(column: MetricColumn, x: &MetricMove, y: &MetricMove) -> Ordering {
    match column {
        MetricColumn::Metric => x.kind.label().cmp(y.kind.label()),
        MetricColumn::Values => x.to.total_cmp(&y.to),
        _ => (x.to - x.from).abs().total_cmp(&(y.to - y.from).abs()),
    }
}

#[cfg(test)]
mod figure_tests {
    use super::SortKey;

    #[test]
    fn a_figure_key_compares_like_the_figure() {
        let figures = [-3.5, -0.5, 0.0, 0.25, 2.0, 10.0];
        for pair in figures.windows(2) {
            assert!(SortKey::figure(pair[0]) < SortKey::figure(pair[1]));
        }
    }
}
