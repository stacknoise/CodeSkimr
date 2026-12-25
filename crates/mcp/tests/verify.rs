//! `verify_change` against fake ports (ADR 0235).

#[cfg(test)]
mod common;

use std::sync::Arc;

use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{Permission, PermissionSet, Principal};
use codeskimr_mcp::VerifyArgs;
use common::{FakeChangedDiffs, FakeFreshness, FakeScanner, tools, tools_fresh, tools_verifying};
use serde_json::Value;

#[cfg(test)]
fn owner() -> Principal {
    Principal::local_owner()
}

#[cfg(test)]
fn args() -> VerifyArgs {
    VerifyArgs {
        project: None,
        since: None,
        limit: None,
    }
}

#[cfg(test)]
fn status<'a>(answer: &'a Value, id: &str) -> &'a Value {
    answer["checklist"]
        .as_array()
        .unwrap()
        .iter()
        .find(|point| point["id"] == id)
        .map_or_else(
            || panic!("the checklist has no point {id}"),
            |point| &point["status"],
        )
}

#[cfg(test)]
fn changed(single_snapshot: bool) -> common::FakeChangedDiffs {
    FakeChangedDiffs { single_snapshot }
}

#[test]
fn a_removed_symbol_with_an_untouched_usage_leaves_the_usages_open() {
    let answer = tools().verify_change(&owner(), &args()).unwrap();
    assert_eq!(answer["compared"]["base"], 1);
    assert_eq!(answer["compared"]["target"], 2);
    assert_eq!(status(&answer, "snapshot_current"), "done");
    assert_eq!(status(&answer, "usages_adapted"), "open");
    assert_eq!(answer["not_touched"][0]["symbol"], "Shop.Checkout.Cart.Pay");
    assert_eq!(answer["not_touched"][0]["cause"], "removed");
    assert_eq!(answer["not_touched"][0]["from"], "Shop.Orders.Place");
    assert!(answer["note"].as_str().unwrap().contains("ran a test"));
}

#[test]
fn the_files_of_the_change_choose_the_rules_and_the_tests() {
    let diffs = Arc::new(changed(false));
    let verifying = tools_verifying(diffs, Arc::default(), Arc::default());
    let answer = verifying.verify_change(&owner(), &args()).unwrap();
    let paths: Vec<&str> = answer["changes"]["paths"]
        .as_array()
        .unwrap()
        .iter()
        .map(|path| path.as_str().unwrap())
        .collect();
    assert_eq!(paths, ["Reports/A.cs", "src/wallet.cs"]);
    assert_eq!(answer["changes"]["added"], 2);
    assert_eq!(answer["changes"]["complete"], true);
    // The new violation of the rules lies in Reports/A.cs.
    assert_eq!(status(&answer, "rules_kept"), "open");
    assert_eq!(
        answer["rules"]["in_changed_files"][0]["path"],
        "Reports/A.cs"
    );
    // The method has a test, the constructor has none.
    assert_eq!(
        answer["tests"]["to_run"][0]["qualified_name"],
        "AppTests.Runs"
    );
    assert_eq!(
        answer["tests"]["to_run"][0]["reaches"][0],
        "App.Domain.Order.Place"
    );
    assert_eq!(
        answer["tests"]["not_reached"][0],
        "App.Domain.Wallet.Wallet"
    );
    assert_eq!(status(&answer, "tests_reach_changes"), "open");
    assert_eq!(status(&answer, "usages_adapted"), "done");
}

#[test]
fn what_cannot_be_judged_is_unknown_and_never_done() {
    let diffs = Arc::new(changed(false));
    let verifying = tools_verifying(diffs, Arc::default(), FakeFreshness::unknown());
    let answer = verifying.verify_change(&owner(), &args()).unwrap();
    assert_eq!(status(&answer, "snapshot_current"), "unknown");
    assert_eq!(answer["refresh"]["outcome"], "unknown");
    // The folder of the project is no folder that can be read, so the check cannot run.
    assert_eq!(status(&answer, "conventions_kept"), "unknown");
    assert_eq!(answer["conventions"], Value::Null);
}

#[test]
fn a_project_with_one_snapshot_has_nothing_to_compare() {
    let diffs = Arc::new(changed(true));
    let verifying = tools_verifying(diffs, Arc::default(), Arc::default());
    let answer = verifying.verify_change(&owner(), &args()).unwrap();
    assert_eq!(answer["compared"], Value::Null);
    assert_eq!(answer["unavailable"]["code"], "CMP-201");
    assert_eq!(status(&answer, "snapshot_current"), "done");
    assert_eq!(answer["checklist"].as_array().unwrap().len(), 1);
}

#[test]
fn a_caller_who_may_scan_gets_the_changed_files_scanned_first() {
    let scanner = Arc::new(FakeScanner::default());
    let freshness = FakeFreshness::changed(&["Reports/A.cs"]);
    let verifying = tools_fresh(Arc::clone(&scanner), Arc::clone(&freshness));
    let answer = verifying.verify_change(&owner(), &args()).unwrap();
    assert_eq!(answer["refresh"]["outcome"], "scanned");
    assert_eq!(scanner.asked.lock().unwrap().len(), 1);
    // After the scan the folder is read afresh, so a reading from before it cannot say "stale".
    // (one afresh reading before the scan, one after it)
    let afresh = freshness
        .reads
        .lock()
        .unwrap()
        .iter()
        .filter(|reuse| !**reuse)
        .count();
    assert_eq!(afresh, 2);
}

#[test]
fn a_caller_who_may_not_scan_gets_no_scan_and_an_open_snapshot_point() {
    let scanner = Arc::new(FakeScanner::default());
    let freshness = FakeFreshness::changed(&["Reports/A.cs"]);
    let verifying = tools_fresh(Arc::clone(&scanner), freshness);
    let reader = Principal::limited(PermissionSet::none().with(Permission::Read));
    let answer = verifying.verify_change(&reader, &args()).unwrap();
    assert_eq!(answer["refresh"]["outcome"], "no_permission");
    assert_eq!(status(&answer, "snapshot_current"), "open");
    assert_eq!(answer["checklist"][0]["count"], 1);
    assert!(scanner.asked.lock().unwrap().is_empty());
}

#[test]
fn a_reading_principal_is_needed() {
    let nobody = Principal::limited(PermissionSet::none());
    let error = tools().verify_change(&nobody, &args()).unwrap_err();
    assert_eq!(error.code(), ErrorCode::PermissionDenied);
}

#[test]
fn the_symbols_that_are_not_routine_are_named_with_their_reasons() {
    let verifying = tools_verifying(Arc::new(changed(false)), Arc::default(), Arc::default());
    let answer = verifying.verify_change(&owner(), &args()).unwrap();
    let attention = &answer["attention"];
    assert_eq!(
        (
            attention["high"].clone(),
            attention["medium"].clone(),
            attention["routine"].clone()
        ),
        (0.into(), 1.into(), 1.into())
    );
    let first = &attention["look_first"];
    assert_eq!(first.as_array().unwrap().len(), 1);
    assert_eq!(first[0]["qualified_name"], "App.Domain.Order.Place");
    assert_eq!(first[0]["level"], "medium");
    assert_eq!(first[0]["reasons"][0]["reason"], "complexity");
    assert_eq!(first[0]["reasons"][1]["reason"], "hotspot");
}
