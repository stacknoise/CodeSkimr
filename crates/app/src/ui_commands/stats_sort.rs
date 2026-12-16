//! The sort of a ranking before its cut (ADR 0205): the rows of a ranking are read in full, sorted
//! by one column, and only then cut to the limit, so a sort shows the top of all rows and not the
//! top of the first rows of the ranking.

use codeskimr_domain::{SortKey, sort_keyed, text_key};
use serde::Deserialize;

use super::stats::{RankingOut, RowOut};

/// The columns of a ranking that can be sorted by; a column that is not in this list is refused
/// when the input is read (`API-101`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SortColumn {
    /// The simple name of the symbol.
    Name,
    /// The file that declares the symbol.
    File,
    /// The certain usages.
    Usages,
    /// The assessment of a symbol without usages.
    Assessment,
    /// The reason of the assessment.
    Reason,
    /// The cyclomatic complexity.
    Complexity,
    /// The lines of code.
    Lines,
    /// The efferent coupling.
    Efferent,
    /// The afferent coupling.
    Afferent,
}

/// How the rows are sorted: by this column, from the smallest or from the largest value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct SortInput {
    /// The column to sort by.
    pub column: SortColumn,
    /// Largest value (or last text) first.
    #[serde(default)]
    pub descending: bool,
}

/// What a row holds in a column; a row without a value comes last in either direction. The key
/// of a text is built once for each row, not for each comparison.
fn key_of(row: &RowOut, column: SortColumn) -> Option<SortKey> {
    let text = |value: &str| Some(SortKey::Text(text_key(value)));
    match column {
        SortColumn::Name => text(&row.name),
        SortColumn::File => text(&row.path),
        SortColumn::Usages => Some(SortKey::figure(f64::from(row.certain))),
        SortColumn::Assessment => row.assessment.and_then(text),
        SortColumn::Reason => row.reason.and_then(text),
        SortColumn::Complexity => row.complexity.map(SortKey::figure),
        SortColumn::Lines => row.loc.map(SortKey::figure),
        SortColumn::Efferent => row.efferent.map(SortKey::figure),
        SortColumn::Afferent => row.afferent.map(SortKey::figure),
    }
}

/// Sorts `items` by the cell of their row and keeps the first `limit` of them. Rows of equal
/// values stay in the order of their ids, so the order does not change from call to call.
fn sort_cut<T>(
    mut items: Vec<T>,
    row_of: impl Fn(&T) -> &RowOut,
    sort: SortInput,
    limit: usize,
) -> Vec<T> {
    items.sort_by_key(|item| row_of(item).id);
    let mut sorted = sort_keyed(items, sort.descending, |item| {
        key_of(row_of(item), sort.column)
    });
    sorted.truncate(limit);
    sorted
}

/// Sorts the rows of the answer by `sort` and keeps the first `limit` of them; the total stays
/// that of the whole ranking.
pub(super) fn cut_sorted(out: &mut RankingOut, sort: SortInput, limit: usize) {
    out.rows = sort_cut(std::mem::take(&mut out.rows), |row| row, sort, limit);
    out.left_out = sort_cut(
        std::mem::take(&mut out.left_out),
        |left| &left.row,
        sort,
        limit,
    );
}
