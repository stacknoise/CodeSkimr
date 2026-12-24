//! The commands of the releases through the path the server takes (ADR 0290).

use serde_json::{Value, json};

use super::scans_tests::rescan_with_new_file;
use super::stats_tests::project;
use super::tests::Fixture;
use crate::principal;

const NAME: &str = "v2.3.0";

/// The ids of the kept snapshots of project `id`, newest first.
fn snapshot_ids(fixture: &Fixture, id: u64) -> Vec<u64> {
    let list = fixture
        .call("snapshots.list", json!({ "project": id }))
        .unwrap();
    list["snapshots"]
        .as_array()
        .unwrap()
        .iter()
        .map(|snapshot| snapshot["snapshot"].as_u64().unwrap())
        .collect()
}

/// A project with two snapshots, the older one named `NAME`: its id and the two snapshot ids.
fn named_project(fixture: &Fixture) -> (u64, Vec<u64>) {
    let id = project(fixture);
    rescan_with_new_file(fixture, id);
    let snapshots = snapshot_ids(fixture, id);
    fixture
        .call(
            "releases.name",
            json!({ "project": id, "snapshot": snapshots[1], "name": NAME, "note": "Winter" }),
        )
        .unwrap();
    (id, snapshots)
}

fn releases(fixture: &Fixture, id: u64) -> Vec<Value> {
    fixture
        .call("releases.list", json!({ "project": id }))
        .unwrap()["releases"]
        .as_array()
        .unwrap()
        .clone()
}

#[test]
fn a_named_snapshot_is_a_release_that_the_list_shows_with_its_note() {
    let fixture = Fixture::installed(None);
    let (id, snapshots) = named_project(&fixture);
    let list = releases(&fixture, id);
    assert_eq!(list.len(), 1, "{list:?}");
    assert_eq!(list[0]["name"], json!(NAME));
    assert_eq!(list[0]["note"], json!("Winter"));
    assert_eq!(list[0]["snapshot"], json!(snapshots[1]));
}

#[test]
fn a_release_is_not_deleted_as_a_snapshot_and_only_with_its_typed_name() {
    let fixture = Fixture::installed(None);
    let (id, snapshots) = named_project(&fixture);
    let as_snapshot = fixture.call(
        "snapshots.delete",
        json!({ "project": id, "snapshots": [snapshots[1]] }),
    );
    assert_eq!(as_snapshot, Err("PRJ-132"));
    let wrong = fixture.call(
        "releases.delete",
        json!({ "project": id, "snapshot": snapshots[1], "typed": "v9" }),
    );
    assert_eq!(wrong, Err("PRJ-133"));
    assert_eq!(snapshot_ids(&fixture, id), snapshots);

    fixture
        .call(
            "releases.delete",
            json!({ "project": id, "snapshot": snapshots[1], "typed": NAME }),
        )
        .unwrap();
    assert_eq!(snapshot_ids(&fixture, id), vec![snapshots[0]]);
    assert!(releases(&fixture, id).is_empty());
}

#[test]
fn taking_the_name_off_makes_it_a_snapshot_that_deletes_like_one() {
    let fixture = Fixture::installed(None);
    let (id, snapshots) = named_project(&fixture);
    fixture
        .call(
            "releases.clear",
            json!({ "project": id, "snapshot": snapshots[1] }),
        )
        .unwrap();
    assert!(releases(&fixture, id).is_empty());
    let deleted = fixture
        .call(
            "snapshots.delete",
            json!({ "project": id, "snapshots": [snapshots[1]] }),
        )
        .unwrap();
    assert_eq!(deleted["deleted"], json!(1));
}

#[test]
fn a_bad_name_and_a_taken_name_are_refused_with_their_codes() {
    let fixture = Fixture::installed(None);
    let (id, snapshots) = named_project(&fixture);
    for (name, code) in [("", "PRJ-130"), (NAME, "PRJ-131")] {
        let refused = fixture.call(
            "releases.name",
            json!({ "project": id, "snapshot": snapshots[0], "name": name }),
        );
        assert_eq!(refused, Err(code));
    }
}

#[test]
fn only_a_caller_who_may_manage_names_and_deletes_releases() {
    let fixture = Fixture::installed(None);
    let (id, snapshots) = named_project(&fixture);
    for (command, extra) in [
        ("releases.name", json!({ "name": "v9" })),
        ("releases.clear", json!({})),
        ("releases.delete", json!({ "typed": NAME })),
    ] {
        let mut input = json!({ "project": id, "snapshot": snapshots[1] });
        input
            .as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        let refused = fixture.call_as(principal::reader(), command, input);
        assert_eq!(refused, Err("AUTH-401"), "{command}");
    }
    let list = fixture.call_as(
        principal::reader(),
        "releases.list",
        json!({ "project": id }),
    );
    assert!(list.is_ok(), "a reader lists the releases");
}
