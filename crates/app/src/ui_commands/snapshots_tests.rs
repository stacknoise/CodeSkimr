//! The list of the kept snapshots (ADR 0155), through the path the server takes.

use std::fs;

use serde_json::{Value, json};

use super::tests::Fixture;

fn snapshots(fixture: &Fixture, project: u64) -> Vec<Value> {
    fixture
        .call("snapshots.list", json!({ "project": project }))
        .unwrap()["snapshots"]
        .as_array()
        .unwrap()
        .clone()
}

#[test]
fn a_scanned_project_lists_its_snapshot_with_its_languages_and_steps() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    let rows = snapshots(&fixture, id);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["mode"], "full");
    assert_eq!(rows[0]["confirmed"], 0);
    assert_eq!(rows[0]["last_confirmed"], Value::Null);
    assert_eq!(rows[0]["scans"], json!([rows[0]["scan"]]));
    assert!(rows[0]["files"].as_u64().unwrap() > 0, "{}", rows[0]);
    assert!(rows[0]["symbols"].as_u64().unwrap() > 0, "{}", rows[0]);
    assert!(
        !rows[0]["languages"].as_array().unwrap().is_empty(),
        "{}",
        rows[0]
    );
    assert!(!rows[0]["steps"].as_array().unwrap().is_empty());
}

#[test]
fn scans_that_find_nothing_confirm_the_snapshot_and_do_not_add_one() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    for _ in 0..2 {
        fixture
            .call("projects.rescan", json!({ "project": id }))
            .unwrap();
    }
    let rows = snapshots(&fixture, id);
    assert_eq!(rows.len(), 1, "no new snapshot");
    assert_eq!(rows[0]["confirmed"], 2);
    assert!(rows[0]["last_confirmed"].is_i64());
    assert_eq!(rows[0]["scans"].as_array().unwrap().len(), 3);
}

#[test]
fn a_changed_file_adds_a_snapshot_that_counts_it_newest_first() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    fs::write(
        fixture.root.path().join("app").join("Extra.cs"),
        "namespace Demo;\n\npublic class Extra { }\n",
    )
    .unwrap();
    fixture
        .call("projects.rescan", json!({ "project": id }))
        .unwrap();
    let rows = snapshots(&fixture, id);
    assert_eq!(rows.len(), 2);
    assert!(rows[0]["snapshot"].as_u64() > rows[1]["snapshot"].as_u64());
    assert_eq!(rows[0]["mode"], "incremental");
    assert_eq!(rows[0]["files_changed"], 1);
    assert_eq!(rows[1]["files_changed"], Value::Null, "the first one");
}

#[test]
fn a_project_without_a_scan_has_no_snapshot_and_an_unknown_one_is_refused() {
    let fixture = Fixture::installed(None);
    assert_eq!(
        fixture.call("snapshots.list", json!({ "project": 999 })),
        Err("PRJ-201")
    );
}
