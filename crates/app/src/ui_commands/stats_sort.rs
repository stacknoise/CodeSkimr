//! The sort of a ranking before its cut (ADR 0205): the rows of a ranking are read in full, sorted
//! by one column, and only then cut to the limit, so a sort shows the top of all rows and not the
//! top of the first rows of the ranking.

use std::cmp::Ordering;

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

/// What a row holds in a column.
enum Cell<'a> {
    /// A figure.
    Number(f64),
    /// A text, compared without regard to the case.
    Text(&'a str),
    /// No value: such a row comes last in either direction.
    Missing,
}

fn number(value: Option<f64>) -> Cell<'static> {
    value.map_or(Cell::Missing, Cell::Number)
}

fn text(value: Option<&str>) -> Cell<'_> {
    value.map_or(Cell::Missing, Cell::Text)
}

fn cell(row: &RowOut, column: SortColumn) -> Cell<'_> {
    match column {
        SortColumn::Name => Cell::Text(&row.name),
        SortColumn::File => Cell::Text(&row.path),
        SortColumn::Usages => Cell::Number(f64::from(row.certain)),
        SortColumn::Assessment => text(row.assessment),
        SortColumn::Reason => text(row.reason),
        SortColumn::Complexity => number(row.complexity),
        SortColumn::Lines => number(row.loc),
        SortColumn::Efferent => number(row.efferent),
        SortColumn::Afferent => number(row.afferent),
    }
}

fn lower(text: &str) -> String {
    text.chars().flat_map(char::to_lowercase).collect()
}

/// Compares two filled cells; a number and a text never meet in one column.
fn compare_filled(a: &Cell<'_>, b: &Cell<'_>) -> Ordering {
    match (a, b) {
        (Cell::Number(x), Cell::Number(y)) => x.total_cmp(y),
        (Cell::Text(x), Cell::Text(y)) => lower(x).cmp(&lower(y)),
        _ => Ordering::Equal,
    }
}

fn compare(a: &RowOut, b: &RowOut, sort: SortInput) -> Ordering {
    let (left, right) = (cell(a, sort.column), cell(b, sort.column));
    let by_value = match (&left, &right) {
        (Cell::Missing, Cell::Missing) => Ordering::Equal,
        (Cell::Missing, _) => return Ordering::Greater,
        (_, Cell::Missing) => return Ordering::Less,
        _ => compare_filled(&left, &right),
    };
    let directed = if sort.descending {
        by_value.reverse()
    } else {
        by_value
    };
    // The second key keeps rows of equal values in the same order from call to call.
    directed.then_with(|| a.id.cmp(&b.id))
}

/// Sorts the rows of the answer by `sort` and keeps the first `limit` of them; the total stays
/// that of the whole ranking.
pub(super) fn cut_sorted(out: &mut RankingOut, sort: SortInput, limit: usize) {
    out.rows.sort_by(|a, b| compare(a, b, sort));
    out.rows.truncate(limit);
    out.left_out.sort_by(|a, b| compare(&a.row, &b.row, sort));
    out.left_out.truncate(limit);
}
