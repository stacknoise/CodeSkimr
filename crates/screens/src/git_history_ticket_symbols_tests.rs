use codeskimr_codes::ErrorCode;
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

#[test]
fn a_file_that_cannot_be_read_fails_the_sum_and_a_file_is_read_once_for_all_tickets() {
    let rows = [row("a.rs", '1'), row("b.rs", '1')];
    let mut cache = FileSymbols::new();
    let mut asked = Vec::new();
    let broken = sum_symbols(&rows, &mut cache, &mut |path| {
        asked.push(path.as_str().to_owned());
        if path.as_str() == "b.rs" {
            Err(CodedError::new(ErrorCode::ProjectNotFound))
        } else {
            Ok(Vec::new())
        }
    });
    assert!(broken.is_err());
    // The next ticket finds a.rs in the cache and asks again only for the file that failed.
    let again = sum_symbols(&rows[..1], &mut cache, &mut |path| {
        asked.push(path.as_str().to_owned());
        Ok(Vec::new())
    });
    assert_eq!(again.ok(), Some(0));
    assert_eq!(asked, ["a.rs", "b.rs"]);
}
