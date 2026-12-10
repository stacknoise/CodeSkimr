//! Tests of the sort of a ranking before its cut (ADR 0205).

use super::stats::{RankingOut, RowOut};
use super::stats_sort::{SortColumn, SortInput, cut_sorted};

fn row(id: u64, name: &str, certain: u32, complexity: Option<f64>) -> RowOut {
    RowOut {
        id,
        name: name.to_owned(),
        qualified_name: name.to_owned(),
        kind: "function",
        path: format!("src/{name}.rs"),
        language: "rust".to_owned(),
        parent: None,
        visibility: None,
        test: false,
        certain,
        total: certain,
        complexity,
        complexity_rating: None,
        loc: None,
        efferent: None,
        afferent: None,
        assessment: None,
        reason: None,
    }
}

fn answer(rows: Vec<RowOut>) -> RankingOut {
    RankingOut {
        total: u32::try_from(rows.len()).unwrap_or(u32::MAX),
        rows,
        ..RankingOut::default()
    }
}

fn names(out: &RankingOut) -> Vec<&str> {
    out.rows.iter().map(|row| row.name.as_str()).collect()
}

#[test]
fn a_sort_by_name_ignores_the_case_and_cuts_after_the_sort() {
    let mut out = answer(vec![
        row(1, "delta", 9, None),
        row(2, "Alpha", 1, None),
        row(3, "charlie", 5, None),
    ]);
    let sort = SortInput {
        column: SortColumn::Name,
        descending: false,
    };
    cut_sorted(&mut out, sort, 2);
    assert_eq!(names(&out), ["Alpha", "charlie"]);
    assert_eq!(out.total, 3);
}

#[test]
fn a_descending_sort_by_a_number_puts_rows_without_a_value_last() {
    let mut out = answer(vec![
        row(1, "a", 0, None),
        row(2, "b", 0, Some(3.0)),
        row(3, "c", 0, Some(7.0)),
    ]);
    let sort = SortInput {
        column: SortColumn::Complexity,
        descending: true,
    };
    cut_sorted(&mut out, sort, 10);
    assert_eq!(names(&out), ["c", "b", "a"]);
    let ascending = SortInput {
        column: SortColumn::Complexity,
        descending: false,
    };
    cut_sorted(&mut out, ascending, 10);
    assert_eq!(names(&out), ["b", "c", "a"]);
}

#[test]
fn equal_values_keep_the_order_of_the_ids() {
    let mut out = answer(vec![
        row(3, "x", 4, None),
        row(1, "y", 4, None),
        row(2, "z", 4, None),
    ]);
    let sort = SortInput {
        column: SortColumn::Usages,
        descending: true,
    };
    cut_sorted(&mut out, sort, 10);
    assert_eq!(
        out.rows.iter().map(|row| row.id).collect::<Vec<_>>(),
        [1, 2, 3]
    );
}

#[test]
fn an_unknown_column_is_refused_when_the_input_is_read() {
    let parsed: Result<SortInput, _> =
        serde_json::from_str(r#"{"column":"nonsense","descending":false}"#);
    assert!(parsed.is_err());
}
