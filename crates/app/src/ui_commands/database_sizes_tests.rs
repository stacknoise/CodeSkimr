//! `projects.database_sizes` through the path the server takes: the room of the tables and
//! indexes of the file of a scanned project.

use serde_json::json;

use super::stats_tests::project;
use super::tests::Fixture;

#[test]
fn the_tables_and_indexes_of_a_scanned_project_are_listed_largest_first() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    let answer = fixture
        .call("projects.database_sizes", json!({ "project": id }))
        .unwrap();
    let entries = answer["entries"].as_array().unwrap();
    assert!(
        entries
            .iter()
            .any(|entry| entry["name"] == "files" && entry["kind"] == "table"),
        "{answer}"
    );
    let bytes: Vec<u64> = entries
        .iter()
        .map(|entry| entry["bytes"].as_u64().unwrap())
        .collect();
    assert!(bytes.windows(2).all(|pair| pair[0] >= pair[1]), "{bytes:?}");
    assert_eq!(answer["used_bytes"], json!(bytes.iter().sum::<u64>()));
    assert!(answer["page_bytes"].as_u64().unwrap() > 0, "{answer}");
}

#[test]
fn an_unknown_project_is_refused_with_its_code() {
    let fixture = Fixture::installed(None);
    let unknown = fixture.call("projects.database_sizes", json!({ "project": 9999 }));
    assert_eq!(unknown, Err("PRJ-201"));
}

#[test]
fn shrinking_the_file_of_a_scanned_project_reports_both_sizes() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    let answer = fixture
        .call("projects.compact", json!({ "project": id }))
        .unwrap();
    assert_eq!(answer["project"], json!(id), "{answer}");
    assert!(answer["before_bytes"].as_u64().unwrap() > 0, "{answer}");
    // A tiny file may come out a page larger (the pages of the new copy), so only that it is there.
    assert!(answer["after_bytes"].as_u64().unwrap() > 0, "{answer}");
    let unknown = fixture.call("projects.compact", json!({ "project": 9999 }));
    assert_eq!(unknown, Err("PRJ-201"));
}

#[test]
fn a_project_with_a_running_scan_is_not_shrunk() {
    use std::num::NonZeroU32;

    use codeskimr_codes::{Coded, ErrorCode};
    use codeskimr_domain::{FolderPath, ProjectName, ProjectSource};
    use codeskimr_storage::SqliteStore;

    use super::projects_compact::compact_answer;
    use crate::running::RunningScans;

    let store = SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap();
    let running = RunningScans::default();
    running.read_register_on_start(std::sync::Arc::new(
        SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap(),
    ));
    let project = store
        .register_project(
            ProjectName::new("demo").unwrap(),
            ProjectSource::Folder(FolderPath::new("/work/demo").unwrap()),
        )
        .unwrap();
    let scanning = running.start(project.id).unwrap();
    let refused = compact_answer(&store, &running, project.id).unwrap_err();
    assert_eq!(refused.code(), ErrorCode::SnapshotInProgress);
    drop(scanning);
    compact_answer(&store, &running, project.id).unwrap();
    assert!(!running.is_running(project.id));
}
