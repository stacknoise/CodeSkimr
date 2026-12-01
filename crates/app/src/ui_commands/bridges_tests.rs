//! The screen "Bridges" through the path the server takes (ADR 0126).

use std::fs;

use serde_json::{Value, json};

use super::rules_tests::with_rules;
use super::tests::Fixture;

const RULES: &str = r#"
[[bridges.rule]]
name = "totals"
kind = "name"
contract = "the shop asks the calculator"
[bridges.rule.provider]
symbols = ["Demo.Calculator.Add"]
[bridges.rule.consumer]
symbols = ["Demo.Shop.Total"]

[[bridges.rule]]
name = "wide"
kind = "key"
contract = "everything"
[bridges.rule.provider]
symbols = ["*"]
[bridges.rule.consumer]
symbols = ["*"]
"#;

fn show(fixture: &Fixture, id: u64) -> Value {
    fixture
        .call("bridges.show", json!({ "project": id }))
        .unwrap()
}

#[test]
fn a_rule_shows_its_links_and_a_rule_that_is_too_wide_says_so() {
    let (fixture, id) = with_rules(&format!("[bridges]\nmax_links = 10\n{RULES}"));
    let answer = show(&fixture, id);
    assert_eq!(answer["scanned"], true);
    assert_eq!(answer["max_links"], 10);
    let rules = answer["rules"].as_array().unwrap();
    assert_eq!(rules.len(), 2);
    assert_eq!(rules[0]["name"], "totals");
    assert_eq!(rules[0]["links"], 1);
    assert_eq!(
        rules[0]["sample"][0]["from"]["qualified_name"],
        "Demo.Shop.Total"
    );
    assert_eq!(
        rules[0]["sample"][0]["to"]["qualified_name"],
        "Demo.Calculator.Add"
    );
    assert_eq!(rules[1]["code"], "CFG-107");
    assert!(rules[1]["links"].as_u64().unwrap() > 10);
}

#[test]
fn a_project_without_rules_has_an_empty_list() {
    let (fixture, id) = with_rules("");
    let answer = show(&fixture, id);
    assert_eq!(answer["rules"].as_array().unwrap().len(), 0);
    assert_eq!(answer["max_links"], 500);
}

#[test]
fn a_project_file_that_cannot_be_read_is_an_error_of_the_file() {
    let (fixture, id) = with_rules("[bridges\nbroken");
    let error = fixture
        .call("bridges.show", json!({ "project": id }))
        .unwrap_err();
    assert_eq!(error.to_string(), "CFG-102");
}

#[test]
fn before_the_first_scan_the_rules_are_listed_with_no_links() {
    let fixture = Fixture::installed(None);
    fixture.registered(5);
    fs::write(
        fixture.root.path().join("app").join(".codeskimr.toml"),
        RULES,
    )
    .unwrap();
    let answer = show(&fixture, 5);
    assert_eq!(answer["scanned"], false);
    let rules = answer["rules"].as_array().unwrap();
    assert_eq!(rules.len(), 2);
    assert_eq!(rules[0]["links"], 0);
    assert_eq!(rules[0]["sample"].as_array().unwrap().len(), 0);
}

/// The usages answer of the provider `Demo.Calculator.Add` of the rule `totals`, in one direction.
fn usages_of_provider(fixture: &Fixture, id: u64, way: &str) -> Value {
    let symbol = show(fixture, id)["rules"][0]["sample"][0]["to"]["id"].clone();
    fixture
        .call(
            "usages.query",
            json!({ "project": id, "symbol": symbol, "way": way, "depth": 1, "include_tests": true }),
        )
        .unwrap()
}

#[test]
fn the_usages_of_a_provider_list_its_consumers_over_the_bridge_apart_from_the_hits() {
    let (fixture, id) = with_rules(&format!("[bridges]\nmax_links = 10\n{RULES}"));
    let answer = usages_of_provider(&fixture, id, "both");
    let walk = &answer["bridge_incoming"];
    assert_eq!(walk["total"], 1);
    assert_eq!(walk["hits"][0]["rule"], "totals");
    assert_eq!(walk["hits"][0]["kind"], "name");
    assert_eq!(
        walk["hits"][0]["other"]["qualified_name"],
        "Demo.Shop.Total"
    );
    assert_eq!(answer["summary"]["bridged"], 1);
    let hits = answer["incoming"]["hits"].as_array().unwrap().len();
    assert_eq!(
        answer["summary"]["places"], hits,
        "a bridge use is no place of the scan: {answer}"
    );
    assert_eq!(answer["bridge_outgoing"]["total"], 0);
}

#[test]
fn a_walk_in_one_direction_asks_for_the_bridges_of_that_direction_only() {
    let (fixture, id) = with_rules(&format!("[bridges]\nmax_links = 10\n{RULES}"));
    let answer = usages_of_provider(&fixture, id, "outgoing");
    assert!(answer["bridge_incoming"].is_null());
    assert_eq!(answer["bridge_outgoing"]["total"], 0);
    assert_eq!(
        answer["summary"]["bridged"], 1,
        "the count is of the consumers"
    );
}
