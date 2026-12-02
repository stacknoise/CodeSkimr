//! `list_snapshots` against fake ports (ADR 0155).

#[cfg(test)]
mod common;

use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{PermissionSet, Principal};
use codeskimr_mcp::ProjectArgs;
use common::{tools, tools_with};

#[cfg(test)]
fn args() -> ProjectArgs {
    ProjectArgs { project: None }
}

#[test]
fn the_snapshots_come_newest_first_with_the_scans_that_confirmed_them() {
    let answer = tools()
        .list_snapshots(&Principal::local_owner(), &args())
        .unwrap();
    assert_eq!(answer["schema"], 1);
    let snapshots = answer["snapshots"].as_array().unwrap();
    assert_eq!(snapshots.len(), 2, "three scans, two snapshots");
    assert_eq!(snapshots[0]["snapshot"], 2);
    assert_eq!(snapshots[0]["scan"], 2, "the scan that wrote it");
    assert_eq!(snapshots[0]["confirmed"], 1);
    assert_eq!(snapshots[0]["scans"], serde_json::json!([3, 2]));
    assert_eq!(snapshots[0]["files_changed"], 1);
    assert_eq!(snapshots[1]["snapshot"], 1);
    assert_eq!(snapshots[1]["confirmed"], 0);
    assert_eq!(snapshots[1]["files_changed"], serde_json::Value::Null);
    assert_eq!(snapshots[0]["languages"][0]["language"], "rust");
}

#[test]
fn a_caller_who_may_not_read_is_refused() {
    let error = tools()
        .list_snapshots(&Principal::limited(PermissionSet::none()), &args())
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::PermissionDenied);
}

#[test]
fn a_failing_port_gives_its_code() {
    let error = tools_with(common::FakeIndex {
        scanned: true,
        fail: true,
    })
    .list_snapshots(&Principal::local_owner(), &args())
    .unwrap_err();
    assert_eq!(error.code(), ErrorCode::DatabaseFailed);
}
