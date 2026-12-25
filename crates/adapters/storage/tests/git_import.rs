//! The import of commits into the Git history (ADR 0263, package 2b): who is stored how.

#[cfg(test)]
mod common;

use std::fs;
use std::num::NonZeroU32;

use codeskimr_application::ports::GitHistoryStore;
use codeskimr_domain::{
    AuthorDisplay, ChangedLines, CommitHash, GitBlameAuthor, GitBlameHunk, GitBlameRead,
    GitCommitRead, GitFileChange, GitHistorySettings, GitTicketSettings,
};
use codeskimr_storage::ProjectDb;
use common::{PROJECT, TempDb, project};
use rusqlite::Connection;

const ADDRESS: &str = "grace.canary@navy.example";
const NAME: &str = "Grace Hopper-Canary";

#[cfg(test)]
fn commit(number: u8, address: &str, name: &str) -> GitCommitRead {
    GitCommitRead {
        hash: CommitHash::new(format!("{number:040x}")).unwrap(),
        committed: 1_000 + i64::from(number),
        author_email: address.to_owned(),
        author_name: name.to_owned(),
        subject: format!("subject {number}"),
        files: vec![GitFileChange::path_only(format!("src/file{number}.rs"))],
    }
}

#[cfg(test)]
fn open(db: &TempDb, display: AuthorDisplay) -> ProjectDb {
    let store = ProjectDb::open(&db.0, NonZeroU32::new(3).unwrap()).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    let settings = GitHistorySettings {
        display,
        ..GitHistorySettings::default()
    };
    store.store_git_settings(PROJECT, &settings).unwrap();
    store
}

#[cfg(test)]
fn bytes_of_file_and_log(db: &TempDb) -> String {
    let log = format!("{}-wal", db.0.display());
    let both = [fs::read(&db.0), fs::read(log)];
    both.into_iter()
        .flatten()
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .collect()
}

#[cfg(test)]
fn column(db: &TempDb, query: &str) -> Vec<Option<String>> {
    let conn = Connection::open(&db.0).unwrap();
    let mut statement = conn.prepare(query).unwrap();
    let rows = statement.query_map([], |row| row.get(0)).unwrap();
    rows.map(Result::unwrap).collect()
}

#[test]
fn commits_are_stored_once_and_a_second_import_adds_nothing() {
    let db = TempDb::new();
    let store = open(&db, AuthorDisplay::Name);
    let commits = [commit(1, ADDRESS, NAME), commit(2, ADDRESS, NAME)];
    assert_eq!(store.import_git_commits(PROJECT, &commits).unwrap(), 2);
    assert_eq!(store.import_git_commits(PROJECT, &commits).unwrap(), 0);
    let counts = store.git_counts(PROJECT).unwrap();
    assert_eq!((counts.commits, counts.authors), (2, 1));
}

#[test]
fn the_address_is_never_stored_and_the_name_only_when_names_are_kept() {
    let db = TempDb::new();
    let store = open(&db, AuthorDisplay::Name);
    store
        .import_git_commits(PROJECT, &[commit(1, ADDRESS, NAME)])
        .unwrap();
    let seen = bytes_of_file_and_log(&db);
    assert!(!seen.contains(ADDRESS), "the address is stored as a hash");
    assert!(seen.contains(NAME), "the name is kept for the display Name");
    let quiet = TempDb::new();
    let hidden = open(&quiet, AuthorDisplay::Pseudonym);
    hidden
        .import_git_commits(PROJECT, &[commit(1, ADDRESS, NAME)])
        .unwrap();
    let seen = bytes_of_file_and_log(&quiet);
    assert!(!seen.contains(ADDRESS) && !seen.contains(NAME));
}

#[test]
fn the_same_address_has_one_author_whatever_the_case_and_a_name_fills_in_later() {
    let db = TempDb::new();
    let store = open(&db, AuthorDisplay::Name);
    let shouted = ADDRESS.to_uppercase();
    store
        .import_git_commits(
            PROJECT,
            &[commit(1, ADDRESS, ""), commit(2, &shouted, NAME)],
        )
        .unwrap();
    assert_eq!(store.git_counts(PROJECT).unwrap().authors, 1);
    let names = column(&db, "SELECT display_name FROM git_authors");
    assert_eq!(names, [Some(NAME.to_owned())]);
}

#[test]
fn a_pseudonym_belongs_to_the_project_and_differs_in_another() {
    let (first, second) = (TempDb::new(), TempDb::new());
    for db in [&first, &second] {
        let store = open(db, AuthorDisplay::Pseudonym);
        store
            .import_git_commits(PROJECT, &[commit(1, ADDRESS, NAME)])
            .unwrap();
    }
    let query = "SELECT pseudonym FROM git_authors";
    assert_ne!(column(&first, query), column(&second, query));
    assert!(
        column(&first, query)[0]
            .as_deref()
            .unwrap()
            .starts_with("P-")
    );
}

#[test]
fn a_taken_pseudonym_makes_the_next_one_longer() {
    let db = TempDb::new();
    let store = open(&db, AuthorDisplay::Pseudonym);
    store
        .import_git_commits(PROJECT, &[commit(1, ADDRESS, NAME)])
        .unwrap();
    let key = column(&db, "SELECT key FROM git_authors")[0]
        .clone()
        .unwrap();
    let taken = format!("P-{}", &key[..8]);
    let conn = Connection::open(&db.0).unwrap();
    conn.execute("DELETE FROM git_commits", []).unwrap();
    conn.execute("DELETE FROM git_authors", []).unwrap();
    conn.execute(
        "INSERT INTO git_authors (key, pseudonym) VALUES ('other', ?1)",
        [&taken],
    )
    .unwrap();
    store
        .import_git_commits(PROJECT, &[commit(1, ADDRESS, NAME)])
        .unwrap();
    let found = column(
        &db,
        "SELECT pseudonym FROM git_authors WHERE key <> 'other'",
    );
    assert_eq!(
        found[0].as_deref(),
        Some(format!("P-{}", &key[..12]).as_str())
    );
}

#[test]
fn the_files_of_a_commit_are_stored_with_it() {
    let db = TempDb::new();
    let store = open(&db, AuthorDisplay::Pseudonym);
    store
        .import_git_commits(PROJECT, &[commit(7, ADDRESS, NAME)])
        .unwrap();
    let paths = column(&db, "SELECT path FROM git_file_changes");
    assert_eq!(paths, [Some("src/file7.rs".to_owned())]);
}

#[test]
fn the_lines_of_a_file_and_the_tickets_of_the_subject_are_stored() {
    let db = TempDb::new();
    let store = open(&db, AuthorDisplay::Pseudonym);
    let mut read = commit(8, ADDRESS, NAME);
    read.subject = "Fix #412 and SHOP-377".to_owned();
    read.files = vec![GitFileChange {
        path: "src/a.rs".to_owned(),
        added: 3,
        removed: 1,
        ranges: vec![
            ChangedLines::new(2, 4).unwrap(),
            ChangedLines::new(9, 9).unwrap(),
        ],
    }];
    store.import_git_commits(PROJECT, &[read]).unwrap();
    let rows = column(
        &db,
        "SELECT added || '/' || removed || '/' || ranges FROM git_file_changes",
    );
    assert_eq!(rows, [Some("3/1/2-4,9-9".to_owned())]);
    let tickets = column(&db, "SELECT ticket FROM git_tickets ORDER BY ticket");
    assert_eq!(
        tickets,
        [Some("#412".to_owned()), Some("SHOP-377".to_owned())]
    );
}

#[test]
fn a_file_without_known_lines_stores_no_ranges() {
    let db = TempDb::new();
    let store = open(&db, AuthorDisplay::Pseudonym);
    store
        .import_git_commits(PROJECT, &[commit(9, ADDRESS, NAME)])
        .unwrap();
    assert_eq!(
        column(&db, "SELECT ranges FROM git_file_changes"),
        [None::<String>]
    );
}

/// A commit that changed `src/shared.rs` and one more file of its own.
fn touching(number: u8, subject: &str, lines: Vec<ChangedLines>) -> GitCommitRead {
    let mut read = commit(number, ADDRESS, NAME);
    subject.clone_into(&mut read.subject);
    read.files = vec![
        GitFileChange {
            path: "src/shared.rs".to_owned(),
            added: 4,
            removed: 1,
            ranges: lines,
        },
        GitFileChange::path_only(format!("src/other{number}.rs")),
    ];
    read
}

#[test]
fn the_commits_of_a_file_come_newest_first_with_lines_tickets_and_author() {
    let db = TempDb::new();
    let store = open(&db, AuthorDisplay::Name);
    let lines = vec![ChangedLines::new(3, 8).unwrap()];
    let older = touching(1, "fix #12 and ABC-7", lines.clone());
    let newer = touching(2, "plain subject", Vec::new());
    store.import_git_commits(PROJECT, &[older, newer]).unwrap();

    let found = store
        .git_file_commits(PROJECT, "src/shared.rs", 10)
        .unwrap();
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].subject, "plain subject");
    assert_eq!(found[1].subject, "fix #12 and ABC-7");
    assert_eq!(found[1].ranges, lines);
    assert_eq!((found[1].added, found[1].removed), (4, 1));
    assert_eq!(found[1].tickets, ["#12", "ABC-7"]);
    assert_eq!(found[0].tickets.len(), 0);
    assert_eq!(found[0].author.name.as_deref(), Some(NAME));
    assert!(found[0].author.pseudonym.starts_with("P-"));
}

#[test]
fn the_commits_of_a_file_are_limited_and_an_unknown_file_has_none() {
    let db = TempDb::new();
    let store = open(&db, AuthorDisplay::Name);
    let all = [
        touching(1, "one", Vec::new()),
        touching(2, "two", Vec::new()),
    ];
    store.import_git_commits(PROJECT, &all).unwrap();
    let limited = store.git_file_commits(PROJECT, "src/shared.rs", 1).unwrap();
    assert_eq!(limited.len(), 1);
    let none = store.git_file_commits(PROJECT, "src/none.rs", 10).unwrap();
    assert_eq!(none.len(), 0);
}

#[test]
fn the_tickets_are_counted_and_the_commits_of_a_ticket_come_with_their_files() {
    let db = TempDb::new();
    let store = open(&db, AuthorDisplay::Name);
    let first = touching(1, "fix #12", Vec::new());
    let mut second = touching(2, "again #12 and ABC-7", Vec::new());
    second.author_email = "other@example.org".to_owned();
    second.author_name = "Other Person".to_owned();
    let plain = touching(3, "no number here", Vec::new());
    store
        .import_git_commits(PROJECT, &[first, second, plain])
        .unwrap();
    assert_eq!(store.git_commits_without_ticket(PROJECT).unwrap(), 1);

    let tickets = store.git_tickets(PROJECT, 10, None).unwrap();
    let names: Vec<_> = tickets
        .iter()
        .map(|t| (t.ticket.as_str(), t.commits))
        .collect();
    assert_eq!(names, [("#12", 2), ("ABC-7", 1)]);
    assert_eq!(store.git_tickets(PROJECT, 1, None).unwrap().len(), 1);
    let sizes: Vec<_> = tickets.iter().map(|t| (t.files, t.authors)).collect();
    assert_eq!(sizes, [(3, 2), (2, 1)], "files and people are counted once");
    let titles: Vec<_> = tickets.iter().map(|t| t.title.as_str()).collect();
    assert_eq!(
        titles,
        ["fix #12", "again #12 and ABC-7"],
        "the title is the subject of the oldest commit"
    );

    let commits = store.git_ticket_commits(PROJECT, "#12", 10).unwrap();
    assert_eq!(commits.len(), 2);
    assert_eq!(commits[0].subject, "again #12 and ABC-7");
    assert_eq!(commits[0].tickets, ["#12", "ABC-7"]);
    let paths: Vec<_> = commits[0].changes.iter().map(|c| c.path.as_str()).collect();
    assert_eq!(paths, ["src/other2.rs", "src/shared.rs"]);
    assert_eq!(
        store.git_ticket_commits(PROJECT, "#99", 10).unwrap().len(),
        0
    );
}

#[test]
fn own_ticket_patterns_apply_to_new_commits_and_read_the_old_ones_anew() {
    let db = TempDb::new();
    let store = open(&db, AuthorDisplay::Pseudonym);
    let old = touching(1, "BUG42 fixed, see #7", vec![]);
    store.import_git_commits(PROJECT, &[old]).unwrap();
    let before: Vec<_> = store.git_tickets(PROJECT, 10, None).unwrap();
    assert_eq!(before.len(), 1, "the built-in rule finds #7 only");

    let own = GitTicketSettings {
        patterns: vec![r"BUG(\d+)".to_owned()],
        link: "https://tracker.example/{id}".to_owned(),
    };
    store.store_git_ticket_settings(PROJECT, &own).unwrap();
    assert_eq!(store.git_ticket_settings(PROJECT).unwrap(), own);
    let after: Vec<_> = store.git_tickets(PROJECT, 10, None).unwrap();
    assert_eq!(after.len(), 1);
    assert_eq!(after[0].ticket, "42", "the old commit is read anew");

    let new = touching(2, "BUG43 and BUG42", vec![]);
    store.import_git_commits(PROJECT, &[new]).unwrap();
    assert_eq!(store.git_tickets(PROJECT, 10, None).unwrap().len(), 2);

    store
        .store_git_ticket_settings(PROJECT, &GitTicketSettings::default())
        .unwrap();
    let tickets: Vec<_> = store.git_tickets(PROJECT, 10, None).unwrap();
    assert_eq!(tickets.len(), 1, "back to the built-in rule: #7 only");
}

#[test]
fn the_tickets_can_be_listed_by_the_pattern_that_found_them() {
    let db = TempDb::new();
    let store = open(&db, AuthorDisplay::Pseudonym);
    let commits = [
        touching(1, "fix #7", vec![]),
        touching(2, "feat SHOP-3", vec![]),
    ];
    store.import_git_commits(PROJECT, &commits).unwrap();
    let listed = |pattern| {
        let found = store.git_tickets(PROJECT, 10, pattern).unwrap();
        found.into_iter().map(|t| t.ticket).collect::<Vec<_>>()
    };
    assert_eq!(listed(None), ["SHOP-3", "#7"]);
    assert_eq!(listed(Some(0)), ["#7"], "built-in rule, hash form");
    assert_eq!(listed(Some(1)), ["SHOP-3"], "built-in rule, key form");
    assert_eq!(listed(Some(2)), Vec::<String>::new());

    let own = GitTicketSettings {
        patterns: vec![r"BUG(\d+)".to_owned(), r"TASK-\d+".to_owned()],
        link: String::new(),
    };
    store.store_git_ticket_settings(PROJECT, &own).unwrap();
    let new = touching(3, "TASK-5 and BUG42", vec![]);
    store.import_git_commits(PROJECT, &[new]).unwrap();
    assert_eq!(listed(Some(0)), ["42"], "the first pattern of the project");
    assert_eq!(listed(Some(1)), ["TASK-5"], "the second pattern");
    assert_eq!(listed(None), ["42", "TASK-5"], "all patterns together");
}

#[test]
fn ticket_settings_that_are_not_valid_are_refused_and_change_nothing() {
    let db = TempDb::new();
    let store = open(&db, AuthorDisplay::Pseudonym);
    let bad = [
        GitTicketSettings {
            patterns: vec!["(".to_owned()],
            link: String::new(),
        },
        GitTicketSettings {
            patterns: Vec::new(),
            link: "javascript://{id}".to_owned(),
        },
    ];
    for settings in bad {
        let error = store
            .store_git_ticket_settings(PROJECT, &settings)
            .unwrap_err();
        assert_eq!(
            codeskimr_codes::Coded::code(&error),
            codeskimr_codes::ErrorCode::GitTicketSettingsInvalid
        );
    }
    assert_eq!(
        store.git_ticket_settings(PROJECT).unwrap(),
        GitTicketSettings::default()
    );
}

#[test]
fn deleting_the_history_keeps_the_ticket_settings() {
    let db = TempDb::new();
    let store = open(&db, AuthorDisplay::Pseudonym);
    let own = GitTicketSettings {
        patterns: vec!["T-[0-9]+".to_owned()],
        link: String::new(),
    };
    store.store_git_ticket_settings(PROJECT, &own).unwrap();
    store.clear_git_history(PROJECT).unwrap();
    assert_eq!(store.git_ticket_settings(PROJECT).unwrap(), own);
}

#[test]
fn the_lines_of_a_ticket_come_per_commit_and_file_without_the_files_of_unknown_lines() {
    let db = TempDb::new();
    let store = open(&db, AuthorDisplay::Name);
    let lines = vec![ChangedLines::new(3, 8).unwrap()];
    let known = touching(1, "fix #12", lines.clone());
    let unknown = touching(2, "again #12", Vec::new());
    let other = touching(3, "elsewhere #13", lines.clone());
    store
        .import_git_commits(PROJECT, &[known, unknown, other])
        .unwrap();

    let found = store.git_ticket_ranges(PROJECT, "#12", 10).unwrap();
    assert_eq!(found.len(), 1, "only the file whose lines are known");
    assert_eq!(found[0].path, "src/shared.rs");
    assert_eq!(found[0].ranges, lines);
    assert_eq!(store.git_ticket_ranges(PROJECT, "#12", 0).unwrap().len(), 0);
    assert_eq!(
        store.git_ticket_ranges(PROJECT, "#99", 10).unwrap().len(),
        0
    );
}

#[cfg(test)]
fn blame_of(
    head: u8,
    authors: &[(&str, &str)],
    hunks: &[(u32, u32, Option<usize>)],
) -> GitBlameRead {
    GitBlameRead {
        head: CommitHash::new(format!("{head:040x}")).unwrap(),
        lines: hunks.iter().map(|(_, lines, _)| lines).sum(),
        authors: authors
            .iter()
            .map(|(address, name)| GitBlameAuthor {
                email: (*address).to_owned(),
                name: (*name).to_owned(),
            })
            .collect(),
        hunks: hunks
            .iter()
            .map(|(first_line, lines, author)| GitBlameHunk {
                first_line: *first_line,
                lines: *lines,
                author: *author,
            })
            .collect(),
    }
}

#[test]
fn a_blame_is_stored_with_pseudonyms_replaced_by_a_new_one_and_gone_after_the_history() {
    let db = TempDb::new();
    let store = open(&db, AuthorDisplay::Name);
    let first = blame_of(1, &[(ADDRESS, NAME)], &[(1, 3, Some(0)), (4, 2, None)]);
    store
        .store_git_blame(PROJECT, "src/a.rs", &first, 10)
        .unwrap();
    let stored = store.git_blame(PROJECT, "src/a.rs").unwrap().unwrap();
    assert_eq!((stored.lines, stored.hunks.len()), (5, 2));
    assert_eq!(
        stored.hunks[0].author.as_ref().unwrap().name.as_deref(),
        Some(NAME)
    );
    assert!(stored.hunks[1].author.is_none());
    assert!(
        !bytes_of_file_and_log(&db).contains(ADDRESS),
        "the address is stored"
    );
    let second = blame_of(2, &[(ADDRESS, NAME)], &[(1, 1, Some(0))]);
    store
        .store_git_blame(PROJECT, "src/a.rs", &second, 11)
        .unwrap();
    let again = store.git_blame(PROJECT, "src/a.rs").unwrap().unwrap();
    assert_eq!((again.lines, again.hunks.len()), (1, 1));
    assert_eq!(store.git_blame(PROJECT, "src/other.rs").unwrap(), None);
    store.clear_git_history(PROJECT).unwrap();
    assert_eq!(store.git_blame(PROJECT, "src/a.rs").unwrap(), None);
    assert!(
        !bytes_of_file_and_log(&db).contains(NAME),
        "the name outlives the history"
    );
}

/// A store under the display Pseudonym that holds a blame of the file "a" by one author.
#[cfg(test)]
fn with_one_blame(db: &TempDb) -> ProjectDb {
    let store = open(db, AuthorDisplay::Pseudonym);
    let read = blame_of(1, &[(ADDRESS, NAME)], &[(1, 1, Some(0))]);
    store.store_git_blame(PROJECT, "a", &read, 1).unwrap();
    store
}

#[test]
fn a_blame_keeps_no_name_while_the_display_keeps_none() {
    let db = TempDb::new();
    let store = with_one_blame(&db);
    let stored = store.git_blame(PROJECT, "a").unwrap().unwrap();
    let author = stored.hunks[0].author.as_ref().unwrap();
    assert!(author.name.is_none() && author.pseudonym.starts_with("P-"));
    assert!(!bytes_of_file_and_log(&db).contains(NAME));
}

#[test]
fn another_depth_removes_the_stored_blames_and_the_same_depth_keeps_them() {
    let db = TempDb::new();
    let store = with_one_blame(&db);
    let mut settings = store.git_settings(PROJECT).unwrap();
    store.store_git_settings(PROJECT, &settings).unwrap();
    assert!(store.git_blame(PROJECT, "a").unwrap().is_some());
    settings.depth_months = Some(3);
    store.store_git_settings(PROJECT, &settings).unwrap();
    assert_eq!(store.git_blame(PROJECT, "a").unwrap(), None);
}
