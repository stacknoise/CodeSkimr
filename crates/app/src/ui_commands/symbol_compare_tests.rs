//! The comparison of two symbols and places side by side (ADR 0154), through the path the server
//! takes.

use serde_json::{Value, json};

use super::tests::{Fixture, added, member_id, run_as, type_id};
use crate::principal;

#[test]
fn two_symbols_are_shown_side_by_side_with_the_rows_of_their_difference() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let class = type_id(&fixture, project);
    let add = member_id(&fixture, project, "Add");
    let shown = fixture
        .call(
            "symbols.compare",
            json!({ "project": project, "left": { "symbol": class }, "right": { "symbol": add } }),
        )
        .unwrap();
    assert_eq!(shown["left"]["name"], "Demo.Calculator");
    assert_eq!(shown["right"]["name"], "Demo.Calculator.Add");
    assert_eq!(shown["left"]["lines"][0], "public class Calculator");
    assert_eq!(shown["rows_skipped"], false);
    let rows = shown["rows"].as_array().unwrap();
    assert!(!rows.is_empty());
    let kinds = ["equal", "removed", "added", "changed"];
    assert!(
        rows.iter()
            .all(|row| kinds.contains(&row["kind"].as_str().unwrap()))
    );
    let total = shown["removed"].as_u64().unwrap() + shown["changed"].as_u64().unwrap();
    assert!(total > 0);
}

#[test]
fn a_place_is_read_from_the_folder_like_a_symbol() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let place = json!({ "path": "Calculator.cs", "first_line": 3, "last_line": 4 });
    let shown = fixture
        .call(
            "symbols.compare",
            json!({ "project": project, "left": place, "right": {
                "path": "Calculator.cs", "first_line": 3, "last_line": 5 } }),
        )
        .unwrap();
    assert_eq!(shown["left"]["name"], Value::Null);
    assert_eq!(shown["left"]["lines"][0], "public class Calculator");
    assert_eq!(shown["similarity_percent"], Value::Null);
    assert_eq!(
        (shown["removed"].as_u64(), shown["added"].as_u64()),
        (Some(0), Some(1))
    );
}

#[test]
fn a_symbol_is_not_compared_with_itself() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let class = type_id(&fixture, project);
    let refused = fixture.call(
        "symbols.compare",
        json!({ "project": project, "left": { "symbol": class }, "right": { "symbol": class } }),
    );
    assert_eq!(refused.unwrap_err(), "CMP-401");
}

#[test]
fn lines_that_do_not_exist_have_no_code_to_compare() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let refused = fixture.call(
        "symbols.compare",
        json!({ "project": project,
            "left": { "path": "Calculator.cs", "first_line": 3, "last_line": 4 },
            "right": { "path": "Calculator.cs", "first_line": 900, "last_line": 901 } }),
    );
    assert_eq!(refused.unwrap_err(), "CMP-402");
}

#[test]
fn a_caller_who_may_not_read_source_gets_no_comparison() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let input = json!({ "project": project,
        "left": { "path": "Calculator.cs", "first_line": 3, "last_line": 4 },
        "right": { "path": "Calculator.cs", "first_line": 3, "last_line": 5 } });
    for caller in [principal::reader(), principal::nobody()] {
        let refused = run_as(&fixture, caller, "symbols.compare", input.clone());
        assert_eq!(refused.unwrap_err(), "AUTH-401");
    }
}
