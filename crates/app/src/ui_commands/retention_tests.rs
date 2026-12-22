//! `retention.get`, `retention.set` and `retention.set_recent` through the path the server takes
//! (ADR 0133, ADR 0155).

use serde_json::json;

use super::scans_tests::rescan_with_new_file;
use super::stats_tests::project;
use super::tests::Fixture;
use crate::principal;

/// The answer of `retention.get` for project `id`.
fn got(fixture: &Fixture, id: u64) -> serde_json::Value {
    fixture
        .call("retention.get", json!({ "project": id }))
        .unwrap()
}

#[test]
fn a_project_keeps_the_default_until_it_chooses_a_number_and_goes_back_to_it() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    let first = got(&fixture, id);
    assert_eq!(first["own"], json!(false), "{first}");
    assert_eq!(first["count"], first["default"], "{first}");
    assert_eq!(
        first["warn_size_mb"],
        json!(2048),
        "the warning limit of the file: {first}"
    );
    assert!(first["kept"].as_u64().unwrap() >= 1, "{first}");
    let chosen = fixture
        .call("retention.set", json!({ "project": id, "count": 2 }))
        .unwrap();
    assert_eq!(
        (chosen["count"].clone(), chosen["own"].clone()),
        (json!(2), json!(true))
    );
    let scans = fixture
        .call("scans.list", json!({ "project": id }))
        .unwrap();
    assert_eq!(scans["keep"], json!(2), "{scans}");
    let back = fixture
        .call("retention.set", json!({ "project": id, "count": null }))
        .unwrap();
    assert_eq!(back["own"], json!(false), "{back}");
}

#[test]
fn zero_and_a_number_above_the_limit_are_refused_and_nothing_is_stored() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    for count in [0, 1000] {
        let refused = fixture.call("retention.set", json!({ "project": id, "count": count }));
        assert_eq!(refused, Err("PRJ-104"), "{count}");
    }
    let unknown = fixture.call("retention.set", json!({ "project": 9999, "count": 2 }));
    assert_eq!(unknown, Err("PRJ-201"));
    let stored = fixture
        .call("retention.get", json!({ "project": id }))
        .unwrap();
    assert_eq!(stored["own"], json!(false), "{stored}");
}

#[test]
fn only_a_caller_who_may_manage_sets_the_number() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    let refused = fixture.call_as(
        principal::reader(),
        "retention.set",
        json!({ "project": id, "count": 2 }),
    );
    assert_eq!(refused, Err("AUTH-401"));
}

#[test]
fn a_project_lists_the_default_of_last_scans_until_it_chooses_a_number() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    let first = got(&fixture, id);
    assert_eq!(first["recent_own"], json!(false), "{first}");
    assert_eq!(first["recent"], first["recent_default"], "{first}");
    let chosen = fixture
        .call("retention.set_recent", json!({ "project": id, "count": 3 }))
        .unwrap();
    assert_eq!(
        (chosen["recent"].clone(), chosen["recent_own"].clone()),
        (json!(3), json!(true))
    );
    assert_eq!(
        chosen["count"], first["count"],
        "the snapshots are not touched"
    );
    let scans = fixture
        .call("scans.list", json!({ "project": id }))
        .unwrap();
    assert_eq!(scans["recent"], json!(3), "{scans}");
    let back = fixture
        .call(
            "retention.set_recent",
            json!({ "project": id, "count": null }),
        )
        .unwrap();
    assert_eq!(back["recent_own"], json!(false), "{back}");
}

#[test]
fn zero_and_a_number_above_the_limit_of_last_scans_are_refused() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    for count in [0, 1000] {
        let refused = fixture.call(
            "retention.set_recent",
            json!({ "project": id, "count": count }),
        );
        assert_eq!(refused, Err("PRJ-105"), "{count}");
    }
    let unknown = fixture.call(
        "retention.set_recent",
        json!({ "project": 9999, "count": 2 }),
    );
    assert_eq!(unknown, Err("PRJ-201"));
    let stored = fixture
        .call("retention.get", json!({ "project": id }))
        .unwrap();
    assert_eq!(stored["recent_own"], json!(false), "{stored}");
}

#[test]
fn only_a_caller_who_may_manage_sets_the_number_of_last_scans() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    let refused = fixture.call_as(
        principal::reader(),
        "retention.set_recent",
        json!({ "project": id, "count": 2 }),
    );
    assert_eq!(refused, Err("AUTH-401"));
}

/// The ids of the snapshots `snapshots.list` shows, newest first.
fn snapshot_ids(fixture: &Fixture, id: u64) -> Vec<u64> {
    fixture
        .call("snapshots.list", json!({ "project": id }))
        .unwrap()["snapshots"]
        .as_array()
        .unwrap()
        .iter()
        .map(|snapshot| snapshot["snapshot"].as_u64().unwrap())
        .collect()
}

#[test]
fn a_project_keeps_every_snapshot_by_default_and_the_oldest_can_be_deleted() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    rescan_with_new_file(&fixture, id);
    let before = snapshot_ids(&fixture, id);
    assert_eq!(before.len(), 2, "nothing is deleted by a scan: {before:?}");
    let deleted = fixture
        .call(
            "snapshots.delete",
            json!({ "project": id, "snapshots": [before[1]] }),
        )
        .unwrap();
    assert_eq!(deleted["deleted"], json!(1), "{deleted}");
    assert_eq!(snapshot_ids(&fixture, id), vec![before[0]]);
}

#[test]
fn the_newest_snapshot_and_a_snapshot_that_is_not_kept_are_refused_and_nothing_is_deleted() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    rescan_with_new_file(&fixture, id);
    let before = snapshot_ids(&fixture, id);
    for (chosen, code) in [
        (vec![before[1], before[0]], "PRJ-120"),
        (vec![before[1], 987_654], "CMP-201"),
    ] {
        let refused = fixture.call(
            "snapshots.delete",
            json!({ "project": id, "snapshots": chosen }),
        );
        assert_eq!(refused, Err(code));
    }
    assert_eq!(snapshot_ids(&fixture, id), before);
}

#[test]
fn only_a_caller_who_may_manage_deletes_snapshots() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    let refused = fixture.call_as(
        principal::reader(),
        "snapshots.delete",
        json!({ "project": id, "snapshots": [] }),
    );
    assert_eq!(refused, Err("AUTH-401"));
}
