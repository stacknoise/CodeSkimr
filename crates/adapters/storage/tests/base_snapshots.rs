//! A base snapshot is the base of a comparison and no part of the history (ADR 0305).
#![cfg(test)]

#[cfg(test)]
mod common;

use std::sync::atomic::AtomicBool;

use codeskimr_application::ports::SnapshotStore;
use codeskimr_domain::ScanMode;
use codeskimr_storage::ProjectDb;
use common::{PROJECT, TempDb, data, file, header, project};
use rusqlite::Connection;

/// Queries that name `snapshots` and need no filter: each asks for a snapshot by its id, counts or
/// deletes everywhere, or reads rows of the scan list where a base scan belongs.
const BY_ID_QUERIES: &[&str] = &[
    "MAX_SNAPSHOT_ID",
    "SNAPSHOT_SCAN_SET",
    "SNAPSHOT_CONFIRM",
    "SNAPSHOT_PROJECT",
    "SNAPSHOT_TOTALS",
    "SNAPSHOT_PRUNE",
    "SNAPSHOT_EXPIRED_OLDEST",
    "SNAPSHOT_EXISTS",
    "SNAPSHOT_NAMING_SET",
    "SNAPSHOT_NAMING_OF",
    "SNAPSHOT_NAMES_SET",
    "SNAPSHOT_NAMES_STORED",
    "SNAPSHOT_AMBIGUOUS_SET",
    "SNAPSHOT_AMBIGUOUS",
    "SNAPSHOT_REFERENCES",
    "SNAPSHOT_RELEASE_SET",
    "SNAPSHOT_INSERT",
    "TREND_POINT_SIZES",
    "REVIEW_SCOPE_SET",
    // Global counters and the sweep, which delete base snapshots like any other.
    "MAX_ID",
    "SCAN_LOG_OF_EXPIRED_DELETE",
    // Rows per scan of the list, where a base scan belongs; the mark is read from the snapshot.
    "SCAN_HISTORY",
    "BASE_SNAPSHOTS_EXPIRE",
    "SNAPSHOT_BASE_MARK",
    "SCAN_STEPS",
    // Only a snapshot of the history can be named a release (`SNAPSHOT_KEPT` filters).
    "RELEASE_NAME_TAKEN",
    "RELEASES",
    "RELEASE_SNAPSHOT",
];

/// A file database with `count` full scans of one file each, snapshots 10, 20, 30 and so on.
fn store_with(db: &TempDb, count: u64) -> ProjectDb {
    let store = ProjectDb::open(&db.0, std::num::NonZeroU32::new(9).unwrap()).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    for number in 1..=count {
        let id = number * 10;
        let mut scan = data(header(id, ScanMode::Full));
        scan.files = vec![file(id, id + 1, "a.cs", &format!("h{id}"))];
        store.persist(scan).unwrap();
    }
    store
}

/// The ids of the snapshots the list of scans shows, newest first.
fn listed(store: &ProjectDb) -> Vec<u64> {
    store
        .scan_history(PROJECT)
        .unwrap()
        .iter()
        .map(|row| row.snapshot.get())
        .collect()
}

/// The ids of the snapshots the list of scans shows, with the mark of the base ones.
fn marked(store: &ProjectDb) -> Vec<(u64, bool)> {
    store
        .scan_history(PROJECT)
        .unwrap()
        .iter()
        .map(|row| (row.snapshot.get(), row.base_scan))
        .collect()
}

fn mark_base(db: &TempDb, ids: &[u64]) {
    let conn = Connection::open(&db.0).unwrap();
    for id in ids {
        conn.execute(
            "UPDATE snapshots SET base_only = 1 WHERE id = ?1",
            [i64::try_from(*id).unwrap()],
        )
        .unwrap();
    }
}

#[test]
fn the_newest_snapshot_ignores_a_base_snapshot() {
    let db = TempDb::new();
    let store = store_with(&db, 3);
    mark_base(&db, &[30]);
    assert_eq!(
        store.latest_snapshot(PROJECT).unwrap().unwrap().id.get(),
        20
    );
}

#[test]
fn the_list_of_scans_marks_a_base_snapshot() {
    let db = TempDb::new();
    let store = store_with(&db, 2);
    mark_base(&db, &[20]);
    let marks = marked(&store);
    assert_eq!(marks, vec![(20, true), (10, false)]);
}

#[test]
fn base_snapshots_neither_use_up_nor_lose_the_retention_of_the_history() {
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, std::num::NonZeroU32::new(2).unwrap()).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    for id in [10, 20] {
        store.persist(data(header(id, ScanMode::Full))).unwrap();
    }
    mark_base(&db, &[20]);
    for id in [30, 40] {
        store.persist(data(header(id, ScanMode::Full))).unwrap();
    }
    let kept = listed(&store);
    assert_eq!(kept, vec![40, 30, 20]);
}

#[test]
fn only_the_newest_base_snapshots_are_kept_and_their_rows_are_swept() {
    let db = TempDb::new();
    let store = store_with(&db, 5);
    mark_base(&db, &[20, 30, 40]);
    store.expire_base_snapshots(PROJECT, 2).unwrap();
    assert!(
        store
            .sweep_expired(PROJECT, &AtomicBool::new(false))
            .unwrap()
    );
    let left = listed(&store);
    assert_eq!(left, vec![50, 40, 30, 10]);
    let conn = Connection::open(&db.0).unwrap();
    let files: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM files WHERE snapshot_id = 21",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(files, 0);
}

/// Every query of the crate that names the table of snapshots filters the base ones or is on the
/// list of queries that ask for one snapshot by its id. The tables with a column `snapshot_id` that
/// hold per project figures (`trend_points`, `file_trend`) are covered by package 3, which writes no
/// such row for a base scan (ADR 0305).
#[test]
fn every_query_on_snapshots_filters_the_base_ones_or_asks_by_id() {
    let mut open: Vec<String> = Vec::new();
    for path in sources(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src")) {
        let source = std::fs::read_to_string(&path).unwrap();
        for block in source.split("pub const ").skip(1) {
            let name = block.split(':').next().unwrap_or_default();
            let text = block.split(";\n").next().unwrap_or_default();
            let names_table = text
                .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .any(|w| w == "snapshots");
            let guarded = text.contains("base_only = 0") || BY_ID_QUERIES.contains(&name);
            if names_table && !guarded {
                open.push(name.to_owned());
            }
        }
    }
    assert_eq!(open, Vec::<String>::new());
}

fn sources(folder: std::path::PathBuf) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(sources(path));
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            found.push(path);
        }
    }
    found
}

/// A scan that is written as a base scan marks its snapshot, writes no trend point and keeps only
/// the newest `kept` base snapshots, while the history stays as it is.
#[test]
fn a_base_scan_is_marked_leaves_no_trend_point_and_replaces_the_oldest_base() {
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, std::num::NonZeroU32::new(9).unwrap()).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    let mut history = data(header(10, ScanMode::Full));
    history.files = vec![file(10, 11, "a.cs", "h10")];
    store.persist(history).unwrap();
    for id in [20, 30] {
        let mut base = data(header(id, ScanMode::Full));
        base.files = vec![file(id, id + 1, "a.cs", &format!("h{id}"))];
        base.base_kept = Some(1);
        store.persist(base).unwrap();
    }
    assert!(
        store
            .sweep_expired(PROJECT, &AtomicBool::new(false))
            .unwrap()
    );
    let marks = marked(&store);
    assert_eq!(marks, vec![(30, true), (10, false)]);
    let conn = Connection::open(&db.0).unwrap();
    let points: i64 = conn
        .query_row("SELECT COUNT(*) FROM trend_points", [], |row| row.get(0))
        .unwrap();
    let file_points: i64 = conn
        .query_row("SELECT COUNT(*) FROM file_trend", [], |row| row.get(0))
        .unwrap();
    assert_eq!((points, file_points), (1, 1));
    assert_eq!(
        store.latest_snapshot(PROJECT).unwrap().unwrap().id.get(),
        10
    );
}
