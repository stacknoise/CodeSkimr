//! `find_tests` against fake ports (ADR 0218).

#[cfg(test)]
mod common;

use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{Permission, PermissionSet, Principal};
use codeskimr_mcp::TestsArgs;
use common::tools;

#[cfg(test)]
fn owner() -> Principal {
    Principal::local_owner()
}

#[cfg(test)]
fn args() -> TestsArgs {
    TestsArgs {
        symbol: None,
        filter: None,
        visibility: None,
        language: None,
        only_checked: None,
        sort: None,
        descending: None,
        project: None,
        limit: None,
        offset: None,
    }
}

#[test]
fn without_a_symbol_the_code_that_needs_a_test_is_listed_with_the_totals() {
    let answer = tools().find_tests(&owner(), &args()).unwrap();
    assert_eq!(answer["total"], 2);
    assert_eq!(answer["totals"]["symbols"], 3);
    assert_eq!(answer["totals"]["tests"], 5);
    assert_eq!(answer["symbols"][0]["name"], "Orphan");
    assert_eq!(answer["symbols"][0]["reach"], "not_reached");
    assert_eq!(answer["symbols"][0]["distance"], serde_json::Value::Null);
    assert_eq!(answer["symbols"][1]["reach"], "indirect");
    assert_eq!(answer["symbols"][1]["distance"], 4);
    assert!(
        answer["note"]
            .as_str()
            .unwrap()
            .contains("not line coverage")
    );
}

#[test]
fn the_filter_cuts_the_list() {
    let mut ask = args();
    ask.filter = Some("all".to_owned());
    assert_eq!(tools().find_tests(&owner(), &ask).unwrap()["total"], 3);
    ask.filter = Some("not_reached".to_owned());
    assert_eq!(tools().find_tests(&owner(), &ask).unwrap()["total"], 1);
}

#[test]
fn an_unknown_filter_or_visibility_is_an_invalid_argument() {
    let mut ask = args();
    ask.filter = Some("everything".to_owned());
    let error = tools().find_tests(&owner(), &ask).unwrap_err();
    assert_eq!(error.code(), ErrorCode::ToolArgumentsInvalid);
    let mut ask = args();
    ask.visibility = Some("secret".to_owned());
    let error = tools().find_tests(&owner(), &ask).unwrap_err();
    assert_eq!(error.code(), ErrorCode::ToolArgumentsInvalid);
    let mut ask = args();
    ask.sort = Some("colour".to_owned());
    let error = tools().find_tests(&owner(), &ask).unwrap_err();
    assert_eq!(error.code(), ErrorCode::ToolArgumentsInvalid);
}

#[test]
fn a_page_says_where_the_next_one_starts() {
    let mut ask = args();
    ask.filter = Some("all".to_owned());
    ask.limit = Some(2);
    let answer = tools().find_tests(&owner(), &ask).unwrap();
    assert_eq!(answer["symbols"].as_array().unwrap().len(), 2);
    assert_eq!(answer["next_offset"], 2);
}

#[test]
fn checked_tests_come_before_nearer_presumed_ones() {
    let mut ask = args();
    ask.symbol = Some("1".to_owned());
    let answer = tools().find_tests(&owner(), &ask).unwrap();
    assert_eq!(answer["total"], 2);
    assert_eq!(answer["tests"][0]["qualified_name"], "AppTests.Runs");
    assert_eq!(answer["tests"][0]["checked"], true);
    assert_eq!(answer["tests"][1]["qualified_name"], "AppTests.Guesses");
    // The reach is told from the nearest test, checked or not.
    assert_eq!(answer["reach"], "direct");
}

#[test]
fn the_tests_of_a_symbol_can_be_paged() {
    let mut ask = args();
    ask.symbol = Some("1".to_owned());
    ask.limit = Some(1);
    let first = tools().find_tests(&owner(), &ask).unwrap();
    assert_eq!(first["tests"].as_array().unwrap().len(), 1);
    assert_eq!(first["tests"][0]["qualified_name"], "AppTests.Runs");
    assert_eq!(first["next_offset"], 1);
    assert!(first["notice"].is_object(), "{first}");
    ask.offset = Some(1);
    let second = tools().find_tests(&owner(), &ask).unwrap();
    assert_eq!(second["tests"][0]["qualified_name"], "AppTests.Guesses");
    assert!(second["next_offset"].is_null(), "{second}");
}

#[test]
fn with_a_symbol_the_tests_that_reach_it_come_with_distance_and_first_step() {
    let mut ask = args();
    ask.symbol = Some("7".to_owned());
    let answer = tools().find_tests(&owner(), &ask).unwrap();
    assert_eq!(answer["total"], 1);
    assert_eq!(answer["reach"], "indirect");
    let test = &answer["tests"][0];
    assert_eq!(test["qualified_name"], "AppTests.Runs");
    assert_eq!(test["distance"], 3);
    assert_eq!(test["checked"], true);
    assert_eq!(test["first_step"], "App.Entry");
}

#[test]
fn a_reading_principal_is_needed() {
    let nobody = Principal::limited(PermissionSet::none());
    let error = tools().find_tests(&nobody, &args()).unwrap_err();
    assert_eq!(error.code(), ErrorCode::PermissionDenied);
    let reader = Principal::limited(PermissionSet::none().with(Permission::Read));
    assert!(tools().find_tests(&reader, &args()).is_ok());
}
