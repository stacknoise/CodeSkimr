//! `explorer.locate` through the path the server takes: a name finds the symbol of the newest scan.

use serde_json::json;

use super::stats_tests::project;
use super::tests::Fixture;

#[test]
fn a_name_finds_the_symbol_of_the_newest_scan() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    let found = fixture
        .call(
            "explorer.locate",
            json!({ "project": id, "name": "Demo.Calculator.Add" }),
        )
        .unwrap();
    assert!(found["symbol"]["id"].is_u64(), "{found}");
    assert_eq!(found["symbol"]["kind"], "method", "{found}");
    assert!(
        found["line"].as_u64().is_some_and(|line| line >= 1),
        "{found}"
    );
}

#[test]
fn an_unknown_name_and_an_unknown_project_are_answered_plainly() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    let none = fixture
        .call(
            "explorer.locate",
            json!({ "project": id, "name": "Demo.Gone.Nothing" }),
        )
        .unwrap();
    assert!(none["symbol"].is_null() && none["line"].is_null(), "{none}");
    let unknown = fixture.call("explorer.locate", json!({ "project": 9999, "name": "A.B" }));
    assert_eq!(unknown, Err("PRJ-201"));
}
