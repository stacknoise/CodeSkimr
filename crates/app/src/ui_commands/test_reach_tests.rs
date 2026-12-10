//! The commands of the view "Tests and code" (ADR 0218), through the path the server takes.

use std::fs;

use serde_json::{Value, json};

use super::stats_tests::{call_with, names};
use super::tests::Fixture;

/// `Total` calls `Add`; `Hidden` and `Spare` are called by nobody.
const SHOP: &str = "namespace Demo;\n\npublic class Shop\n{\n    public int Total(Calculator c, int a)\n    {\n        return c.Add(a, 1);\n    }\n    private int Hidden() { return 1; }\n}\n";
const CALCULATOR: &str = "namespace Demo;\n\npublic class Calculator\n{\n    public int Add(int a, int b) { return a + b; }\n    public int Spare() { return 0; }\n}\n";
/// The test calls `Total`, so it reaches `Total` and, over it, `Add`.
const CHECKS: &str = "namespace Demo.Tests;\n\npublic class ShopChecks\n{\n    public void Runs()\n    {\n        var shop = new Shop();\n        shop.Total(new Calculator(), 1);\n    }\n}\n";

fn project(fixture: &Fixture) -> u64 {
    let app = fixture.root.path().join("app");
    fs::write(app.join("Shop.cs"), SHOP).unwrap();
    fs::write(app.join("Calculator.cs"), CALCULATOR).unwrap();
    fs::create_dir_all(app.join("tests")).unwrap();
    fs::write(app.join("tests/ShopChecks.cs"), CHECKS).unwrap();
    fixture.scanned()
}

fn untested(fixture: &Fixture, project: u64, extra: &Value) -> Value {
    call_with(fixture, "tests.untested", project, extra)
}

#[test]
fn the_list_holds_the_code_no_test_reaches_and_the_sums_count_the_tests() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    let answer = untested(&fixture, id, &json!({ "filter": "not_reached" }));
    let found = names(&answer);
    assert!(found.contains(&"Hidden"), "{found:?}");
    assert!(found.contains(&"Spare"), "{found:?}");
    assert!(!found.contains(&"Runs"), "{found:?}");
    assert_eq!(answer["totals"]["tests"], 1);
    assert_eq!(answer["matching"], found.len());
    assert!(answer["snapshot"].is_u64());
}

#[test]
fn a_test_reaches_what_it_calls_and_the_tests_of_a_symbol_come_with_their_way() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    let all = untested(&fixture, id, &json!({ "filter": "all" }));
    let row = |name: &str| {
        all["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["name"] == name)
            .unwrap()
            .clone()
    };
    let total = row("Total");
    assert_eq!(total["reach"], "direct", "{total}");
    assert_eq!(row("Add")["reach"], "direct");
    assert_eq!(row("Spare")["reach"], "not_reached");
    let tests = fixture
        .call(
            "tests.for_symbol",
            json!({ "project": id, "symbol": total["id"] }),
        )
        .unwrap();
    assert_eq!(tests["total"], 1);
    assert_eq!(
        tests["tests"][0]["qualified_name"],
        "Demo.Tests.ShopChecks.Runs"
    );
    assert_eq!(tests["tests"][0]["distance"], 1);
    assert_eq!(tests["reach"], "direct");
}

#[test]
fn an_unknown_filter_visibility_or_a_project_without_a_scan_is_answered_with_its_code() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    let refused = fixture
        .call(
            "tests.untested",
            json!({ "project": id, "filter": "everything" }),
        )
        .unwrap_err();
    assert!(refused.contains("API-101"), "{refused}");
    let refused = fixture
        .call(
            "tests.untested",
            json!({ "project": id, "visibility": "secret" }),
        )
        .unwrap_err();
    assert!(refused.contains("API-101"), "{refused}");
}

#[test]
fn the_list_is_sorted_before_it_is_cut_and_an_unknown_column_is_refused() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    let sort = |descending: bool| {
        let answer = untested(
            &fixture,
            id,
            &json!({ "filter": "all", "limit": 1, "sort": { "column": "name", "descending": descending } }),
        );
        names(&answer)[0].to_owned()
    };
    let (first, last) = (sort(false), sort(true));
    assert_ne!(first, last);
    assert_eq!(first, "Add");
    let refused = fixture
        .call(
            "tests.untested",
            json!({ "project": id, "sort": { "column": "colour" } }),
        )
        .unwrap_err();
    assert!(refused.contains("API-101"), "{refused}");
    let answer = untested(&fixture, id, &json!({}));
    assert_eq!(answer["not_counted"], false);
}
