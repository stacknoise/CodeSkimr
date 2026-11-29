//! The command `bridges.suggest` through the path the server takes (ADR 0126).

use std::fs;

use serde_json::json;

use super::rules_tests::with_rules;
use super::tests::Fixture;
use crate::principal;

const SPEC: &str = r#"{"openapi":"3.0.0","paths":{
  "/orders/{id}":{"get":{"operationId":"getOrder"}},
  "/orders":{"post":{"operationId":"createOrder"},"get":{}}}}"#;

fn write(fixture: &Fixture, path: &str, text: &str) {
    let full = fixture.root.path().join("app").join(path);
    fs::create_dir_all(full.parent().unwrap()).unwrap();
    fs::write(full, text).unwrap();
}

#[test]
fn every_operation_with_an_id_is_suggested_with_its_file() {
    let (fixture, id) = with_rules("");
    write(&fixture, "api/openapi.json", SPEC);
    write(&fixture, "node_modules/x/openapi.json", SPEC);
    write(&fixture, "package.json", "{\"name\":\"x\"}");
    let answer = fixture
        .call("bridges.suggest", json!({ "project": id }))
        .unwrap();
    assert_eq!(answer["files"].as_array().unwrap().len(), 1, "{answer}");
    assert_eq!(answer["files"][0]["path"], "api/openapi.json");
    assert_eq!(answer["files"][0]["skipped"], 1);
    let rules = answer["suggestions"].as_array().unwrap();
    assert_eq!(rules.len(), 2);
    assert_eq!(rules[0]["contract"], "POST /orders");
    assert_eq!(rules[0]["source"], "api/openapi.json");
    assert_eq!(rules[0]["kind"], "route");
    assert_eq!(answer["truncated"], false);
}

#[test]
fn a_rule_with_the_name_of_a_draft_is_not_suggested_again() {
    let (fixture, id) = with_rules("");
    write(&fixture, "openapi.json", SPEC);
    let first = fixture
        .call("bridges.suggest", json!({ "project": id }))
        .unwrap();
    let kept = json!([first["suggestions"][0]
        .as_object()
        .map(|rule| {
            let mut copy = rule.clone();
            copy.remove("source");
            copy
        })
        .unwrap()]);
    fixture
        .call("bridges.set", json!({ "project": id, "rules": kept }))
        .unwrap();
    let again = fixture
        .call("bridges.suggest", json!({ "project": id }))
        .unwrap();
    assert_eq!(again["suggestions"].as_array().unwrap().len(), 1);
    assert_eq!(again["already"], 1);
}

#[test]
fn a_git_project_and_a_caller_without_the_right_are_refused() {
    let fixture = Fixture::installed(None);
    fixture.registered_git(7);
    assert_eq!(
        fixture.call("bridges.suggest", json!({ "project": 7 })),
        Err("PRJ-101")
    );
    assert_eq!(
        fixture.call_as(
            principal::nobody(),
            "bridges.suggest",
            json!({ "project": 7 })
        ),
        Err("AUTH-401")
    );
}
