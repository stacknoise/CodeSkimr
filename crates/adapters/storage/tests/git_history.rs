//! The settings and the stored data of the Git history (ADR 0263, package 2).

#[cfg(test)]
mod common;

use std::fs;
use std::num::NonZeroU32;

use codeskimr_application::ports::GitHistoryStore;
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{AuthorDisplay, GitHistoryCounts, GitHistorySettings, ProjectId};
use codeskimr_storage::ProjectDb;
use common::{PROJECT, TempDb, project};
use rusqlite::Connection;

/// A name that must not stay anywhere in the file after it was erased.
const REAL_NAME: &str = "Grace Hopper-Canary";
const ADDRESS_KEY: &str = "k-4f2a";
/// Text of the other tables that "delete history" must not leave behind.
const CANARIES: [&str; 3] = [
    "Canary-Subject-7731",
    "src/Canary-Path-7731.rs",
    "#CANARY-7731",
];

#[cfg(test)]
/// A file database of project 1 with one author who has a name, and two commits.
fn filled(db: &TempDb) -> ProjectDb {
    let store = ProjectDb::open(&db.0, NonZeroU32::new(3).unwrap()).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    store
        .store_git_settings(PROJECT, &GitHistorySettings::default())
        .unwrap();
    let conn = Connection::open(&db.0).unwrap();
    conn.execute(
        "INSERT INTO git_authors (key, pseudonym, display_name) VALUES (?1, 'Person A', ?2)",
        [ADDRESS_KEY, REAL_NAME],
    )
    .unwrap();
    for hash in ["c1", "c2"] {
        conn.execute(
            "INSERT INTO git_commits (hash, committed, author_key, subject, branch) VALUES (?1, 1, ?2, ?3, 'main')",
            [hash, ADDRESS_KEY, CANARIES[0]],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO git_file_changes (commit_hash, path, added, removed) VALUES (?1, ?2, 1, 0)",
            [hash, CANARIES[1]],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO git_tickets (commit_hash, ticket) VALUES (?1, ?2)",
            [hash, CANARIES[2]],
        )
        .unwrap();
    }
    store
}

#[cfg(test)]
/// Whether the name is anywhere in the file or in its write-ahead log, read while the store that
/// wrote it is still open: closing the last connection would checkpoint the log and prove nothing.
#[cfg(test)]
fn held_anywhere(db: &TempDb, needle: &str) -> bool {
    let mut bytes = fs::read(&db.0).unwrap();
    let mut wal = db.0.clone().into_os_string();
    wal.push("-wal");
    bytes.extend(fs::read(wal).unwrap_or_default());
    String::from_utf8_lossy(&bytes).contains(needle)
}

#[cfg(test)]
fn registered() -> ProjectDb {
    let store = common::store(3);
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    store
}

#[test]
fn a_project_that_chose_nothing_reads_no_history_and_shows_names_in_the_interface_only() {
    let settings = registered().git_settings(PROJECT).unwrap();
    assert!(!settings.enabled, "the switch is off");
    assert_eq!(settings.depth_months, Some(12));
    assert_eq!(settings.display, AuthorDisplay::Name);
    assert!(!settings.names_in_exports, "no name leaves by default");
}

#[test]
fn the_settings_round_trip_including_all_of_the_history() {
    let store = registered();
    let chosen = GitHistorySettings {
        enabled: true,
        depth_months: None,
        display: AuthorDisplay::Initials,
        names_in_exports: true,
    };
    store.store_git_settings(PROJECT, &chosen).unwrap();
    assert_eq!(store.git_settings(PROJECT).unwrap(), chosen);
}

#[test]
fn an_unknown_project_is_refused() {
    let store = registered();
    let other = ProjectId::new(9);
    assert_eq!(
        store.git_settings(other).unwrap_err().code(),
        ErrorCode::ProjectNotFound
    );
    assert_eq!(
        store.clear_git_history(other).unwrap_err().code(),
        ErrorCode::ProjectNotFound
    );
}

#[test]
fn a_display_without_names_erases_the_stored_names_for_good() {
    let db = TempDb::new();
    let store = filled(&db);
    let pseudonym = GitHistorySettings {
        display: AuthorDisplay::Pseudonym,
        ..GitHistorySettings::default()
    };
    store.store_git_settings(PROJECT, &pseudonym).unwrap();
    let conn = Connection::open(&db.0).unwrap();
    let name: Option<String> = conn
        .query_row("SELECT display_name FROM git_authors", [], |row| row.get(0))
        .unwrap();
    assert_eq!(name, None, "the name is gone");
    let counts = store.git_counts(PROJECT).unwrap();
    assert_eq!(
        counts,
        GitHistoryCounts {
            commits: 2,
            authors: 1
        }
    );
    assert!(
        !held_anywhere(&db, REAL_NAME),
        "the name stays neither in the file nor in the log, while the store is open"
    );
}

#[test]
fn a_display_with_names_keeps_them() {
    let db = TempDb::new();
    let store = filled(&db);
    let initials = GitHistorySettings {
        display: AuthorDisplay::Initials,
        ..GitHistorySettings::default()
    };
    store.store_git_settings(PROJECT, &initials).unwrap();
    let conn = Connection::open(&db.0).unwrap();
    let name: Option<String> = conn
        .query_row("SELECT display_name FROM git_authors", [], |row| row.get(0))
        .unwrap();
    assert_eq!(name.as_deref(), Some(REAL_NAME));
}

#[test]
fn deleting_the_history_empties_every_table_and_keeps_the_settings() {
    let db = TempDb::new();
    let store = filled(&db);
    let chosen = GitHistorySettings {
        enabled: true,
        ..GitHistorySettings::default()
    };
    store.store_git_settings(PROJECT, &chosen).unwrap();
    let removed = store.clear_git_history(PROJECT).unwrap();
    assert_eq!(
        removed,
        GitHistoryCounts {
            commits: 2,
            authors: 1
        }
    );
    assert_eq!(
        store.git_counts(PROJECT).unwrap(),
        GitHistoryCounts::default()
    );
    assert_eq!(store.git_settings(PROJECT).unwrap(), chosen);
    let conn = Connection::open(&db.0).unwrap();
    for table in [
        "git_file_changes",
        "git_tickets",
        "git_commits",
        "git_authors",
    ] {
        let rows: i64 = conn
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(rows, 0, "{table}");
    }
    for canary in [REAL_NAME, CANARIES[0], CANARIES[1], CANARIES[2]] {
        assert!(
            !held_anywhere(&db, canary),
            "{canary} is gone with the history"
        );
    }
}

#[test]
fn a_reader_that_holds_the_log_delays_the_erasure_and_the_next_write_finishes_it() {
    let db = TempDb::new();
    let store = filled(&db);
    let reader = Connection::open(&db.0).unwrap();
    reader
        .execute_batch("BEGIN; SELECT COUNT(*) FROM git_authors;")
        .unwrap();
    let pseudonym = GitHistorySettings {
        display: AuthorDisplay::Pseudonym,
        ..GitHistorySettings::default()
    };
    store.store_git_settings(PROJECT, &pseudonym).unwrap();
    reader.execute_batch("COMMIT;").unwrap();
    store.store_git_settings(PROJECT, &pseudonym).unwrap();
    assert!(
        !held_anywhere(&db, REAL_NAME),
        "once the reader is gone the next write has cut the log"
    );
}

#[test]
fn the_salt_is_made_once_and_stays_in_the_file() {
    let db = TempDb::new();
    let store = filled(&db);
    let conn = Connection::open(&db.0).unwrap();
    let salt = |conn: &Connection| -> Vec<u8> {
        conn.query_row("SELECT salt FROM git_salt", [], |row| row.get(0))
            .unwrap()
    };
    let first = salt(&conn);
    assert_eq!(first.len(), 32);
    store
        .store_git_settings(PROJECT, &GitHistorySettings::default())
        .unwrap();
    store.clear_git_history(PROJECT).unwrap();
    assert_eq!(salt(&conn), first, "a change or a deletion keeps the salt");
}

#[test]
fn a_stored_depth_that_is_no_depth_falls_back_to_the_standard_and_never_to_all() {
    let db = TempDb::new();
    let store = filled(&db);
    let conn = Connection::open(&db.0).unwrap();
    for stored in [-5_i64, 100_000, i64::MAX] {
        conn.execute(
            "UPDATE project_settings SET value = ?1 WHERE key = 'git_history_depth_months'",
            [stored],
        )
        .unwrap();
        assert_eq!(
            store.git_settings(PROJECT).unwrap().depth_months,
            Some(12),
            "{stored}"
        );
    }
    conn.execute(
        "UPDATE project_settings SET value = 0 WHERE key = 'git_history_depth_months'",
        [],
    )
    .unwrap();
    assert_eq!(
        store.git_settings(PROJECT).unwrap().depth_months,
        None,
        "0 is all of it"
    );
}
