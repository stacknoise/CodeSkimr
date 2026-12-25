use codeskimr_domain::{ChangedLines, CommitHash};

use super::*;

/// One row of the commits of a ticket: `commit` (a digit) changed `path`.
fn row(path: &str, commit: char) -> StoredTicketRanges {
    StoredTicketRanges {
        path: path.to_owned(),
        commit: CommitHash::new(commit.to_string().repeat(40)).unwrap(),
        ranges: vec![ChangedLines { start: 1, end: 2 }],
    }
}

#[test]
fn the_cut_keeps_the_files_that_more_commits_changed_and_not_the_first_in_the_alphabet() {
    let rows = [
        row("a.rs", '1'),
        row("b.rs", '1'),
        row("b.rs", '2'),
        row("c.rs", '1'),
        row("c.rs", '2'),
        row("c.rs", '3'),
    ];
    let (kept, cut) = busiest_files(by_file(&rows), 2);
    let paths: Vec<&str> = kept.iter().map(|(path, _)| *path).collect();
    assert_eq!(paths, ["c.rs", "b.rs"]);
    assert!(cut);
}

#[test]
fn files_with_the_same_count_follow_the_path_and_nothing_is_cut_when_all_fit() {
    let rows = [row("b.rs", '1'), row("a.rs", '1')];
    let (kept, cut) = busiest_files(by_file(&rows), 2);
    let paths: Vec<&str> = kept.iter().map(|(path, _)| *path).collect();
    assert_eq!(paths, ["a.rs", "b.rs"]);
    assert!(!cut);
}
