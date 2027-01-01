//! The database file: reopening, migrations and pruning on disk.

#[cfg(test)]
mod common;

use std::num::NonZeroU32;

use codeskimr_application::ports::{
    Level2Replacement, PendingReference, ProjectRepository, Receiver, SnapshotData, SnapshotStore,
    SymbolFingerprints,
};
use codeskimr_domain::{
    FileId, Fingerprint, Fingerprints, LanguageId, MetricKind, QualifiedName, ReferenceKind,
    RelativePath, ScanMode, SnapshotId, Symbol, SymbolId, SymbolKind, SymbolOrigin,
};
use codeskimr_storage::{ProjectDb, StoreOptions};
use common::{PROJECT, TempDb, code_of, data, file, header, metric, project, reference, symbol};
use rusqlite::Connection;

#[cfg(test)]
fn keep(count: u32) -> NonZeroU32 {
    NonZeroU32::new(count).unwrap()
}

#[test]
fn file_database_is_created_and_survives_reopening() {
    let db = TempDb::new();
    {
        let store = ProjectDb::open(&db.0, keep(3)).unwrap();
        store.save_project(&project(1, "/work/app", &[])).unwrap();
    }
    let store = ProjectDb::open(&db.0, keep(3)).unwrap();
    assert_eq!(store.project(PROJECT).unwrap().name.as_str(), "project 1");
}

#[test]
fn file_database_uses_wal_and_the_current_schema_version() {
    let db = TempDb::new();
    ProjectDb::open(&db.0, keep(3)).unwrap();
    let conn = Connection::open(&db.0).unwrap();
    let mode: String = conn
        .pragma_query_value(None, "journal_mode", |row| row.get(0))
        .unwrap();
    let version: i64 = conn
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!((mode.as_str(), version), ("wal", 78));
}

#[test]
fn the_questions_about_a_ticket_use_the_index_on_the_ticket() {
    let db = TempDb::new();
    ProjectDb::open(&db.0, keep(3)).unwrap();
    let conn = Connection::open(&db.0).unwrap();
    let plan: String = conn
        .query_row(
            "EXPLAIN QUERY PLAN SELECT commit_hash FROM git_tickets WHERE ticket = ?1",
            ["T-1"],
            |row| row.get(3),
        )
        .unwrap();
    assert!(plan.contains("git_tickets_ticket"), "{plan}");
}

#[test]
fn a_version_one_database_gets_projects_without_a_credential() {
    let db = TempDb::new();
    std::fs::create_dir_all(db.0.parent().unwrap()).unwrap();
    let conn = Connection::open(&db.0).unwrap();
    conn.execute_batch(include_str!("../migrations/0001_initial.sql"))
        .unwrap();
    conn.execute(
        "INSERT INTO projects (id, name, source_kind, location, branch) \
         VALUES (1, 'old', 'git', 'https://example.org/a.git', 'main')",
        [],
    )
    .unwrap();
    conn.pragma_update(None, "user_version", 1).unwrap();
    drop(conn);

    let store = ProjectDb::open(&db.0, keep(3)).unwrap();
    let loaded = store.project(PROJECT).unwrap();
    assert!(matches!(
        loaded.source,
        codeskimr_domain::ProjectSource::Git {
            credential: None,
            ..
        }
    ));
}

#[test]
fn database_of_a_newer_version_is_refused() {
    let db = TempDb::new();
    ProjectDb::open(&db.0, keep(3)).unwrap();
    Connection::open(&db.0)
        .unwrap()
        .pragma_update(None, "user_version", 99)
        .unwrap();
    let error = ProjectDb::open(&db.0, keep(3)).unwrap_err();
    assert_eq!(code_of(&error), "STO-301");
}

#[test]
fn a_folder_instead_of_a_file_is_a_database_failure() {
    let db = TempDb::new();
    let folder = db.0.parent().unwrap();
    std::fs::create_dir_all(folder).unwrap();
    let error = ProjectDb::open(folder, keep(3)).unwrap_err();
    assert_eq!(code_of(&error), "STO-601");
}

/// The warning and the left-out file of a scan, with the hash the file had.
#[cfg(test)]
fn add_notes_of_the_scan(scan: &mut SnapshotData, base: u64) {
    scan.warnings = vec![codeskimr_application::ports::ScanWarning {
        code: codeskimr_codes::ErrorCode::AmbiguousReference,
        count: base,
        detail: None,
    }];
    scan.left_out = vec![codeskimr_application::ports::LeftOut {
        path: RelativePath::new("old.txt").unwrap(),
        code: codeskimr_codes::ErrorCode::FileEncodingUnsupported,
        kept: false,
    }];
    scan.skipped = vec![codeskimr_application::ports::SkippedFile {
        path: RelativePath::new("old.txt").unwrap(),
        language: LanguageId::new("csharp").unwrap(),
        content_hash: codeskimr_domain::ContentHash::new("h").unwrap(),
        code: codeskimr_codes::ErrorCode::FileEncodingUnsupported,
    }];
}

/// A scan with one file, a class with a method, a reference, metrics and a fingerprint.
#[cfg(test)]
fn scan_with_every_table(snapshot: u64, base: u64) -> SnapshotData {
    let mut scan = data(header(snapshot, ScanMode::Full));
    scan.files = vec![file(snapshot, base, "a.cs", "h")];
    scan.symbols = vec![
        symbol(base + 1, base, SymbolKind::Class, "App.A", None),
        symbol(
            base + 2,
            base,
            SymbolKind::Method,
            "App.A.M",
            Some(base + 1),
        ),
    ];
    scan.references = vec![reference(base + 3, base, base + 2, base + 1)];
    scan.metrics = vec![
        metric(base + 1, MetricKind::Loc, 10.0),
        metric(base + 2, MetricKind::CyclomaticComplexity, 2.0),
        metric(base + 1, MetricKind::EfferentCoupling, 1.0),
    ];
    scan.parse_micros = vec![(LanguageId::new("csharp").unwrap(), base)];
    add_notes_of_the_scan(&mut scan, base);
    scan.pending = vec![PendingReference {
        arguments: None,
        type_arguments: None,
        from: SymbolId::new(base + 2),
        file: FileId::new(base),
        span: common::span(2),
        kind: ReferenceKind::Call,
        target: QualifiedName::new("App.A").unwrap(),
        receiver: Some(Receiver::Own),
    }];
    scan.fingerprints = vec![SymbolFingerprints {
        symbol: SymbolId::new(base + 1),
        fingerprints: Fingerprints::from_entries(vec![Fingerprint {
            hash: base,
            position: 0,
        }]),
    }];
    scan
}

/// Persists the full scans 10 and 20 of project 1.
#[cfg(test)]
fn persist_two_scans(store: &ProjectDb) {
    for (snapshot, base) in [(10, 100), (20, 200)] {
        store
            .persist(scan_with_every_table(snapshot, base))
            .unwrap();
    }
}

#[test]
fn pruned_snapshots_leave_no_rows_behind() {
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(1)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    persist_two_scans(&store);
    sweep(&store);
    let conn = Connection::open(&db.0).unwrap();
    for (table, expected) in [
        ("snapshots", 1),
        ("files", 1),
        ("symbols", 2),
        ("symbol_references", 1),
        ("metrics", 3),
        ("symbol_rows", 2),
        ("metric_rows", 2),
        ("coupling_rows", 1),
        ("search_index", 2),
        ("usage_counts", 1),
        ("type_summary", 1),
        ("fingerprints", 1),
        ("parse_times", 1),
        ("snapshot_warnings", 1),
        ("snapshot_left_out", 1),
        ("snapshot_skipped_files", 1),
        ("pending_references", 1),
    ] {
        assert_eq!(rows_of(&conn, table), expected, "table {table}");
    }
}

/// The symbols and references of a snapshot and of its point in `trend_points`.
fn sizes(conn: &Connection, snapshot: i64) -> rusqlite::Result<((i64, i64), (i64, i64))> {
    let read =
        |query: &str| conn.query_row(query, [snapshot], |row| Ok((row.get(0)?, row.get(1)?)));
    Ok((
        read("SELECT symbols, refs FROM snapshots WHERE id = ?1")?,
        read("SELECT symbols, refs FROM trend_points WHERE snapshot_id = ?1")?,
    ))
}

#[test]
fn level_two_counts_the_point_of_the_trend_again_like_the_snapshot() {
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(3)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    store.persist(scan_with_every_table(10, 100)).unwrap();
    let conn = Connection::open(&db.0).unwrap();
    assert_eq!(sizes(&conn, 10).unwrap(), ((2, 1), (2, 1)));
    let created = Symbol {
        origin: SymbolOrigin::Index,
        ..symbol(900, 100, SymbolKind::Struct, "App.Gen", Some(101))
    };
    store
        .replace_level2(Level2Replacement {
            snapshot: SnapshotId::new(10),
            files: vec![FileId::new(100)],
            symbols: vec![created],
            references: Vec::new(),
            disowned: Vec::new(),
        })
        .unwrap();
    let (snapshot, point) = sizes(&conn, 10).unwrap();
    assert_eq!(snapshot.0, 3, "the snapshot counts the created symbol");
    assert_eq!(point, snapshot, "the point of the trend says the same");
}

#[test]
fn the_key_figures_of_every_scan_stay_after_the_sweep_deleted_its_snapshot() {
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(1)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    persist_two_scans(&store);
    sweep(&store);
    let conn = Connection::open(&db.0).unwrap();
    assert_eq!(rows_of(&conn, "snapshots"), 1);
    let points: Vec<(i64, i64)> = conn
        .prepare("SELECT snapshot_id, files FROM trend_points ORDER BY id")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        points.iter().map(|point| point.0).collect::<Vec<_>>(),
        [10, 20],
        "one point per scan, also for the snapshot that the sweep deleted"
    );
}

#[test]
fn the_history_of_a_file_stays_after_the_sweep_deleted_its_snapshot() {
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(1)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    persist_two_scans(&store);
    sweep(&store);
    let conn = Connection::open(&db.0).unwrap();
    let rows: Vec<(i64, i64)> = conn
        .prepare("SELECT snapshot_id, baseline FROM file_trend ORDER BY id")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        rows.first(),
        Some(&(10, 1)),
        "the first sighting is the baseline"
    );
    assert!(
        rows.iter().skip(1).all(|row| row.1 == 0),
        "later rows are changes, not baselines"
    );
}

#[test]
fn the_hotspots_count_the_changes_of_the_files_in_the_window() {
    use codeskimr_application::ports::FileHistory;
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(2)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    persist_two_scans(&store);
    let conn = Connection::open(&db.0).unwrap();
    let times: Vec<i64> = conn
        .prepare("SELECT created FROM trend_points ORDER BY id")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(times.len(), 2);
    conn.execute(
        "INSERT INTO file_trend (project_id, path, snapshot_id, created, content_hash, loc, cc_max, baseline) \
         SELECT project_id, path, 20, ?1, 'other', loc, 9, 0 FROM file_trend ORDER BY id LIMIT 1",
        [times[1]],
    )
    .unwrap();
    let project = codeskimr_domain::ProjectId::new(1);
    let all = store.hotspots(project, 30, 10, None).unwrap();
    assert_eq!(all.scans, 2);
    assert_eq!(all.files.len(), 1);
    assert_eq!(all.total, 1);
    assert_eq!((all.files[0].changes, all.files[0].complexity), (1, 9));
    assert_eq!(
        all.files[0].complexity_before,
        Some(2),
        "a file younger than the window is compared with its first record"
    );
    let newest = store.hotspots(project, 1, 10, None).unwrap();
    assert_eq!(newest.scans, 1);
    assert!(newest.files[0].complexity_before.is_some());
    let series = store.file_series(project, &all.files[0].path, 30).unwrap();
    assert_eq!(series.len(), 2);
    assert!(series[1].changed || times[0] == times[1]);
}

#[test]
fn the_scan_changes_group_the_changed_files_by_scan_and_mark_vanished_ones() {
    use codeskimr_application::ports::FileHistory;
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(2)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    persist_two_scans(&store);
    let conn = Connection::open(&db.0).unwrap();
    let time: i64 = conn
        .query_row("SELECT MAX(created) FROM trend_points", [], |row| {
            row.get(0)
        })
        .unwrap();
    conn.execute(
        "INSERT INTO file_trend (project_id, path, snapshot_id, created, content_hash, loc, cc_max, baseline) \
         SELECT project_id, path, 20, ?1, 'other', loc, 9, 0 FROM file_trend ORDER BY id LIMIT 1",
        [time],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO file_trend (project_id, path, snapshot_id, created, content_hash, loc, cc_max, baseline) \
         VALUES (1, 'gone.rs', 20, ?1, 'x', 1, 1, 0)",
        [time],
    )
    .unwrap();
    let project = codeskimr_domain::ProjectId::new(1);
    let scans = store.scan_changes(project, 30, None).unwrap();
    let changed = scans.iter().find(|scan| scan.snapshot == 20).unwrap();
    assert_eq!(changed.changed, 2, "the vanished file counts as changed");
    assert_eq!(
        changed.paths.len(),
        1,
        "but only the existing one is listed"
    );
    assert!(!changed.after_update);
    let gone = store.first_types(project, &["gone.rs".to_owned()]).unwrap();
    assert_eq!(gone.len(), 0, "a vanished file has no first type");
}

#[test]
fn the_hotspots_and_scan_changes_can_be_cut_to_one_language() {
    use codeskimr_application::ports::FileHistory;
    use codeskimr_domain::{LanguageId, ProjectId};
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(2)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    persist_two_scans(&store);
    let conn = Connection::open(&db.0).unwrap();
    let time: i64 = conn
        .query_row("SELECT MAX(created) FROM trend_points", [], |row| {
            row.get(0)
        })
        .unwrap();
    conn.execute(
        "INSERT INTO file_trend (project_id, path, snapshot_id, created, content_hash, loc, cc_max, baseline) \
         SELECT project_id, path, 20, ?1, 'other', loc, 9, 0 FROM file_trend ORDER BY id LIMIT 1",
        [time],
    )
    .unwrap();
    let project = ProjectId::new(1);
    let (own, other) = (
        LanguageId::new("csharp").unwrap(),
        LanguageId::new("python").unwrap(),
    );
    let found = store.hotspots(project, 30, 10, Some(&own)).unwrap();
    assert_eq!((found.files.len(), found.total), (1, 1));
    let none = store.hotspots(project, 30, 10, Some(&other)).unwrap();
    assert_eq!((none.files.len(), none.total), (0, 0));
    let scans = store.scan_changes(project, 30, Some(&other)).unwrap();
    let cut = scans.iter().find(|scan| scan.snapshot == 20).unwrap();
    assert_eq!(
        cut.changed, 1,
        "the language does not change what a scan counts"
    );
    assert_eq!(cut.paths.len(), 0);
}

/// A store with two scans and two commits of the file of the scan, at 1000 and 2000, the second
/// together with a file that the scan does not hold.
#[cfg(test)]
fn store_with_commits(db: &TempDb) -> ProjectDb {
    use codeskimr_application::ports::GitHistoryStore;
    use codeskimr_domain::{CommitHash, GitCommitRead, GitFileChange};
    let store = ProjectDb::open(&db.0, keep(2)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    persist_two_scans(&store);
    let path: String = Connection::open(&db.0)
        .unwrap()
        .query_row(
            "SELECT path FROM file_trend ORDER BY id LIMIT 1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let commit = |number: u8, committed: i64, file: &str| GitCommitRead {
        hash: CommitHash::new(format!("{number:040x}")).unwrap(),
        committed,
        author_email: "ada@example.org".to_owned(),
        author_name: "Ada".to_owned(),
        subject: "s".to_owned(),
        files: file
            .split(' ')
            .map(|name| GitFileChange::path_only(name.to_owned()))
            .collect(),
    };
    let both = format!("{path} gone.cs");
    let commits = [commit(1, 1_000, &path), commit(2, 2_000, &both)];
    store.import_git_commits(PROJECT, &commits).unwrap();
    store
}

#[test]
fn the_git_hotspots_count_the_commits_of_the_files_of_the_newest_scan() {
    use codeskimr_application::ports::GitHistoryStore;
    use codeskimr_domain::LanguageId;
    let db = TempDb::new();
    let store = store_with_commits(&db);
    let all = store.git_hotspots(PROJECT, 0, 10, None).unwrap();
    assert_eq!(
        (all.files.len(), all.total, all.files[0].changes),
        (1, 1, 2)
    );
    let recent = store.git_hotspots(PROJECT, 1_500, 10, None).unwrap();
    assert_eq!(recent.files[0].changes, 1);
    let other = LanguageId::new("python").unwrap();
    let none = store.git_hotspots(PROJECT, 0, 10, Some(&other)).unwrap();
    assert_eq!((none.files.len(), none.total), (0, 0));
    assert_eq!(
        store.git_hotspots(PROJECT, 5_000, 10, None).unwrap().total,
        0
    );
}

#[test]
fn the_git_commit_changes_name_the_files_of_the_newest_commits() {
    use codeskimr_application::ports::GitHistoryStore;
    use codeskimr_domain::LanguageId;
    let db = TempDb::new();
    let store = store_with_commits(&db);
    let all = store.git_commit_changes(PROJECT, 0, None, 10).unwrap();
    let shape: Vec<_> = all
        .commits
        .iter()
        .map(|commit| (commit.created, commit.changed, commit.paths.len()))
        .collect();
    assert_eq!(
        (shape, all.truncated),
        (vec![(1_000, 1, 1), (2_000, 2, 2)], false)
    );
    let cut = store.git_commit_changes(PROJECT, 0, None, 1).unwrap();
    assert_eq!(
        (cut.commits.len(), cut.commits[0].created, cut.truncated),
        (1, 2_000, true)
    );
    let other = LanguageId::new("python").unwrap();
    let none = store
        .git_commit_changes(PROJECT, 0, Some(&other), 10)
        .unwrap();
    assert_eq!(none.commits[1].changed, 2);
    assert_eq!(none.commits[1].paths.len(), 0);
    assert_eq!(
        store
            .git_commit_changes(PROJECT, 5_000, None, 10)
            .unwrap()
            .commits
            .len(),
        0
    );
}

#[test]
fn the_files_of_one_language_are_listed_for_a_snapshot() {
    use codeskimr_application::ports::CodeIndex;
    use codeskimr_domain::{LanguageId, ProjectId};
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(2)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    persist_two_scans(&store);
    let snapshot = store
        .latest_snapshot(ProjectId::new(1))
        .unwrap()
        .unwrap()
        .id;
    let own = LanguageId::new("csharp").unwrap();
    assert!(!store.language_files(snapshot, &own).unwrap().is_empty());
    let other = LanguageId::new("python").unwrap();
    assert_eq!(store.language_files(snapshot, &other).unwrap().len(), 0);
}

#[test]
fn the_code_map_lists_the_files_of_the_newest_snapshot_largest_first() {
    use codeskimr_application::ports::CodeMapRead;
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(2)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    persist_two_scans(&store);
    let project = codeskimr_domain::ProjectId::new(1);
    let map = store.code_map(project, 10).unwrap();
    assert_eq!(u32::try_from(map.files.len()).unwrap(), map.total);
    assert!(map.files.windows(2).all(|pair| pair[0].loc >= pair[1].loc));
    assert_eq!(map.others_loc, 0);
    assert!(map.snapshot.is_some());
    let cut = store.code_map(project, 0).unwrap();
    assert_eq!(cut.files.len(), 0);
    assert_eq!(cut.total, map.total);
}

/// Deletes the snapshots that the retention hid (ADR 0179), as the sweep after a scan does.
#[cfg(test)]
fn sweep(store: &ProjectDb) {
    let finished = store
        .sweep_expired(PROJECT, &std::sync::atomic::AtomicBool::new(false))
        .unwrap();
    assert!(finished);
}

/// Number of rows of a table.
#[cfg(test)]
fn rows_of(conn: &Connection, table: &str) -> i64 {
    conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
        row.get(0)
    })
    .unwrap()
}

/// A scan of one file `a.cs` (id `base`) with two symbols, a reference between them and a
/// fingerprint, followed by an incremental scan that adds `b.cs` with a reference into `a.cs`.
#[cfg(test)]
fn full_then_incremental(store: &ProjectDb) {
    store.persist(scan_with_every_table(10, 100)).unwrap();
    let mut next = data(header(20, ScanMode::Incremental));
    next.files = vec![file(20, 200, "b.cs", "h")];
    next.symbols = vec![symbol(201, 200, SymbolKind::Class, "App.B", None)];
    next.references = vec![reference(202, 200, 201, 101)];
    store.persist(next).unwrap();
}

#[test]
fn an_incremental_scan_shares_references_and_fingerprints_instead_of_copying_them() {
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(5)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    full_then_incremental(&store);
    let conn = Connection::open(&db.0).unwrap();
    // One reference of the first scan, one new one; the fingerprint is stored once.
    assert_eq!(rows_of(&conn, "symbol_references"), 2);
    assert_eq!(rows_of(&conn, "fingerprints"), 1);
    // The symbols and metrics of `a.cs` exist once: two of the first scan, one of the second.
    assert_eq!(rows_of(&conn, "symbol_rows"), 3);
    assert_eq!(rows_of(&conn, "metric_rows"), 2);
    assert_eq!(
        rows_of(&conn, "pending_references"),
        1,
        "the names of the carried file are stored once"
    );
    let seen = |snapshot: i64| -> i64 {
        conn.query_row(
            "SELECT COUNT(*) FROM snapshot_references WHERE snapshot_id = ?1",
            [snapshot],
            |row| row.get(0),
        )
        .unwrap()
    };
    assert_eq!(seen(10), 1);
    assert_eq!(seen(20), 2);
}

#[test]
fn pruning_keeps_the_shared_rows_another_snapshot_still_contains() {
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(1)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    full_then_incremental(&store);
    sweep(&store);
    let conn = Connection::open(&db.0).unwrap();
    // Only snapshot 20 is left: it still contains the carried file with its reference and
    // fingerprint.
    assert_eq!(rows_of(&conn, "snapshots"), 1);
    assert_eq!(rows_of(&conn, "symbol_references"), 2);
    assert_eq!(rows_of(&conn, "fingerprints"), 1);
    assert_eq!(rows_of(&conn, "pending_references"), 1);
    store.persist(scan_with_every_table(30, 300)).unwrap();
    sweep(&store);
    // A full scan shares nothing with the snapshot it replaces.
    assert_eq!(rows_of(&conn, "symbol_references"), 1);
    assert_eq!(rows_of(&conn, "pending_references"), 1);
    assert_eq!(rows_of(&conn, "fingerprints"), 1);
}

/// A database that has run only `migrations`, at the schema version they make.
#[cfg(test)]
fn database_at_version(db: &TempDb, migrations: &[&str]) -> Connection {
    std::fs::create_dir_all(db.0.parent().unwrap()).unwrap();
    let conn = Connection::open(&db.0).unwrap();
    for migration in migrations {
        conn.execute_batch(migration).unwrap();
    }
    let version = i64::try_from(migrations.len()).unwrap();
    conn.pragma_update(None, "user_version", version).unwrap();
    conn
}

/// A version three database in which both snapshots hold the same file, symbols, reference and
/// fingerprint, as a carry copied them.
#[cfg(test)]
fn version_three_database(db: &TempDb) {
    let conn = database_at_version(
        db,
        &[
            include_str!("../migrations/0001_initial.sql"),
            include_str!("../migrations/0002_credential_reference.sql"),
            include_str!("../migrations/0003_fingerprints.sql"),
        ],
    );
    conn.execute_batch(
        "INSERT INTO projects (id, name, source_kind, location, branch)
           VALUES (1, 'old', 'folder', '/work/app', '');
         INSERT INTO snapshots (id, project_id, created, mode, files, symbols, refs)
           VALUES (10, 1, 0, 'full', 1, 2, 1), (20, 1, 1, 'incremental', 1, 2, 1);",
    )
    .unwrap();
    for snapshot in [10, 20] {
        conn.execute_batch(&format!(
            "INSERT INTO files (snapshot_id, id, path, language, content_hash, loc)
               VALUES ({snapshot}, 100, 'a.cs', 'csharp', 'h', 1);
             INSERT INTO symbols (snapshot_id, id, file_id, kind, name, qualified_name, parent_id,
               visibility, is_static, start_line, start_column, end_line, end_column, signature, doc)
               VALUES ({snapshot}, 101, 100, 'class', 'A', 'App.A', NULL, NULL, 0, 1, 0, 1, 1, NULL, NULL),
                      ({snapshot}, 102, 100, 'method', 'M', 'App.A.M', 101, NULL, 0, 1, 0, 1, 1, NULL, NULL);
             INSERT INTO symbol_references (snapshot_id, id, from_symbol, to_symbol, file_id,
               start_line, start_column, end_line, end_column, kind, confidence)
               VALUES ({snapshot}, 103, 102, 101, 100, 1, 0, 1, 1, 'call', 'certain');
             INSERT INTO fingerprints (snapshot_id, symbol_id, position, hash)
               VALUES ({snapshot}, 101, 0, 7);"
        ))
        .unwrap();
    }
    version_three_second_scan(&conn);
}

/// What only snapshot 20 of the version three database has: a new file with a class, a reference,
/// and a different value of a metric the two snapshots share.
#[cfg(test)]
fn version_three_second_scan(conn: &Connection) {
    conn.execute_batch(
        "INSERT INTO metrics (snapshot_id, symbol_id, kind, value)
           VALUES (10, 101, 'loc', 1.0), (20, 101, 'loc', 2.0);
         INSERT INTO files (snapshot_id, id, path, language, content_hash, loc)
           VALUES (20, 200, 'b.cs', 'csharp', 'h', 1);
         INSERT INTO symbols (snapshot_id, id, file_id, kind, name, qualified_name, parent_id,
           visibility, is_static, start_line, start_column, end_line, end_column, signature, doc)
           VALUES (20, 201, 200, 'class', 'B', 'App.B', NULL, NULL, 0, 1, 0, 1, 1, NULL, NULL);
         INSERT INTO symbol_references (snapshot_id, id, from_symbol, to_symbol, file_id,
           start_line, start_column, end_line, end_column, kind, confidence)
           VALUES (20, 204, 201, 101, 200, 1, 0, 1, 1, 'call', 'certain');",
    )
    .unwrap();
}

/// Rows of a view or table that a snapshot contains.
#[cfg(test)]
fn rows_in(conn: &Connection, table: &str, snapshot: i64) -> i64 {
    conn.query_row(
        &format!("SELECT COUNT(*) FROM {table} WHERE snapshot_id = ?1"),
        [snapshot],
        |row| row.get(0),
    )
    .unwrap()
}

#[test]
fn a_version_three_database_keeps_what_each_snapshot_contained() {
    let db = TempDb::new();
    version_three_database(&db);
    drop(ProjectDb::open(&db.0, keep(5)).unwrap());
    let conn = Connection::open(&db.0).unwrap();
    // Each row exists once; the reference of the second scan is not seen by the first.
    assert_eq!(rows_of(&conn, "symbol_references"), 2);
    assert_eq!(rows_of(&conn, "symbol_rows"), 3);
    assert_eq!(rows_of(&conn, "fingerprints"), 1);
    assert_eq!(rows_in(&conn, "snapshot_references", 10), 1);
    assert_eq!(rows_in(&conn, "snapshot_references", 20), 2);
    assert_eq!(rows_in(&conn, "symbols", 10), 2);
    assert_eq!(rows_in(&conn, "symbols", 20), 3);
    // The metric the snapshots shared has the value of the newest one.
    let loc: f64 = conn
        .query_row(
            "SELECT value FROM metrics WHERE snapshot_id = 10 AND symbol_id = 101",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert!((loc - 2.0).abs() < f64::EPSILON);
}

#[test]
fn pruning_right_after_a_migration_leaves_only_the_newest_snapshot() {
    let db = TempDb::new();
    version_three_database(&db);
    let store = ProjectDb::open(&db.0, keep(1)).unwrap();
    store.persist(scan_with_every_table(30, 300)).unwrap();
    sweep(&store);
    let conn = Connection::open(&db.0).unwrap();
    for (table, expected) in [
        ("snapshots", 1),
        ("symbol_rows", 2),
        ("metric_rows", 2),
        ("symbol_references", 1),
        ("fingerprints", 1),
    ] {
        assert_eq!(rows_of(&conn, table), expected, "table {table}");
    }
}

#[test]
fn a_rebuilt_reference_of_a_carried_file_is_not_seen_by_the_older_snapshot() {
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(5)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    store.persist(scan_with_every_table(10, 100)).unwrap();
    let mut next = data(header(20, ScanMode::Incremental));
    next.files = vec![file(20, 200, "b.cs", "h")];
    next.symbols = vec![symbol(201, 200, SymbolKind::Class, "App.B", None)];
    next.references = vec![reference(204, 100, 102, 101)];
    store.persist(next).unwrap();
    let conn = Connection::open(&db.0).unwrap();
    assert_eq!(rows_in(&conn, "snapshot_references", 10), 1);
    assert_eq!(rows_in(&conn, "snapshot_references", 20), 2);
}

/// The ways a scan can point at rows that it does not hold.
#[cfg(test)]
fn corruptions() -> Vec<fn(&mut SnapshotData)> {
    vec![
        |scan| {
            scan.symbols
                .push(symbol(900, 999, SymbolKind::Class, "X", None));
        },
        |scan| {
            scan.symbols
                .push(symbol(900, 100, SymbolKind::Method, "X.M", Some(999)));
        },
        |scan| scan.references.push(reference(901, 100, 998, 101)),
        |scan| scan.references.push(reference(901, 999, 102, 101)),
        |scan| scan.metrics.push(metric(997, MetricKind::Loc, 1.0)),
        |scan| {
            scan.fingerprints.push(SymbolFingerprints {
                symbol: SymbolId::new(996),
                fingerprints: Fingerprints::from_entries(vec![Fingerprint {
                    hash: 1,
                    position: 0,
                }]),
            });
        },
    ]
}

#[test]
fn a_snapshot_with_a_row_that_points_nowhere_is_refused_and_leaves_nothing_behind() {
    for (index, corrupt) in corruptions().into_iter().enumerate() {
        let db = TempDb::new();
        let store = ProjectDb::open(&db.0, keep(5)).unwrap();
        store.save_project(&project(1, "/work/app", &[])).unwrap();
        let mut scan = scan_with_every_table(10, 100);
        corrupt(&mut scan);
        let error = store.persist(scan).unwrap_err();
        assert_eq!(code_of(&error), "STO-901", "corruption {index}");
        let conn = Connection::open(&db.0).unwrap();
        for table in [
            "symbol_rows",
            "metric_rows",
            "symbol_references",
            "fingerprints",
        ] {
            assert_eq!(
                rows_of(&conn, table),
                0,
                "corruption {index}, table {table}"
            );
        }
    }
}

#[test]
fn the_verified_mark_of_a_reference_survives_storing_and_loading() {
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(3)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    let mut scan = scan_with_every_table(10, 100);
    scan.references[0].verified = true;
    store.persist(scan).unwrap();
    let conn = Connection::open(&db.0).unwrap();
    let verified: i64 = conn
        .query_row(
            "SELECT verified FROM snapshot_references WHERE snapshot_id = 10",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(verified, 1);
}

#[test]
fn a_version_five_database_gets_the_tool_report_tables() {
    use codeskimr_application::ports::ToolReportStore;
    let db = TempDb::new();
    let conn = database_at_version(
        &db,
        &[
            include_str!("../migrations/0001_initial.sql"),
            include_str!("../migrations/0002_credential_reference.sql"),
            include_str!("../migrations/0003_fingerprints.sql"),
            include_str!("../migrations/0004_shared_rows.sql"),
            include_str!("../migrations/0005_reference_verified.sql"),
        ],
    );
    drop(conn);

    let store = ProjectDb::open(&db.0, keep(3)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    assert_eq!(store.load(PROJECT).unwrap(), None);
}

#[test]
fn a_version_seven_database_has_no_naming_rules_for_its_old_snapshots() {
    let db = TempDb::new();
    let conn = database_at_version(
        &db,
        &[
            include_str!("../migrations/0001_initial.sql"),
            include_str!("../migrations/0002_credential_reference.sql"),
            include_str!("../migrations/0003_fingerprints.sql"),
            include_str!("../migrations/0004_shared_rows.sql"),
            include_str!("../migrations/0005_reference_verified.sql"),
            include_str!("../migrations/0006_level2_consent.sql"),
            include_str!("../migrations/0007_tool_reports.sql"),
        ],
    );
    conn.execute(
        "INSERT INTO projects (id, name, source_kind, location, branch) VALUES (?1, ?2, ?3, ?4, ?5)",
        (1, "older", "folder", "/work/legacy", ""),
    )
    .unwrap();
    conn.execute(
        "INSERT INTO snapshots (id, project_id, created, mode, files, symbols, refs) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?5, ?5)",
        (10, 1, 0, "full", 0),
    )
    .unwrap();
    drop(conn);
    let store = ProjectDb::open(&db.0, keep(3)).unwrap();
    assert_eq!(store.latest_naming_rules(PROJECT).unwrap(), None);
    assert!(
        !store.latest_state(PROJECT).unwrap().names_stored,
        "a snapshot from before the names were stored cannot be continued incrementally"
    );
    assert_eq!(
        store.latest_snapshot(PROJECT).unwrap().unwrap().id.get(),
        10
    );
}

#[test]
fn connections_registering_at_once_never_share_a_project_id() {
    let db = TempDb::new();
    let workers: Vec<_> = (0..4)
        .map(|worker| {
            let path = db.0.clone();
            std::thread::spawn(move || {
                let store = ProjectDb::open(&path, keep(3)).unwrap();
                (0..5)
                    .map(|round| {
                        let spec = project(0, &format!("/work/{worker}/{round}"), &[]);
                        store.register_project(spec.name, spec.source).unwrap().id
                    })
                    .collect::<Vec<_>>()
            })
        })
        .collect();
    let mut ids: Vec<_> = workers
        .into_iter()
        .flat_map(|worker| worker.join().unwrap())
        .collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 20, "every source got its own id");
}

#[test]
fn connections_opening_a_new_database_at_once_all_succeed() {
    let db = TempDb::new();
    let workers: Vec<_> = (0..6)
        .map(|_| {
            let path = db.0.clone();
            std::thread::spawn(move || ProjectDb::open(&path, keep(3)).map(drop))
        })
        .collect();
    for worker in workers {
        worker.join().unwrap().unwrap();
    }
}

/// Takes back the newest schema changes: the scope (version 24), the scan history (version 25), the
/// scan log (version 26), the times of the steps of a write (version 27) and the syntax error mark
/// of a file (version 29) with the places of the problems (version 31) and the settings of a
/// project (version 32) the roots of the packages (version 33) and the test mark of a symbol (version 34).
const NEWEST_CHANGES_DROPPED: &str =
    "DROP TABLE convention_places; DROP TABLE convention_checked; ALTER TABLE pending_references DROP COLUMN type_arguments; DROP VIEW symbols; CREATE VIEW symbols AS SELECT f.snapshot_id AS snapshot_id, s.id AS id FROM files f JOIN symbol_rows s ON s.file_id = f.id; ALTER TABLE symbol_rows DROP COLUMN type_parameters; ALTER TABLE projects DROP COLUMN source_generation; ALTER TABLE level2_consent DROP COLUMN source_generation; DROP VIEW symbols; CREATE VIEW symbols AS SELECT f.snapshot_id AS snapshot_id, s.id AS id, s.file_id AS file_id, s.kind AS kind, s.name AS name, s.qualified_name AS qualified_name, s.parent_id AS parent_id, s.visibility AS visibility, s.is_static AS is_static, s.start_line AS start_line, s.start_column AS start_column, s.end_line AS end_line, s.end_column AS end_column, s.signature AS signature, s.doc AS doc, s.origin AS origin FROM files f JOIN symbol_rows s ON s.file_id = f.id; ALTER TABLE symbol_rows DROP COLUMN return_type; ALTER TABLE symbol_rows DROP COLUMN is_extension; ALTER TABLE symbol_rows DROP COLUMN min_arguments; ALTER TABLE symbol_rows DROP COLUMN max_arguments; ALTER TABLE pending_references DROP COLUMN arguments; ALTER TABLE symbol_rows DROP COLUMN is_entry; ALTER TABLE symbol_rows DROP COLUMN is_test; DROP TABLE crate_roots; DROP TABLE project_settings; DROP TABLE file_syntax_problems; DROP TABLE scan_steps; DROP TABLE scan_log; DROP TABLE scope_folders; DROP TABLE scope_languages;
     ALTER TABLE snapshots DROP COLUMN duration_ms;
     ALTER TABLE snapshots DROP COLUMN files_changed;
     ALTER TABLE files DROP COLUMN syntax_errors;";

#[test]
fn a_version_eleven_database_keeps_its_layers_without_a_limit() {
    use codeskimr_application::ports::ProjectRepository;
    let db = TempDb::new();
    drop(ProjectDb::open(&db.0, keep(3)).unwrap());
    let conn = Connection::open(&db.0).unwrap();
    conn.execute_batch(NEWEST_CHANGES_DROPPED).unwrap();
    conn.execute_batch(
        "ALTER TABLE projects DROP COLUMN removing;
         DROP TABLE snapshot_skipped_files;
         DROP TABLE symbol_statistics;
         DROP TABLE snapshot_statistics;
         DROP TABLE statistics_facets;
         DROP TABLE statistics_complexity; DROP TABLE statistics_languages; DROP TABLE symbol_test_reach;
         DROP INDEX references_verified; DROP INDEX snapshots_release_name;
         ALTER TABLE snapshots DROP COLUMN release_name; ALTER TABLE snapshots DROP COLUMN release_note;
         ALTER TABLE snapshots DROP COLUMN expired; ALTER TABLE snapshots DROP COLUMN ambiguous_places;
                 DROP TABLE snapshot_left_out;
         DROP TABLE agent_explanations; DROP TABLE explain_answers_fts; DROP TABLE explain_answers; DROP TABLE level2_languages; DROP TABLE level2_container; DROP TABLE trend_points; DROP TABLE file_trend; DROP TABLE git_knowledge_persons; DROP TABLE git_knowledge_modules; DROP TABLE git_knowledge_state; DROP TABLE git_blame_hunks; DROP TABLE git_blame_files; DROP TABLE git_ticket_settings; DROP TABLE git_tickets; DROP TABLE git_file_changes; DROP TABLE git_commits; DROP TABLE git_authors; DROP TABLE git_salt;
         DROP TABLE level2_reports;
         DROP TABLE scan_reports;
         DROP TABLE review_objection; ALTER TABLE review_item DROP COLUMN env_hash; DROP INDEX review_follows_work; DROP INDEX review_by_work; ALTER TABLE agent_work DROP COLUMN fork_approx; ALTER TABLE review DROP COLUMN follows_work; ALTER TABLE review DROP COLUMN work_id; ALTER TABLE snapshots DROP COLUMN work_id; DROP TABLE agent_work; ALTER TABLE snapshots DROP COLUMN base_only; DROP TABLE file_check_data; DROP TABLE instruction_decision; DROP TABLE review_item; DROP TABLE review; DROP TABLE instruction_proposal; DROP TABLE instruction; DROP TABLE alert;
         DROP TABLE annotation_baseline; DROP TABLE annotation;
         DROP TABLE snapshot_warnings; DROP TABLE layer_uses;
         ALTER TABLE layers DROP COLUMN level; ALTER TABLE layers DROP COLUMN restricted;
         DROP VIEW symbols; DROP TABLE member_links;
         ALTER TABLE symbol_rows DROP COLUMN content_hash;
         ALTER TABLE symbol_rows DROP COLUMN origin;
         ALTER TABLE files DROP COLUMN legacy_text;
         PRAGMA user_version = 11;
         INSERT INTO projects (id, name, source_kind, location, branch)
           VALUES (1, 'old', 'folder', '/work/app', '');
         INSERT INTO layers (project_id, position, name) VALUES (1, 0, 'Core');
         INSERT INTO layer_namespaces (project_id, layer_position, position, namespace)
           VALUES (1, 0, 0, 'App.Core');",
    )
    .unwrap();
    drop(conn);

    let store = ProjectDb::open(&db.0, keep(3)).unwrap();
    let layers = store.project(PROJECT).unwrap().layers;
    assert_eq!(layers.len(), 1);
    assert_eq!(layers[0].may_use, None);
}

#[test]
fn a_write_blocked_by_another_connection_fails_with_a_lock_conflict() {
    let db = TempDb::new();
    let options = StoreOptions {
        busy_timeout: std::time::Duration::from_millis(50),
        growth_limit_pages: None,
        ..StoreOptions::default()
    };
    let store = ProjectDb::open_with(&db.0, keep(3), options).unwrap();
    let blocker = Connection::open(&db.0).unwrap();
    blocker.execute_batch("BEGIN IMMEDIATE").unwrap();
    let error = store
        .save_project(&project(1, "/work/app", &[]))
        .unwrap_err();
    assert_eq!(code_of(&error), "STO-302");
    blocker.execute_batch("ROLLBACK").unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
}

#[test]
fn a_database_that_cannot_grow_any_more_fails_like_a_full_disk() {
    let db = TempDb::new();
    let options = StoreOptions {
        busy_timeout: std::time::Duration::from_secs(1),
        growth_limit_pages: NonZeroU32::new(4),
        ..StoreOptions::default()
    };
    let store = ProjectDb::open_with(&db.0, keep(3), options).unwrap();
    let long_folder = "x".repeat(2000);
    let error = (1..1000)
        .find_map(|id| {
            store
                .save_project(&project(id, &format!("/work/{id}/{long_folder}"), &[]))
                .err()
        })
        .expect("the page limit is reached long before 1000 projects");
    assert_eq!(code_of(&error), "STO-501");
}

/// A full scan with `count` references from `A` to `B`; the ids of the file and the symbols start
/// at `base`, so that two scans do not clash.
#[cfg(test)]
fn scan_with_references(snapshot: u64, base: u64, count: u64) -> SnapshotData {
    let mut scan = data(header(snapshot, ScanMode::Full));
    scan.files = vec![file(snapshot, base, "a.cs", "ha")];
    scan.symbols = vec![
        symbol(base + 1, base, SymbolKind::Class, "App.A", None),
        symbol(base + 2, base, SymbolKind::Class, "App.B", None),
    ];
    scan.references = (0..count)
        .map(|offset| reference(base * 1_000_000 + offset, base, base + 1, base + 2))
        .collect();
    scan
}

#[cfg(test)]
fn reference_indexes(conn: &Connection) -> Vec<String> {
    let mut statement = conn
        .prepare(
            "SELECT name FROM sqlite_master WHERE type = 'index' \
             AND tbl_name = 'symbol_references' ORDER BY name",
        )
        .unwrap();
    statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

/// Persists a full scan of `count` references for each (snapshot, base) and checks its totals and
/// the usage count of the target.
#[cfg(test)]
fn persist_counted(store: &ProjectDb, scans: &[(u64, u64)], count: u64) {
    for &(snapshot, base) in scans {
        let stored = store
            .persist(scan_with_references(snapshot, base, count))
            .unwrap();
        assert_eq!(u64::from(stored.stats.references), count);
        let id = codeskimr_domain::SnapshotId::new(snapshot);
        assert_eq!(
            u64::from(store.usage_count(id, SymbolId::new(base + 2)).unwrap()),
            count
        );
    }
}

#[test]
fn a_bulk_load_of_references_keeps_the_indexes_totals_and_usage_counts() {
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(3)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    let count = 25_000;
    // The second scan finds the table filled and loads as many rows again.
    persist_counted(&store, &[(10, 100), (20, 200)], count);
    let conn = Connection::open(&db.0).unwrap();
    assert_eq!(
        reference_indexes(&conn),
        [
            "references_by_file",
            "references_by_source",
            "references_by_target",
            "references_verified"
        ]
    );
}

#[test]
fn the_first_small_load_of_references_keeps_the_indexes_totals_and_usage_counts() {
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(3)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    // Far below the size from which a load into a filled table builds the indexes afterwards:
    // the first rows of a project do, because nothing is stored that the indexes must follow.
    persist_counted(&store, &[(10, 100)], 2_000);
    let conn = Connection::open(&db.0).unwrap();
    assert_eq!(
        reference_indexes(&conn),
        [
            "references_by_file",
            "references_by_source",
            "references_by_target",
            "references_verified"
        ]
    );
}

#[test]
fn a_large_full_scan_removes_the_expired_snapshots_in_the_sweep() {
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(1)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    let count = 25_000;
    persist_counted(&store, &[(10, 100), (20, 200), (30, 300)], count);
    sweep(&store);
    let conn = Connection::open(&db.0).unwrap();
    assert_eq!(rows_of(&conn, "snapshots"), 1);
    assert_eq!(rows_of(&conn, "symbol_references"), 25_000);
    assert_eq!(reference_indexes(&conn).len(), 4);
}

#[test]
fn a_large_full_scan_builds_the_indexes_of_the_pending_names_again_after_the_delete() {
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(1)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    persist_counted(&store, &[(10, 100), (20, 200)], 25_000);
    let conn = Connection::open(&db.0).unwrap();
    let mut statement = conn
        .prepare(
            "SELECT name FROM sqlite_master WHERE type = 'index' \
             AND tbl_name = 'pending_references' ORDER BY name",
        )
        .unwrap();
    let names: Vec<String> = statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        names,
        ["pending_references_bases", "pending_references_by_file"]
    );
}

#[test]
fn a_large_full_scan_keeps_the_rows_a_retained_incremental_scan_shares() {
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(2)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    full_then_incremental(&store);
    persist_counted(&store, &[(30, 300)], 25_000);
    sweep(&store);
    let conn = Connection::open(&db.0).unwrap();
    assert_eq!(rows_of(&conn, "snapshots"), 2);
    // Snapshot 10 expired, but snapshot 20 still shares the file a.cs with it.
    assert_eq!(rows_of(&conn, "symbol_rows"), 2 + 1 + 2);
    assert_eq!(rows_of(&conn, "symbol_references"), 1 + 1 + 25_000);
}

#[test]
fn the_usage_counts_of_a_full_scan_leave_out_the_test_references() {
    let store = common::registered_store();
    let mut scan = scan_with_references(10, 100, 10);
    scan.references
        .extend((0..4).map(|offset| codeskimr_domain::Reference {
            kind: ReferenceKind::Test,
            ..reference(900_000 + offset, 100, 101, 102)
        }));
    let stored = store.persist(scan).unwrap();
    let id = codeskimr_domain::SnapshotId::new(10);
    assert_eq!(store.usage_count(id, SymbolId::new(102)).unwrap(), 10);
    assert_eq!(stored.stats.references, 14);
}

#[test]
fn symbols_that_level_two_created_are_pruned_with_their_file() {
    use codeskimr_application::ports::Level2Replacement;
    use codeskimr_domain::{FileId, SnapshotId, SymbolOrigin};
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(1)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    store.persist(scan_with_every_table(10, 100)).unwrap();
    let created = codeskimr_domain::Symbol {
        origin: SymbolOrigin::Index,
        ..symbol(150, 100, SymbolKind::Struct, "App.Gen", Some(101))
    };
    store
        .replace_level2(Level2Replacement {
            snapshot: SnapshotId::new(10),
            files: vec![FileId::new(100)],
            symbols: vec![created],
            references: vec![codeskimr_domain::Reference {
                verified: true,
                ..reference(151, 100, 102, 150)
            }],
            disowned: Vec::new(),
        })
        .unwrap();
    let conn = Connection::open(&db.0).unwrap();
    assert_eq!(rows_of(&conn, "symbol_rows"), 3);
    assert_eq!(rows_of(&conn, "symbol_references"), 1);
    store.persist(scan_with_every_table(20, 200)).unwrap();
    sweep(&store);
    // The first snapshot is pruned: its file, its symbols (also the created one) and the
    // references to them leave with it.
    assert_eq!(rows_of(&conn, "symbol_rows"), 2);
    let origins: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM symbol_rows WHERE origin = 'index'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(origins, 0);
    assert_eq!(rows_of(&conn, "symbol_references"), 1);
}

/// Every data table is empty: a removal left nothing behind.
#[cfg(test)]
/// The names of all tables the migrations created, without the bookkeeping of the migrations.
#[cfg(test)]
#[test]
fn the_reverse_index_of_a_file_database_is_loaded_on_its_own_connection() {
    use codeskimr_application::ports::UsageIndex;
    use codeskimr_domain::{Direction, ScanMode, UsageQuery};

    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(3)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    let mut scan = data(header(10, ScanMode::Full));
    scan.files = vec![file(10, 11, "src/order.cs", "h")];
    scan.symbols = vec![
        symbol(21, 11, SymbolKind::Method, "App.Main", None),
        symbol(22, 11, SymbolKind::Method, "App.Run", None),
    ];
    scan.references = vec![reference(31, 11, 21, 22)];
    store.persist(scan).unwrap();
    let query = UsageQuery {
        symbol: SymbolId::new(22),
        direction: Direction::Incoming,
        depth: 1,
        include_tests: true,
    };
    let page = store
        .usages(codeskimr_domain::SnapshotId::new(10), &query, 10)
        .unwrap();
    assert_eq!(page.total, 1);
}

#[test]
fn a_scan_is_stored_even_when_the_time_of_its_commit_cannot_be_stored() {
    use codeskimr_application::ports::SnapshotStore;
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(3)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    // The commit comes last and is stored in a write of its own: refuse exactly that row.
    Connection::open(&db.0)
        .unwrap()
        .execute_batch(
            "CREATE TRIGGER no_commit_time BEFORE INSERT ON scan_steps WHEN NEW.step = 'commit'
             BEGIN SELECT RAISE(ABORT, 'refused'); END;",
        )
        .unwrap();
    let stored = store.persist(data(header(10, codeskimr_domain::ScanMode::Full)));
    assert!(stored.is_ok(), "{stored:?}");
    let history = store.scan_history(PROJECT).unwrap();
    let steps: Vec<_> = history[0].steps.iter().map(|time| time.step).collect();
    assert!(!steps.contains(&codeskimr_application::stage::PersistStep::Commit));
    assert_ne!(steps.len(), 0);
}

#[test]
fn the_history_gives_the_facts_step_without_the_steps_inside_it() {
    use codeskimr_application::ports::SnapshotStore;
    use codeskimr_application::stage::PersistStep;
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(3)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    store
        .persist(data(header(10, codeskimr_domain::ScanMode::Full)))
        .unwrap();
    // The stored facts time holds the references, their indexes and the fingerprints.
    let conn = Connection::open(&db.0).unwrap();
    for (step, millis) in [
        (PersistStep::Facts, 600),
        (PersistStep::References, 40),
        (PersistStep::ReferenceIndexes, 430),
        (PersistStep::Fingerprints, 45),
    ] {
        conn.execute(
            "INSERT OR REPLACE INTO scan_steps (scan_id, step, duration_ms)
             SELECT MIN(id), ?2, ?1 FROM scan_log",
            rusqlite::params![millis, step.label()],
        )
        .unwrap();
    }
    let steps = store.scan_history(PROJECT).unwrap().remove(0).steps;
    let millis = |wanted: PersistStep| {
        steps
            .iter()
            .find(|time| time.step == wanted)
            .map(|time| time.duration_ms)
    };
    assert_eq!(millis(PersistStep::Facts), Some(85));
    assert_eq!(millis(PersistStep::ReferenceIndexes), Some(430));
}

#[test]
fn the_sizes_of_the_tables_and_indexes_are_listed_largest_first_with_the_free_room() {
    use codeskimr_application::ports::ProjectCatalog;
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(3)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    persist_two_scans(&store);
    let sizes = store.database_sizes(PROJECT).unwrap();
    assert!(sizes.page_bytes >= 512, "{sizes:?}");
    let files = sizes.entries.iter().find(|space| space.name == "files");
    assert_eq!(files.map(|space| space.kind.as_str()), Some("table"));
    assert!(sizes.entries.iter().any(|space| space.kind == "index"));
    let bytes: Vec<u64> = sizes.entries.iter().map(|space| space.bytes).collect();
    assert!(bytes.windows(2).all(|pair| pair[0] >= pair[1]), "{bytes:?}");
    assert!(
        sizes
            .entries
            .iter()
            .all(|space| space.unused_bytes <= space.bytes)
    );
    let unknown = store.database_sizes(codeskimr_domain::ProjectId::new(77));
    assert!(unknown.is_err());
}

/// Every table of the file has a text for the tooltip of the table of sizes (`db-sizes`, key
/// `projects-db-about-<table>` in both languages): a new table without its words fails here.
#[test]
fn every_table_of_the_file_has_a_text_in_both_languages() {
    let db = TempDb::new();
    drop(ProjectDb::open(&db.0, keep(3)).unwrap());
    let conn = Connection::open(&db.0).unwrap();
    let mut statement = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'")
        .unwrap();
    let tables: Vec<String> = statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert!(tables.len() > 1, "the file has tables");
    for language in ["en", "de"] {
        let path = format!(
            "{}/../../../locales/{language}/projects.ftl",
            env!("CARGO_MANIFEST_DIR")
        );
        let texts = std::fs::read_to_string(path).unwrap();
        for table in &tables {
            let key = format!("projects-db-about-{} = ", table.replace('_', "-"));
            assert!(
                texts.contains(&key),
                "{language}: no text for the table {table}"
            );
        }
    }
}

#[test]
fn the_approver_column_is_added_and_a_stored_instruction_has_none() {
    // Migration 0038 adds `approved_by` to the table of migration 0037. A document stored before
    // has no approver: NULL means "not known", never "a person approved it". There is no way back:
    // an older build stops with `SchemaTooNew` on a file of a newer schema.
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(include_str!("../migrations/0037_instructions.sql"))
        .unwrap();
    conn.execute(
        "INSERT INTO instruction (title, body, scope_kind, scope_name, visibility, status, origin, \
         author_name, created_at, updated_at, revision) \
         VALUES ('t', 'b', 'project', '', 'project', 'approved', 'agent', 'a', 1, 1, 1)",
        [],
    )
    .unwrap();
    conn.execute_batch(include_str!(
        "../migrations/0038_instruction_approved_by.sql"
    ))
    .unwrap();
    let (body, approver, recorded): (String, Option<String>, i64) = conn
        .query_row(
            "SELECT body, approved_by, approval_recorded FROM instruction",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!((body.as_str(), approver, recorded), ("b", None, 0));
}

/// The drift columns of a point: layers new and old, rings, digest.
#[cfg(test)]
type DriftColumns = (Option<i64>, Option<i64>, Option<i64>, Option<String>);

#[cfg(test)]
fn drift_row(conn: &Connection, snapshot: i64) -> Vec<DriftColumns> {
    conn.prepare(
        "SELECT layer_violations_new, layer_violations_old, module_cycles, rules_digest \
         FROM trend_points WHERE snapshot_id = ?1 ORDER BY id",
    )
    .unwrap()
    .query_map([snapshot], |row| {
        Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
    })
    .unwrap()
    .collect::<Result<_, _>>()
    .unwrap()
}

#[cfg(test)]
fn figures() -> codeskimr_application::drift::DriftFigures {
    codeskimr_application::drift::DriftFigures {
        layer_violations_new: Some(5),
        layer_violations_old: Some(7),
        module_cycles: None,
        rules_digest: Some("abc".to_owned()),
    }
}

#[test]
#[cfg(test)]
fn the_drift_figures_go_into_the_point_of_the_scan_and_a_gap_stays_a_gap() {
    use codeskimr_application::drift::DriftStore;
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(5)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    persist_two_scans(&store);
    let conn = Connection::open(&db.0).unwrap();
    assert_eq!(
        drift_row(&conn, 10),
        [(None, None, None, None)],
        "no figures before the step"
    );
    assert_eq!(store.stored_digest(SnapshotId::new(10)).unwrap(), None);
    store.record_drift(SnapshotId::new(10), &figures()).unwrap();
    assert_eq!(
        drift_row(&conn, 10),
        [(Some(5), Some(7), None, Some("abc".to_owned()))]
    );
    assert_eq!(
        drift_row(&conn, 20),
        [(None, None, None, None)],
        "the other scan is untouched"
    );
    assert_eq!(
        store.stored_digest(SnapshotId::new(10)).unwrap().as_deref(),
        Some("abc")
    );
}

#[test]
#[cfg(test)]
fn the_drift_figures_stay_after_the_sweep_deleted_the_snapshot() {
    use codeskimr_application::drift::DriftStore;
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(1)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    persist_two_scans(&store);
    store.record_drift(SnapshotId::new(10), &figures()).unwrap();
    sweep(&store);
    let conn = Connection::open(&db.0).unwrap();
    assert_eq!(rows_of(&conn, "snapshots"), 1);
    assert_eq!(
        drift_row(&conn, 10).len(),
        1,
        "the point of the deleted snapshot stays"
    );
    assert_eq!(drift_row(&conn, 10)[0].0, Some(5));
}

#[test]
#[cfg(test)]
fn a_scan_that_found_nothing_changed_copies_the_drift_figures() {
    use codeskimr_application::drift::DriftStore;
    use codeskimr_application::ports::Confirmation;
    use codeskimr_domain::Timestamp;
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(5)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    persist_two_scans(&store);
    store.record_drift(SnapshotId::new(20), &figures()).unwrap();
    store
        .confirm(&Confirmation {
            project: PROJECT,
            snapshot: SnapshotId::new(20),
            at: Timestamp(9_000),
            commit: None,
            began: None,
            mode: ScanMode::Incremental,
        })
        .unwrap();
    let conn = Connection::open(&db.0).unwrap();
    let rows = drift_row(&conn, 20);
    assert_eq!(rows.len(), 2, "one point per scan");
    assert_eq!(
        rows[0], rows[1],
        "the copy carries the figures and the digest"
    );
    // The newest point of the snapshot is the one that a later run of the step writes into.
    store
        .record_drift(
            SnapshotId::new(20),
            &codeskimr_application::drift::DriftFigures {
                module_cycles: Some(2),
                ..figures()
            },
        )
        .unwrap();
    let rows = drift_row(&conn, 20);
    assert_eq!((rows[0].2, rows[1].2), (None, Some(2)));
}

/// The convention columns of the points of a snapshot as `new/held/errors/warnings`, `-` for a gap.
#[cfg(test)]
fn convention_row(conn: &Connection, snapshot: i64) -> Vec<String> {
    conn.prepare(
        "SELECT COALESCE(convention_new, '-') || '/' || COALESCE(convention_held, '-') || '/' \
         || COALESCE(convention_errors, '-') || '/' || COALESCE(convention_warnings, '-') \
         FROM trend_points WHERE snapshot_id = ?1 ORDER BY id",
    )
    .unwrap()
    .query_map([snapshot], |row| row.get(0))
    .unwrap()
    .collect::<Result<_, _>>()
    .unwrap()
}

#[test]
#[cfg(test)]
fn the_convention_figures_go_into_the_newest_point_and_a_confirming_scan_copies_them() {
    use codeskimr_application::conventions::{ConventionFigures, ConventionStore};
    use codeskimr_application::ports::Confirmation;
    use codeskimr_domain::Timestamp;
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(5)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    persist_two_scans(&store);
    let found = ConventionFigures {
        new: 3,
        held: 4,
        errors: 2,
        warnings: 1,
        places: Vec::new(),
    };
    store
        .record_conventions(SnapshotId::new(20), &found)
        .unwrap();
    store
        .confirm(&Confirmation {
            project: PROJECT,
            snapshot: SnapshotId::new(20),
            at: Timestamp(9_000),
            commit: None,
            began: None,
            mode: ScanMode::Incremental,
        })
        .unwrap();
    let conn = Connection::open(&db.0).unwrap();
    assert_eq!(
        convention_row(&conn, 20),
        ["3/4/2/1", "3/4/2/1"],
        "the copy carries the counts"
    );
    assert_eq!(
        convention_row(&conn, 10),
        ["-/-/-/-"],
        "a scan without figures stays a gap"
    );
}

#[test]
#[cfg(test)]
fn the_drift_points_list_every_scan_oldest_first_with_their_gaps() {
    use codeskimr_application::drift::{DriftHistory, DriftStore};
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(5)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    persist_two_scans(&store);
    store.record_drift(SnapshotId::new(20), &figures()).unwrap();
    let points = store.drift_points(PROJECT).unwrap();
    assert_eq!(points.len(), 2, "one point per scan");
    assert!(points[0].created <= points[1].created);
    assert_eq!(
        points[0].layer_violations_new, None,
        "a scan before the step is a gap"
    );
    assert_eq!(points[1].layer_violations_new, Some(5));
    assert_eq!(points[1].layer_violations_old, Some(7));
    assert_eq!(points[1].module_cycles, None);
    assert_eq!(points[1].rules_digest.as_deref(), Some("abc"));
}

#[test]
#[cfg(test)]
fn the_drift_points_of_an_unknown_project_are_an_error() {
    use codeskimr_application::drift::DriftHistory;
    use codeskimr_domain::ProjectId;
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(5)).unwrap();
    assert!(store.drift_points(ProjectId::new(77)).is_err());
}

#[test]
#[cfg(test)]
fn the_places_of_the_findings_belong_to_their_snapshot_and_a_snapshot_without_them_was_not_checked()
{
    use codeskimr_application::conventions::{ConventionFigures, ConventionStore};
    use codeskimr_application::ports::{FindingPlace, NewFindings};
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, keep(5)).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    persist_two_scans(&store);
    let place = |path: &str, name: &str| FindingPlace {
        path: path.to_owned(),
        name: name.to_owned(),
    };
    let found = |places: Vec<FindingPlace>| ConventionFigures {
        new: 0,
        held: 0,
        errors: 0,
        warnings: 0,
        places,
    };
    let (older, newer) = (SnapshotId::new(10), SnapshotId::new(20));
    assert_eq!(store.places(newer).unwrap(), None, "not checked yet");
    assert!(!store.has_figures(newer).unwrap());
    store.record_conventions(newer, &found(Vec::new())).unwrap();
    assert!(store.has_figures(newer).unwrap());
    assert!(!store.has_figures(older).unwrap());
    assert_eq!(
        store.places(newer).unwrap(),
        Some(std::collections::HashSet::new()),
        "checked, nothing found, is not the same as not checked"
    );
    store
        .record_conventions(newer, &found(vec![place("src/a.cs", "Run")]))
        .unwrap();
    let held = store.places(newer).unwrap().unwrap();
    assert_eq!(held.len(), 1, "written again, not added");
    assert!(held.contains(&place("src/a.cs", "Run")));
    assert_eq!(
        store.places(older).unwrap(),
        None,
        "another snapshot stays unchecked"
    );
}
