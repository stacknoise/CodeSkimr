//! Stored fingerprints: written with the snapshot, carried over, found by similarity.

#[cfg(test)]
mod common;

use codeskimr_application::ports::{
    Level2Replacement, SimilarQuery, SimilarityIndex, SnapshotStore, SymbolFingerprints,
};
use codeskimr_domain::{
    FileId, Fingerprint, Fingerprints, RelativePath, ScanMode, SnapshotId, Symbol, SymbolId,
    SymbolKind, SymbolOrigin, similarity_percent,
};
use common::{PROJECT, data, file, header, project, store, symbol};

#[cfg(test)]
fn prints(hashes: &[u64]) -> Fingerprints {
    let mut entries = Vec::new();
    for (position, hash) in (0..).zip(hashes) {
        entries.push(Fingerprint {
            hash: *hash,
            position,
        });
    }
    Fingerprints::from_entries(entries)
}

#[cfg(test)]
fn of(symbol: u64, hashes: &[u64]) -> SymbolFingerprints {
    SymbolFingerprints {
        symbol: SymbolId::new(symbol),
        fingerprints: prints(hashes),
    }
}

/// Snapshot 10: `a.cs` with the functions 21 (hashes 1 to 4), 22 (hashes 1 to 3, 9) and 23 (all
/// above `i64::MAX`, to see that the bit pattern survives); `b.cs` with 24 (hashes 7 to 9).
#[cfg(test)]
fn first_scan() -> codeskimr_application::ports::SnapshotData {
    let mut scan = data(header(10, ScanMode::Full));
    scan.files = vec![file(10, 11, "a.cs", "ha"), file(10, 12, "b.cs", "hb")];
    scan.symbols = vec![
        symbol(21, 11, SymbolKind::Method, "App.A.One", None),
        symbol(22, 11, SymbolKind::Method, "App.A.Two", None),
        symbol(23, 11, SymbolKind::Method, "App.A.Big", None),
        symbol(24, 12, SymbolKind::Method, "App.B.Run", None),
    ];
    scan.fingerprints = vec![
        of(21, &[1, 2, 3, 4]),
        of(22, &[1, 2, 3, 9]),
        of(23, &[u64::MAX, u64::MAX - 1]),
        of(24, &[7, 8, 9]),
    ];
    scan
}

#[cfg(test)]
fn registered() -> codeskimr_storage::ProjectDb {
    let store = store(3);
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    store.persist(first_scan()).unwrap();
    store
}

#[cfg(test)]
fn ask(
    store: &codeskimr_storage::ProjectDb,
    snapshot: SnapshotId,
    hashes: &[u64],
    minimum_percent: u32,
) -> Vec<codeskimr_application::ports::SimilarHit> {
    ask_with(store, snapshot, hashes, (minimum_percent, None, 10))
}

/// The same with a symbol to leave out and a limit: `(minimum percent, excluded, limit)`.
#[cfg(test)]
fn ask_with(
    store: &codeskimr_storage::ProjectDb,
    snapshot: SnapshotId,
    hashes: &[u64],
    (minimum_percent, exclude, limit): (u32, Option<SymbolId>, u32),
) -> Vec<codeskimr_application::ports::SimilarHit> {
    let fingerprints = prints(hashes);
    let query = SimilarQuery {
        fingerprints: &fingerprints,
        minimum_percent,
        exclude,
        exclude_paths: &[],
        limit,
    };
    store.similar(snapshot, &query).unwrap()
}

#[cfg(test)]
const FIRST: SnapshotId = SnapshotId::new(10);

#[test]
fn the_stored_fingerprints_read_back_unchanged() {
    let store = registered();
    let back = store
        .fingerprints_of(FIRST, SymbolId::new(23))
        .unwrap()
        .unwrap();
    assert_eq!(back, prints(&[u64::MAX, u64::MAX - 1]));
    assert!(
        store
            .fingerprints_of(FIRST, SymbolId::new(99))
            .unwrap()
            .is_none()
    );
}

#[test]
fn similar_functions_come_most_similar_first_with_their_place() {
    let store = registered();
    let hits = ask(&store, FIRST, &[1, 2, 3, 4], 30);
    let found: Vec<(u64, u32)> = hits
        .iter()
        .map(|hit| (hit.symbol.get(), hit.percent))
        .collect();
    // 21 is identical, 22 shares 3 of 5 distinct hashes, 24 shares none.
    assert_eq!(found, [(21, 100), (22, 60)]);
    assert_eq!(hits[1].qualified_name.as_str(), "App.A.Two");
    assert_eq!(hits[1].path.as_str(), "a.cs");
}

#[test]
fn the_excluded_symbol_and_the_limit_are_honoured() {
    let store = registered();
    let without = ask_with(
        &store,
        FIRST,
        &[1, 2, 3, 4],
        (1, Some(SymbolId::new(21)), 10),
    );
    assert_eq!(without.len(), 1);
    assert_eq!(without[0].symbol.get(), 22);
    assert_eq!(
        ask_with(&store, FIRST, &[1, 2, 3, 4], (1, None, 1)).len(),
        1
    );
}

#[test]
fn the_files_of_excluded_paths_are_left_out_of_the_hits() {
    let store = registered();
    let fingerprints = prints(&[1, 2, 3, 4]);
    let excluded = [RelativePath::new("a.cs").unwrap()];
    let query = SimilarQuery {
        fingerprints: &fingerprints,
        minimum_percent: 1,
        exclude: None,
        exclude_paths: &excluded,
        limit: 10,
    };
    assert_eq!(store.similar(FIRST, &query).unwrap(), Vec::new());
    // A path with a quote and a backslash in it is excluded as it is written, and fails nothing.
    let odd = [RelativePath::new("we\\ird\"na\u{1}me.cs").unwrap()];
    let query = SimilarQuery {
        exclude_paths: &odd,
        ..query
    };
    assert_eq!(store.similar(FIRST, &query).unwrap().len(), 2);
}

#[test]
fn a_batch_answers_each_query_as_it_would_alone() {
    let store = registered();
    let first = prints(&[1, 2, 3, 4]);
    let second = prints(&[7, 8, 9]);
    let query = |fingerprints| SimilarQuery {
        fingerprints,
        minimum_percent: 1,
        exclude: None,
        exclude_paths: &[],
        limit: 10,
    };
    let queries = [query(&first), query(&second), query(&first)];
    let together = store.similar_each(FIRST, &queries).unwrap();
    let alone: Vec<_> = queries
        .iter()
        .map(|each| store.similar(FIRST, each).unwrap())
        .collect();
    assert_eq!(together, alone);
    assert_eq!(together[0], together[2]);
}

#[test]
fn the_files_with_fingerprints_are_listed_with_their_language() {
    let store = registered();
    let mut files: Vec<String> = store
        .fingerprinted_files(FIRST)
        .unwrap()
        .unwrap()
        .into_iter()
        .map(|(path, language)| format!("{path} {language}"))
        .collect();
    files.sort();
    assert_eq!(files.len(), 2);
    assert!(files[0].starts_with("a.cs "));
    assert!(files[1].starts_with("b.cs "));
}

#[test]
fn the_fingerprints_of_a_snapshot_come_back_with_their_places() {
    let store = registered();
    let placed = store.snapshot_fingerprints(FIRST).unwrap().unwrap();
    let mut found: Vec<(u64, String, Vec<u64>)> = placed
        .iter()
        .map(|item| {
            let hashes = item.fingerprints.entries().iter().map(|e| e.hash).collect();
            (item.symbol.get(), item.path.to_string(), hashes)
        })
        .collect();
    found.sort();
    assert_eq!(
        found,
        vec![
            (21, "a.cs".to_owned(), vec![1, 2, 3, 4]),
            (22, "a.cs".to_owned(), vec![1, 2, 3, 9]),
            (23, "a.cs".to_owned(), vec![u64::MAX, u64::MAX - 1]),
            (24, "b.cs".to_owned(), vec![7, 8, 9]),
        ]
    );
    let first = placed.iter().find(|item| item.symbol.get() == 21).unwrap();
    let declared = store.similar(
        FIRST,
        &SimilarQuery {
            fingerprints: &first.fingerprints,
            minimum_percent: 100,
            exclude: None,
            exclude_paths: &[],
            limit: 1,
        },
    );
    assert_eq!(declared.unwrap()[0].span, first.span);
}

#[test]
fn level_two_replacing_the_symbols_of_a_file_leaves_its_fingerprints_alone() {
    let store = registered();
    let places = |store: &codeskimr_storage::ProjectDb| {
        let mut found: Vec<(u64, usize)> = store
            .snapshot_fingerprints(FIRST)
            .unwrap()
            .unwrap()
            .iter()
            .map(|item| (item.symbol.get(), item.fingerprints.entries().len()))
            .collect();
        found.sort_unstable();
        found
    };
    let before = places(&store);
    let indexed = Symbol {
        origin: SymbolOrigin::Index,
        ..symbol(90, 11, SymbolKind::Method, "App.A.Indexed", None)
    };
    store
        .replace_level2(Level2Replacement {
            snapshot: FIRST,
            files: vec![FileId::new(11)],
            symbols: vec![indexed],
            references: Vec::new(),
            disowned: Vec::new(),
        })
        .unwrap();
    assert_eq!(
        places(&store),
        before,
        "the functions of level 1 keep their fingerprints"
    );
}

#[test]
fn the_percent_matches_the_domain_measure() {
    let store = registered();
    let query = prints(&[1, 2, 3, 4]);
    let hit = &ask(&store, FIRST, &[1, 2, 3, 4], 1)[1];
    let other = store.fingerprints_of(FIRST, hit.symbol).unwrap().unwrap();
    let expected = (query.similarity(&other) * 100.0).floor();
    assert!((f64::from(hit.percent) - expected).abs() < f64::EPSILON);
}

#[test]
fn an_incremental_scan_carries_the_fingerprints_of_unchanged_files() {
    let store = registered();
    let mut next = data(header(40, ScanMode::Incremental));
    next.files = vec![file(40, 41, "b.cs", "hb2")];
    next.symbols = vec![symbol(42, 41, SymbolKind::Method, "App.B.Run", None)];
    next.fingerprints = vec![of(42, &[7, 8, 9, 10])];
    store.persist(next).unwrap();
    let second = SnapshotId::new(40);
    assert!(
        store
            .fingerprints_of(second, SymbolId::new(21))
            .unwrap()
            .is_some()
    );
    assert!(
        store
            .fingerprints_of(second, SymbolId::new(24))
            .unwrap()
            .is_none()
    );
    let hits = ask(&store, second, &[7, 8, 9, 10], 90);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].symbol.get(), 42);
}

#[test]
fn removed_files_leave_no_fingerprints_behind() {
    let store = registered();
    let mut next = data(header(40, ScanMode::Incremental));
    next.removed = vec![codeskimr_domain::RelativePath::new("a.cs").unwrap()];
    store.persist(next).unwrap();
    let hits = ask(&store, SnapshotId::new(40), &[1, 2, 3, 4], 1);
    assert_eq!(hits, Vec::new());
    assert_eq!(PROJECT.get(), 1);
}

/// So many fingerprints that the index by hash is built after the load instead of kept while the
/// rows arrive; the answers must be the same.
#[test]
fn a_bulk_load_finds_the_same_similar_functions() {
    let store = store(3);
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    let mut scan = first_scan();
    for id in 1000..1000 + 50_000_u64 {
        let name = format!("App.Bulk.F{id}");
        scan.symbols
            .push(symbol(id, 11, SymbolKind::Method, &name, None));
        scan.fingerprints
            .push(of(id, &[id << 8, id << 9, id << 10, id << 11, id << 12]));
    }
    store.persist(scan).unwrap();
    assert_eq!(found_in_first_scan(&store), vec![21, 22]);
}

/// The functions of the first scan that share at least half of the hashes 1 to 4.
#[cfg(test)]
fn found_in_first_scan(store: &codeskimr_storage::ProjectDb) -> Vec<u64> {
    let hits = ask(store, FIRST, &[1, 2, 3, 4], 50);
    hits.iter().map(|hit| hit.symbol.get()).collect()
}

/// The first fingerprints of a project are loaded before the index by hash is built, however few
/// they are; the index must exist afterwards and the answers must be the same.
#[test]
fn the_first_small_load_keeps_the_index_by_hash() {
    let db = common::TempDb::new();
    let keep = std::num::NonZeroU32::new(3).unwrap();
    let store = codeskimr_storage::ProjectDb::open(&db.0, keep).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    store.persist(first_scan()).unwrap();
    let conn = rusqlite::Connection::open(&db.0).unwrap();
    let indexes: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'index' AND name = 'fingerprints_by_hash'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(indexes, 1);
    assert_eq!(found_in_first_scan(&store), vec![21, 22]);
}

#[test]
fn a_function_is_found_by_its_rare_hashes_however_common_the_others_are() {
    // Query 1..=10; 21 and 22 share four hashes each (40 percent), 24 shares 7, 8 and 9. With a
    // minimum of 90 percent only a function that shares nine of ten could count: none does.
    let store = registered();
    let query: Vec<u64> = (1..=10).collect();
    assert_eq!(ask(&store, FIRST, &query, 90), Vec::new());
    let found: Vec<u64> = ask(&store, FIRST, &query, 40)
        .iter()
        .map(|hit| hit.symbol.get())
        .collect();
    assert_eq!(found, [21, 22]);
}

/// The Jaccard percent of two hash lists, rounded down, counted the plain way.
#[cfg(test)]
fn plain_percent(query: &[u64], stored: &[u64]) -> u32 {
    let (a, b): (
        std::collections::BTreeSet<u64>,
        std::collections::BTreeSet<u64>,
    ) = (
        query.iter().copied().collect(),
        stored.iter().copied().collect(),
    );
    let common = a.intersection(&b).count();
    let union = a.union(&b).count();
    u32::try_from(common * 100 / union).unwrap()
}

#[test]
fn the_rare_hash_shortcut_finds_what_counting_everything_finds_for_every_minimum() {
    let store = registered();
    let stored: [(u64, &[u64]); 4] = [
        (21, &[1, 2, 3, 4]),
        (22, &[1, 2, 3, 9]),
        (23, &[u64::MAX, u64::MAX - 1]),
        (24, &[7, 8, 9]),
    ];
    let queries: [&[u64]; 5] = [
        &[1, 2, 3, 4],
        &[1, 2, 3, 4, 5, 6, 7, 8, 9],
        &[9, 8, 7],
        &[3, 4, 100, 101, 102],
        &[u64::MAX, 1],
    ];
    for query in queries {
        for minimum in [1, 10, 25, 34, 40, 50, 60, 75, 85, 99, 100] {
            assert_same_as_measure(&store, query, minimum, &stored, plain_percent);
        }
    }
}

/// What the store finds for `query` among the `stored` functions equals the percent that
/// `measure` gives for each of them, most similar first.
#[cfg(test)]
fn assert_same_as_measure(
    store: &codeskimr_storage::ProjectDb,
    query: &[u64],
    minimum: u32,
    stored: &[(u64, &[u64])],
    measure: fn(&[u64], &[u64]) -> u32,
) {
    let mut expected: Vec<(u64, u32)> = stored
        .iter()
        .map(|(id, hashes)| (*id, measure(query, hashes)))
        .filter(|(_, percent)| *percent >= minimum)
        .collect();
    expected.sort_by_key(|(id, percent)| (std::cmp::Reverse(*percent), *id));
    let found: Vec<(u64, u32)> = ask(store, FIRST, query, minimum)
        .iter()
        .filter(|hit| stored.iter().any(|(id, _)| *id == hit.symbol.get()))
        .map(|hit| (hit.symbol.get(), hit.percent))
        .collect();
    assert_eq!(found, expected, "query {query:?}, minimum {minimum}");
}

/// The functions that repeat a pattern, next to those of `first_scan`.
#[cfg(test)]
const REPEATING: [(u64, &[u64]); 3] = [
    (31, &[5, 6, 5, 6, 5, 6, 5, 6, 5, 6, 5, 6]),
    (32, &[5, 6, 5, 6]),
    (33, &[5, 6, 5, 6, 5, 6, 7]),
];

#[cfg(test)]
fn registered_repeating() -> codeskimr_storage::ProjectDb {
    let store = store(3);
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    let mut scan = first_scan();
    for (id, hashes) in REPEATING {
        let name = format!("App.Rep.F{id}");
        scan.symbols
            .push(symbol(id, 11, SymbolKind::Method, &name, None));
        scan.fingerprints.push(of(id, hashes));
    }
    store.persist(scan).unwrap();
    store
}

/// The percent of the domain measure, repeats counted (ADR 0168).
#[cfg(test)]
fn domain_percent(query: &[u64], stored: &[u64]) -> u32 {
    similarity_percent(&prints(query), &prints(stored))
}

/// Functions that repeat a pattern: the percent counts the repeats (ADR 0168) and equals what the
/// domain measure gives, for every minimum, so the shortcut by rare hashes loses nothing.
#[test]
fn repeated_hashes_count_as_often_as_they_repeat() {
    let store = registered_repeating();
    let queries: [&[u64]; 3] = [
        &[5, 6, 5, 6],
        &[5, 6, 5, 6, 5, 6, 5, 6, 5, 6, 5, 6],
        &[6, 7, 5],
    ];
    for query in queries {
        for minimum in [1, 20, 33, 34, 50, 60, 67, 85, 99, 100] {
            assert_same_as_measure(&store, query, minimum, &REPEATING, domain_percent);
        }
    }
    let short = ask(&store, FIRST, &[5, 6, 5, 6], 1);
    let twelve = short.iter().find(|hit| hit.symbol.get() == 31).unwrap();
    assert_eq!(twelve.percent, 33);
}
