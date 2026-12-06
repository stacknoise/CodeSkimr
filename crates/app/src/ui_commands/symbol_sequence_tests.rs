//! The sequence of the calls of a symbol (ADR 0197), through the path the server takes.

use std::fs;

use serde_json::{Value, json};

use super::tests::{Fixture, added, member_id, type_id};

/// A caller that calls `Add` twice, once in a nested call, and a helper below it.
const CHECKOUT: &str = "namespace Demo;\n\npublic class Checkout\n{\n    public int Total(Calculator calculator)\n    {\n        var first = calculator.Add(1, 2);\n        return Twice(calculator.Add(first, 3));\n    }\n\n    public int Twice(int value)\n    {\n        return value * 2;\n    }\n}\n";

fn sequence(fixture: &Fixture, project: u64, symbol: &Value) -> Result<Value, &'static str> {
    fixture.call(
        "symbols.sequence",
        json!({ "project": project, "symbol": symbol }),
    )
}

/// The id of the member `name` of the type `Checkout`.
fn checkout_member(fixture: &Fixture, project: u64, name: &str) -> Value {
    let outline = fixture
        .call("explorer.outline", json!({ "project": project }))
        .unwrap();
    let types = outline["layers"][0]["namespaces"][0]["types"]
        .as_array()
        .unwrap();
    let checkout = types.iter().find(|one| one["name"] == "Checkout").unwrap()["id"].clone();
    fixture
        .call(
            "explorer.symbol",
            json!({ "project": project, "symbol": checkout }),
        )
        .unwrap()["members"]
        .as_array()
        .unwrap()
        .iter()
        .find(|member| member["name"] == name)
        .unwrap()["id"]
        .clone()
}

fn with_checkout() -> (Fixture, u64) {
    let fixture = Fixture::new();
    fs::write(fixture.root.path().join("app/Checkout.cs"), CHECKOUT).unwrap();
    let project = added(&fixture);
    (fixture, project)
}

#[test]
fn the_calls_come_in_the_order_of_the_code_with_a_column_for_each_class() {
    let (fixture, project) = with_checkout();
    let total = checkout_member(&fixture, project, "Total");
    let shown = sequence(&fixture, project, &total).unwrap();
    let calls = shown["calls"].as_array().unwrap();
    let lines: Vec<u64> = calls
        .iter()
        .map(|call| call["line"].as_u64().unwrap())
        .collect();
    assert!(lines.windows(2).all(|pair| pair[0] <= pair[1]), "{lines:?}");
    assert!(calls.iter().any(|call| {
        call["callee"]["qualified_name"]
            .as_str()
            .unwrap()
            .ends_with("Calculator.Add")
    }));
    assert_eq!(calls[0]["number"], 1);
    let columns: Vec<&str> = shown["participants"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["name"].as_str().unwrap())
        .collect();
    assert_eq!(columns[0], "Checkout");
    assert!(columns.contains(&"Calculator"));
    assert_eq!(shown["cut"], 0);
}

#[test]
fn a_call_makes_the_calls_of_its_callee_follow_one_step_deeper() {
    let (fixture, project) = with_checkout();
    let total = checkout_member(&fixture, project, "Total");
    let shown = sequence(&fixture, project, &total).unwrap();
    let first = shown["calls"].as_array().unwrap()[0].clone();
    assert_eq!(first["depth"], 1);
    let none = fixture
        .call(
            "symbols.sequence",
            json!({ "project": project, "symbol": total, "depth": 1 }),
        )
        .unwrap();
    let flat = none["calls"]
        .as_array()
        .unwrap()
        .iter()
        .all(|call| call["depth"] == 1);
    assert!(flat, "depth 1 lists only the calls of the start");
}

#[test]
fn a_type_has_no_sequence_and_an_unknown_symbol_is_refused() {
    let (fixture, project) = with_checkout();
    let kind = type_id(&fixture, project);
    assert!(sequence(&fixture, project, &kind).is_err());
    assert!(sequence(&fixture, project, &json!(999_999)).is_err());
    let add = member_id(&fixture, project, "Add");
    let alone = sequence(&fixture, project, &add).unwrap();
    assert_eq!(alone["calls"].as_array().unwrap().len(), 0);
}
