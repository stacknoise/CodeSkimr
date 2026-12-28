//! The check data of the files, kept per path, content and analysis key (ADR 0303).
#![cfg(test)]

#[cfg(test)]
mod common;

use std::num::NonZeroU32;

use codeskimr_application::conventions::{CheckDataStore, CheckedCallable, FileCheckData, Marks};
use codeskimr_application::ports::SnapshotStore;
use codeskimr_domain::{ContentHash, Position, QualifiedName, RelativePath, ScanMode, Span};
use codeskimr_storage::ProjectDb;
use common::{PROJECT, TempDb, data, file, header, project, registered_store};
use rusqlite::{Connection, params};

const KEY: &str = "1.0.0:settings-a";
const OTHER_KEY: &str = "1.0.0:settings-b";

fn path(text: &str) -> RelativePath {
    RelativePath::new(text).unwrap()
}

fn hash(text: &str) -> ContentHash {
    ContentHash::new(text).unwrap()
}

fn block(name: &str, lines: u32) -> FileCheckData {
    let position = |line, column| Position { line, column };
    FileCheckData {
        callables: vec![CheckedCallable {
            symbol: QualifiedName::new(name).unwrap(),
            span: Span::new(position(1, 0), position(lines, 1)).unwrap(),
            lines,
            cognitive: Some(3),
            parameters: None,
            literals: Some(1),
            literal_lines: vec![2],
            plain_constructor: false,
            is_constructor: false,
            plain_mapping: false,
            excused: Marks::default(),
        }],
    }
}

fn count(store: &ProjectDb) -> usize {
    store
        .load_check_data(PROJECT, KEY, &all_files())
        .unwrap()
        .len()
}

fn all_files() -> Vec<(RelativePath, ContentHash)> {
    vec![
        (path("a.cs"), hash("h1")),
        (path("a.cs"), hash("h2")),
        (path("b.cs"), hash("hb")),
        (path("gone.cs"), hash("hg")),
    ]
}

fn stored(store: &ProjectDb, key: &str, files: &[(&str, &str)]) -> Vec<String> {
    let wanted: Vec<_> = files.iter().map(|(p, h)| (path(p), hash(h))).collect();
    let mut found: Vec<String> = store
        .load_check_data(PROJECT, key, &wanted)
        .unwrap()
        .into_keys()
        .map(|found| found.as_str().to_owned())
        .collect();
    found.sort();
    found
}

#[test]
fn data_comes_back_for_the_same_path_content_and_key_only() {
    let store = registered_store();
    let row = (path("a.cs"), hash("h1"), block("App.A.Run", 12));
    store
        .save_check_data(PROJECT, KEY, std::slice::from_ref(&row))
        .unwrap();
    let found = store
        .load_check_data(PROJECT, KEY, &[(path("a.cs"), hash("h1"))])
        .unwrap();
    assert_eq!(found.get(&path("a.cs")), Some(&row.2));
    assert_eq!(stored(&store, KEY, &[("a.cs", "h2")]), Vec::<String>::new());
    assert_eq!(
        stored(&store, OTHER_KEY, &[("a.cs", "h1")]),
        Vec::<String>::new()
    );
    assert_eq!(stored(&store, KEY, &[("b.cs", "h1")]), Vec::<String>::new());
}

#[test]
fn saving_a_file_again_replaces_its_row() {
    let store = registered_store();
    for lines in [12, 30] {
        let row = (path("a.cs"), hash("h1"), block("App.A.Run", lines));
        store.save_check_data(PROJECT, KEY, &[row]).unwrap();
    }
    let found = store
        .load_check_data(PROJECT, KEY, &[(path("a.cs"), hash("h1"))])
        .unwrap();
    assert_eq!(found.get(&path("a.cs")), Some(&block("App.A.Run", 30)));
}

#[test]
fn two_contents_of_one_path_and_two_keys_live_side_by_side() {
    let store = registered_store();
    let rows = [
        (path("a.cs"), hash("h1"), block("App.A.Run", 12)),
        (path("a.cs"), hash("h2"), block("App.A.Run", 20)),
    ];
    store.save_check_data(PROJECT, KEY, &rows).unwrap();
    store
        .save_check_data(PROJECT, OTHER_KEY, &rows[..1])
        .unwrap();
    assert_eq!(count(&store), 1);
    assert_eq!(stored(&store, OTHER_KEY, &[("a.cs", "h1")]), ["a.cs"]);
    let both = store
        .load_check_data(PROJECT, KEY, &[(path("a.cs"), hash("h2"))])
        .unwrap();
    assert_eq!(both.get(&path("a.cs")), Some(&block("App.A.Run", 20)));
}

#[test]
fn the_sweep_deletes_other_keys_and_content_that_no_snapshot_holds() {
    let store = registered_store();
    let mut scan = data(header(10, ScanMode::Full));
    scan.files = vec![file(10, 100, "a.cs", "h1"), file(10, 101, "b.cs", "hb")];
    store.persist(scan).unwrap();
    let rows = [
        (path("a.cs"), hash("h1"), block("App.A.Run", 12)),
        (path("a.cs"), hash("h2"), block("App.A.Run", 20)),
        (path("b.cs"), hash("hb"), block("App.B.Run", 5)),
        (path("gone.cs"), hash("hg"), block("App.G.Run", 7)),
    ];
    store.save_check_data(PROJECT, KEY, &rows).unwrap();
    store
        .save_check_data(PROJECT, OTHER_KEY, &rows[..1])
        .unwrap();
    assert_eq!(store.sweep_check_data(PROJECT, KEY).unwrap(), 3);
    assert_eq!(count(&store), 2);
    assert_eq!(
        stored(&store, OTHER_KEY, &[("a.cs", "h1")]),
        Vec::<String>::new()
    );
}

#[test]
fn a_damaged_block_is_no_data_and_the_other_files_are_still_read() {
    let db = TempDb::new();
    let store = ProjectDb::open(&db.0, NonZeroU32::new(3).unwrap()).unwrap();
    store.save_project(&project(1, "/work/app", &[])).unwrap();
    let rows = [
        (path("a.cs"), hash("h1"), block("App.A.Run", 12)),
        (path("b.cs"), hash("hb"), block("App.B.Run", 5)),
    ];
    store.save_check_data(PROJECT, KEY, &rows).unwrap();
    let conn = Connection::open(&db.0).unwrap();
    conn.execute(
        "UPDATE file_check_data SET data = x'0102' WHERE path = ?1",
        params!["a.cs"],
    )
    .unwrap();
    assert_eq!(
        stored(&store, KEY, &[("a.cs", "h1"), ("b.cs", "hb")]),
        ["b.cs"]
    );
}
