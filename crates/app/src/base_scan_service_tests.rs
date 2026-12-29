//! The base scans of the browser, through the path the server takes (ADR 0305, package 4).

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use super::*;
use crate::git_canary_tests::git;
use crate::ui_commands::tests::Fixture;

/// A project whose folder is a repository with the tag `v1` on its first commit and one more
/// commit; the project is added and scanned at the newest state.
fn project_with_tag(fixture: &Fixture) -> u64 {
    let dir = Path::new(&fixture.folder()).to_path_buf();
    git(&dir, &["init", "-q", "-b", "main"]);
    git(&dir, &["add", "."]);
    git(&dir, &["commit", "-q", "-m", "one"]);
    git(&dir, &["tag", "v1"]);
    fs::write(dir.join("Extra.cs"), "class Extra { void Run() { } }\n").unwrap();
    git(&dir, &["add", "."]);
    git(&dir, &["commit", "-q", "-m", "two"]);
    fixture.scanned()
}

fn scan_base(
    fixture: &Fixture,
    project: u64,
    kind: &str,
    name: &str,
) -> Result<Value, &'static str> {
    fixture.call(
        "snapshots.scan_base",
        json!({ "project": project, "kind": kind, "name": name }),
    )
}

/// The rows of `snapshots.list` that are no base scans, and the number of those that are.
fn snapshot_count(fixture: &Fixture, project: u64) -> (usize, usize) {
    let listed = fixture
        .call("snapshots.list", json!({ "project": project }))
        .unwrap();
    let rows = listed["snapshots"].as_array().unwrap();
    let bases = rows.iter().filter(|row| row["base"] == json!(true)).count();
    (rows.len() - bases, bases)
}

#[test]
fn a_base_scan_from_the_browser_leaves_the_history_alone_and_can_be_deleted() {
    let fixture = Fixture::installed(None);
    let project = project_with_tag(&fixture);
    assert_eq!(snapshot_count(&fixture, project), (1, 0));

    let scanned = scan_base(&fixture, project, "tag", "v1").unwrap();
    assert_eq!(scanned["project"], json!(project));
    assert!(scanned["symbols"].as_u64().unwrap() > 0, "{scanned}");
    assert_eq!(
        snapshot_count(&fixture, project),
        (1, 1),
        "the history stays"
    );

    let deleted = fixture
        .call("snapshots.delete_base", json!({ "project": project }))
        .unwrap();
    assert_eq!(deleted["deleted"], json!(1));
    assert_eq!(snapshot_count(&fixture, project), (1, 0));
    let again = fixture
        .call("snapshots.delete_base", json!({ "project": project }))
        .unwrap();
    assert_eq!(again["deleted"], json!(0));
}

#[test]
fn a_name_that_fits_no_commit_and_a_hostile_name_are_refused_with_their_codes() {
    let fixture = Fixture::installed(None);
    let project = project_with_tag(&fixture);
    assert_eq!(scan_base(&fixture, project, "tag", "v9"), Err("CMP-403"));
    assert_eq!(scan_base(&fixture, project, "tag", "a:b"), Err("API-101"));
    assert_eq!(
        scan_base(&fixture, project, "release", "v1"),
        Err("API-101")
    );
}

#[test]
fn a_request_for_a_base_that_runs_joins_it_and_gets_its_result() {
    let flights = Flights::default();
    let key = (1, "tag".to_owned(), "v1".to_owned());
    let leader = flights.join(key.clone()).ok().unwrap();
    let joined = flights.join(key.clone()).err().unwrap();
    let waiter = std::thread::spawn(move || joined.wait());
    let result = BaseScanned {
        project: 1,
        snapshot: 7,
        files: 2,
        symbols: 3,
        seconds: 0.5,
    };
    leader.flight.finish(Ok(result.clone()));
    assert_eq!(waiter.join().unwrap().unwrap(), result);
    drop(leader);
    assert!(
        flights.join(key).is_ok(),
        "the base is free again after the scan"
    );
}

#[test]
fn a_scan_that_ends_without_a_result_fails_those_who_wait() {
    let flights = Flights::default();
    let key = (1, "tag".to_owned(), "v1".to_owned());
    let leader = flights.join(key.clone()).ok().unwrap();
    let joined = flights.join(key).err().unwrap();
    drop(leader);
    let error = joined.wait().unwrap_err();
    assert_eq!(error.code(), ErrorCode::BaseWorkFailed);
}

#[test]
fn other_bases_do_not_join_each_other() {
    let flights = Flights::default();
    let first = flights.join((1, "tag".to_owned(), "v1".to_owned()));
    let other_name = flights.join((1, "tag".to_owned(), "v2".to_owned()));
    let other_project = flights.join((2, "tag".to_owned(), "v1".to_owned()));
    assert!(first.is_ok() && other_name.is_ok() && other_project.is_ok());
}

#[test]
fn a_reader_may_neither_scan_a_base_nor_delete_the_base_scans() {
    let fixture = Fixture::installed(None);
    let project = project_with_tag(&fixture);
    let as_reader = |id: &str, input: Value| fixture.call_as(crate::principal::reader(), id, input);
    let scan = json!({ "project": project, "kind": "tag", "name": "v1" });
    assert_eq!(as_reader("snapshots.scan_base", scan), Err("AUTH-401"));
    scan_base(&fixture, project, "tag", "v1").unwrap();
    let delete = json!({ "project": project });
    assert_eq!(as_reader("snapshots.delete_base", delete), Err("AUTH-401"));
    assert_eq!(
        snapshot_count(&fixture, project),
        (1, 1),
        "nothing was deleted"
    );
}

#[test]
fn the_hourly_limit_holds_for_the_browser_too() {
    let fixture = Fixture::installed_with(None, Some("[compare]\nbase_scan_per_hour = 1\n"));
    let project = project_with_tag(&fixture);
    scan_base(&fixture, project, "tag", "v1").unwrap();
    assert_eq!(scan_base(&fixture, project, "tag", "v1"), Err("CMP-406"));
    assert_eq!(
        snapshot_count(&fixture, project),
        (1, 1),
        "only the first scan is kept"
    );
}

#[test]
fn deleting_the_base_scans_of_an_unknown_project_changes_nothing_of_another() {
    let fixture = Fixture::installed(None);
    let project = project_with_tag(&fixture);
    scan_base(&fixture, project, "tag", "v1").unwrap();
    let other = project + 1000;
    assert!(
        fixture
            .call("snapshots.delete_base", json!({ "project": other }))
            .is_err()
    );
    assert_eq!(snapshot_count(&fixture, project), (1, 1));
}
