//! The line difference of two texts (ADR 0154).

use codeskimr_domain::{RowKind, diff_lines};

fn lines(text: &str) -> Vec<String> {
    text.lines().map(str::to_owned).collect()
}

#[test]
fn equal_texts_have_only_equal_rows() {
    let diff = diff_lines(&lines("a\nb"), &lines("a\nb"), false);
    assert_eq!(diff.rows.len(), 2);
    assert!(diff.rows.iter().all(|row| row.kind == RowKind::Equal));
    assert_eq!((diff.removed, diff.added, diff.changed), (0, 0, 0));
}

#[test]
fn a_replaced_line_is_changed_and_the_surplus_is_removed_or_added() {
    let diff = diff_lines(&lines("a\nx\ny\nz"), &lines("a\nq\nz"), false);
    let kinds: Vec<RowKind> = diff.rows.iter().map(|row| row.kind).collect();
    assert_eq!(
        kinds,
        [
            RowKind::Equal,
            RowKind::Changed,
            RowKind::Removed,
            RowKind::Equal
        ]
    );
    assert_eq!((diff.removed, diff.added, diff.changed), (1, 0, 1));
}

#[test]
fn an_inserted_line_is_added() {
    let diff = diff_lines(&lines("a\nb"), &lines("a\nn\nb"), false);
    assert_eq!((diff.removed, diff.added, diff.changed), (0, 1, 0));
    let added = diff.rows.iter().find(|row| row.kind == RowKind::Added);
    assert_eq!(
        added.map(|row| (row.left, row.right)),
        Some((None, Some(1)))
    );
}

#[test]
fn white_space_counts_only_when_asked() {
    let strict = diff_lines(&lines("a  b"), &lines("a b"), false);
    assert_eq!(strict.changed, 1);
    let loose = diff_lines(&lines("a  b"), &lines("a b"), true);
    assert_eq!(loose.changed, 0);
}

#[test]
fn empty_sides_give_removed_or_added_rows() {
    assert_eq!(diff_lines(&lines("a\nb"), &[], false).removed, 2);
    assert_eq!(diff_lines(&[], &lines("a"), false).added, 1);
}
