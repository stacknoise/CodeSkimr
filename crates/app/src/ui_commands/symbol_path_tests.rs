//! The call path between two symbols (ADR 0217), through the path the server takes.

use std::fs;

use serde_json::{Value, json};

use super::symbol_sequence_tests::member_of;
use super::tests::{Fixture, added};

/// `Run` calls `Middle`, which calls `Leaf`; `Island` calls nobody.
const CHAIN: &str = "namespace Demo;\n\npublic class Chain\n{\n    public void Run()\n    {\n        Middle();\n    }\n\n    public void Middle()\n    {\n        Leaf();\n    }\n\n    public void Leaf()\n    {\n    }\n\n    public void Island()\n    {\n    }\n}\n";

fn with_chain() -> (Fixture, u64) {
    let fixture = Fixture::new();
    fs::write(fixture.root.path().join("app/Chain.cs"), CHAIN).unwrap();
    let project = added(&fixture);
    (fixture, project)
}

fn member_id(fixture: &Fixture, project: u64, name: &str) -> Value {
    member_of(fixture, project, "Chain", name)
}

fn path(fixture: &Fixture, project: u64, from: &Value, to: &Value) -> Result<Value, &'static str> {
    fixture.call(
        "symbols.path",
        json!({ "project": project, "from": from, "to": to }),
    )
}

#[test]
fn the_path_lists_every_call_with_its_place_and_its_certainty() {
    let (fixture, project) = with_chain();
    let run = member_id(&fixture, project, "Run");
    let leaf = member_id(&fixture, project, "Leaf");
    let found = path(&fixture, project, &run, &leaf).unwrap();
    let routes = found["routes"].as_array().unwrap();
    assert_eq!(routes.len(), 1);
    assert_eq!(routes[0]["length"], 2);
    let steps = routes[0]["steps"].as_array().unwrap();
    assert!(
        steps[0]["caller"]["qualified_name"]
            .as_str()
            .unwrap()
            .ends_with("Chain.Run")
    );
    assert!(
        steps[1]["callee"]["qualified_name"]
            .as_str()
            .unwrap()
            .ends_with("Chain.Leaf")
    );
    assert!(steps[0]["line"].as_u64().unwrap() >= 1);
    assert_eq!(found["cut"], false);
}

#[test]
fn a_depth_that_is_too_short_and_an_unreachable_target_give_no_route() {
    let (fixture, project) = with_chain();
    let run = member_id(&fixture, project, "Run");
    let leaf = member_id(&fixture, project, "Leaf");
    let island = member_id(&fixture, project, "Island");
    let short = fixture
        .call(
            "symbols.path",
            json!({ "project": project, "from": run, "to": leaf, "depth": 1 }),
        )
        .unwrap();
    assert_eq!(short["routes"].as_array().unwrap().len(), 0);
    assert_eq!(short["depth"], 1);
    let none = path(&fixture, project, &run, &island).unwrap();
    assert_eq!(none["routes"].as_array().unwrap().len(), 0);
}

#[test]
fn an_unknown_symbol_is_refused() {
    let (fixture, project) = with_chain();
    let run = member_id(&fixture, project, "Run");
    assert!(path(&fixture, project, &run, &json!(999_999)).is_err());
    assert!(path(&fixture, project, &json!(999_999), &run).is_err());
}
