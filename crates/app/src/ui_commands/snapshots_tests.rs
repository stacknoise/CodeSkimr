//! The list of the kept snapshots (ADR 0155), through the path the server takes.

use serde_json::{Value, json};

use super::scans_tests::{rescan_twice, rescan_with_new_file};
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
    assert_ne!(rows[0]["languages"].as_array().unwrap().len(), 0);
    assert_ne!(rows[0]["steps"].as_array().unwrap().len(), 0);
}

#[test]
fn scans_that_find_nothing_confirm_the_snapshot_and_do_not_add_one() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    rescan_twice(&fixture, id);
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
    rescan_with_new_file(&fixture, id);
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

#[test]
fn a_base_no_scan_read_is_not_found_and_an_unknown_project_is_refused() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    for (kind, name) in [("tag", "v9.9"), ("branch", "gone"), ("commit", "0123456")] {
        assert_eq!(
            fixture.call(
                "snapshots.resolve_base",
                json!({ "project": id, "kind": kind, "name": name })
            ),
            Err("CMP-403"),
            "{kind}"
        );
    }
    assert_eq!(
        fixture.call(
            "snapshots.resolve_base",
            json!({ "project": 999, "kind": "tag", "name": "v1" })
        ),
        Err("PRJ-201")
    );
}

fn git_settings(fixture: &Fixture, project: u64, changes: &Value) -> Result<Value, &'static str> {
    let mut input = json!({
        "project": project, "enabled": true, "depth_months": 12,
        "display": "name", "names_in_exports": false,
    });
    input
        .as_object_mut()
        .unwrap()
        .extend(changes.as_object().unwrap().clone());
    fixture.call("git_history.set", input)
}

#[test]
fn the_git_history_is_off_until_the_owner_switches_it_on_and_nothing_stored_shows_names() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    let shown = fixture
        .call("git_history.get", json!({ "project": id }))
        .unwrap();
    assert_eq!(shown["enabled"], false);
    assert_eq!(shown["depth_months"], 12);
    assert_eq!(shown["display"], "name");
    assert_eq!(shown["names_in_exports"], false);
    assert_eq!(
        (shown["commits"].as_u64(), shown["authors"].as_u64()),
        (Some(0), Some(0))
    );
    let changed = git_settings(
        &fixture,
        id,
        &json!({ "display": "pseudonym", "depth_months": null }),
    );
    let changed = changed.unwrap();
    assert_eq!(
        (changed["enabled"].as_bool(), changed["display"].as_str()),
        (Some(true), Some("pseudonym"))
    );
    assert_eq!(changed["depth_months"], Value::Null, "all of the history");
}

#[test]
fn settings_that_are_not_valid_change_nothing() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    for changes in [
        json!({ "depth_months": 0 }),
        json!({ "depth_months": 100_000 }),
        json!({ "display": "everything" }),
        json!({ "names_in_exports": true }),
    ] {
        assert_eq!(
            git_settings(&fixture, id, &changes),
            Err("PRJ-114"),
            "{changes}"
        );
    }
    let shown = fixture
        .call("git_history.get", json!({ "project": id }))
        .unwrap();
    assert_eq!(
        shown["enabled"], false,
        "the refused settings were not stored"
    );
}

#[test]
fn names_in_exports_need_the_confirmation_once_and_not_again() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    let confirmed = json!({ "names_in_exports": true, "confirm_names": true });
    assert_eq!(
        git_settings(&fixture, id, &confirmed).unwrap()["names_in_exports"],
        true
    );
    let again = json!({ "names_in_exports": true, "display": "initials" });
    assert!(
        git_settings(&fixture, id, &again).is_ok(),
        "already allowed"
    );
}

#[test]
fn deleting_the_git_history_reports_what_was_there_and_unknown_projects_are_refused() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    let removed = fixture
        .call("git_history.clear", json!({ "project": id }))
        .unwrap();
    assert_eq!(
        (removed["commits"].as_u64(), removed["authors"].as_u64()),
        (Some(0), Some(0))
    );
    assert_eq!(
        fixture.call("git_history.clear", json!({ "project": 999 })),
        Err("PRJ-201")
    );
    assert_eq!(
        fixture.call("git_history.get", json!({ "project": 999 })),
        Err("PRJ-201")
    );
}
