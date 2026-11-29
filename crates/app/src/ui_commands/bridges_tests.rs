//! The screen "Bridges" through the path the server takes (ADR 0126).

use std::fs;

use serde_json::{Value, json};

use super::stats_tests::project;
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

/// A scanned project whose project file holds `text`.
fn with_file(text: &str) -> (Fixture, u64) {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    fs::write(
        fixture.root.path().join("app").join(".codeskimr.toml"),
        text,
    )
    .unwrap();
    (fixture, id)
}

fn show(fixture: &Fixture, id: u64) -> Value {
    fixture
        .call("bridges.show", json!({ "project": id }))
        .unwrap()
}

#[test]
fn a_rule_shows_its_links_and_a_rule_that_is_too_wide_says_so() {
    let (fixture, id) = with_file(&format!("[bridges]\nmax_links = 10\n{RULES}"));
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
    let (fixture, id) = with_file("");
    let answer = show(&fixture, id);
    assert_eq!(answer["rules"].as_array().unwrap().len(), 0);
    assert_eq!(answer["max_links"], 500);
}

#[test]
fn a_project_file_that_cannot_be_read_is_an_error_of_the_file() {
    let (fixture, id) = with_file("[bridges\nbroken");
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
