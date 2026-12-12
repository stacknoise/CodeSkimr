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

/// The id of the member `name` of the type `owner`.
pub(super) fn member_of(fixture: &Fixture, project: u64, owner: &str, name: &str) -> Value {
    let outline = fixture
        .call("explorer.outline", json!({ "project": project }))
        .unwrap();
    let types = outline["layers"][0]["namespaces"][0]["types"]
        .as_array()
        .unwrap();
    let owner = types.iter().find(|one| one["name"] == owner).unwrap()["id"].clone();
    fixture
        .call(
            "explorer.symbol",
            json!({ "project": project, "symbol": owner }),
        )
        .unwrap()["members"]
        .as_array()
        .unwrap()
        .iter()
        .find(|member| member["name"] == name)
        .unwrap()["id"]
        .clone()
}

fn checkout_member(fixture: &Fixture, project: u64, name: &str) -> Value {
    member_of(fixture, project, "Checkout", name)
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

/// A class that calls itself, a pair that call each other, and a caller of many helpers.
fn loops_source() -> String {
    let mut text = String::from(
        "namespace Demo;\n\npublic class Loops\n{\n    public int Fact(int n)\n    {\n        return Fact(n - 1);\n    }\n\n    public void Ping()\n    {\n        Pong();\n    }\n\n    public void Pong()\n    {\n        Ping();\n    }\n\n    public void Many()\n    {\n",
    );
    for _ in 0..210 {
        text.push_str("        Leaf();\n");
    }
    text.push_str("    }\n\n    public void Leaf()\n    {\n    }\n}\n");
    text
}

fn with_loops() -> (Fixture, u64) {
    let fixture = Fixture::new();
    fs::write(fixture.root.path().join("app/Loops.cs"), loops_source()).unwrap();
    let project = added(&fixture);
    (fixture, project)
}

fn loops_member(fixture: &Fixture, project: u64, name: &str) -> Value {
    member_of(fixture, project, "Loops", name)
}

#[test]
fn a_recursive_call_is_an_arrow_but_is_not_expanded() {
    let (fixture, project) = with_loops();
    let fact = loops_member(&fixture, project, "Fact");
    let shown = sequence(&fixture, project, &fact).unwrap();
    assert_eq!(shown["calls"].as_array().unwrap().len(), 1);
    assert_eq!(shown["calls"][0]["depth"], 1);
    let ping = loops_member(&fixture, project, "Ping");
    let ring = sequence(&fixture, project, &ping).unwrap();
    let names: Vec<&str> = ring["calls"]
        .as_array()
        .unwrap()
        .iter()
        .map(|call| call["callee"]["qualified_name"].as_str().unwrap())
        .collect();
    assert_eq!(names.len(), 2, "{names:?}");
    assert!(
        names[0].ends_with("Pong") && names[1].ends_with("Ping"),
        "{names:?}"
    );
}

#[test]
fn the_calls_stop_at_the_limit_and_the_answer_counts_what_was_cut() {
    let (fixture, project) = with_loops();
    let many = loops_member(&fixture, project, "Many");
    let shown = sequence(&fixture, project, &many).unwrap();
    assert_eq!(shown["calls"].as_array().unwrap().len(), 200);
    assert_eq!(shown["cut"], 10);
}

/// A method with a loop and a branch that each call a helper; the helper calls stand on lines 9
/// and 13 of the file.
const CYCLE: &str = "namespace Demo;\n\npublic class Cycle\n{\n    public void Each(int[] items)\n    {\n        foreach (var item in items)\n        {\n            Leaf();\n        }\n        if (items.Length > 0)\n        {\n            Leaf();\n        }\n    }\n\n    public void Leaf()\n    {\n    }\n}\n";

#[test]
fn the_lines_of_the_calls_are_counted_like_the_lines_of_the_flow_nodes() {
    let fixture = Fixture::new();
    fs::write(fixture.root.path().join("app/Cycle.cs"), CYCLE).unwrap();
    let project = added(&fixture);
    let each = member_of(&fixture, project, "Cycle", "Each");
    let shown = sequence(&fixture, project, &each).unwrap();
    let call_lines: Vec<u64> = shown["calls"]
        .as_array()
        .unwrap()
        .iter()
        .map(|call| call["line"].as_u64().unwrap())
        .collect();
    assert_eq!(call_lines, [9, 13]);
    let explained = fixture
        .call(
            "symbols.explain",
            json!({ "project": project, "symbol": each }),
        )
        .unwrap();
    let nodes = explained["flow"]["nodes"].as_array().unwrap();
    let step_lines: Vec<u64> = nodes
        .iter()
        .filter(|node| node["kind"] == "step")
        .map(|node| node["first_line"].as_u64().unwrap())
        .collect();
    assert_eq!(step_lines, call_lines, "{explained}");
    let kinds: Vec<&str> = nodes
        .iter()
        .map(|node| node["kind"].as_str().unwrap())
        .collect();
    assert!(
        kinds.contains(&"loop") && kinds.contains(&"decision"),
        "{kinds:?}"
    );
}

// The call path between two symbols (ADR 0217), through the path the server takes.

/// `Run` calls `Middle`, which calls `Leaf`; `Island` calls nobody.
const CHAIN: &str = "namespace Demo;\n\npublic class Chain\n{\n    public void Run()\n    {\n        Middle();\n    }\n\n    public void Middle()\n    {\n        Leaf();\n    }\n\n    public void Leaf()\n    {\n    }\n\n    public void Island()\n    {\n    }\n}\n";

fn with_chain() -> (Fixture, u64) {
    let fixture = Fixture::new();
    fs::write(fixture.root.path().join("app/Chain.cs"), CHAIN).unwrap();
    let project = added(&fixture);
    (fixture, project)
}

fn chain_member(fixture: &Fixture, project: u64, name: &str) -> Value {
    member_of(fixture, project, "Chain", name)
}

fn call_path(
    fixture: &Fixture,
    project: u64,
    from: &Value,
    to: &Value,
) -> Result<Value, &'static str> {
    fixture.call(
        "symbols.path",
        json!({ "project": project, "from": from, "to": to }),
    )
}

#[test]
fn the_path_lists_every_call_with_its_place_and_its_certainty() {
    let (fixture, project) = with_chain();
    let run = chain_member(&fixture, project, "Run");
    let leaf = chain_member(&fixture, project, "Leaf");
    let found = call_path(&fixture, project, &run, &leaf).unwrap();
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
    let run = chain_member(&fixture, project, "Run");
    let leaf = chain_member(&fixture, project, "Leaf");
    let island = chain_member(&fixture, project, "Island");
    let short = fixture
        .call(
            "symbols.path",
            json!({ "project": project, "from": run, "to": leaf, "depth": 1 }),
        )
        .unwrap();
    assert_eq!(short["routes"].as_array().unwrap().len(), 0);
    assert_eq!(short["depth"], 1);
    let none = call_path(&fixture, project, &run, &island).unwrap();
    assert_eq!(none["routes"].as_array().unwrap().len(), 0);
}

#[test]
fn an_unknown_symbol_is_refused() {
    let (fixture, project) = with_chain();
    let run = chain_member(&fixture, project, "Run");
    assert!(call_path(&fixture, project, &run, &json!(999_999)).is_err());
    assert!(call_path(&fixture, project, &json!(999_999), &run).is_err());
}

fn reach(fixture: &Fixture, project: u64, symbol: &Value, way: &str) -> Vec<String> {
    let found = fixture
        .call(
            "symbols.path_reach",
            json!({ "project": project, "symbol": symbol, "way": way }),
        )
        .unwrap();
    found["symbols"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["qualified_name"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn the_reach_lists_what_a_symbol_can_reach_and_what_can_reach_it() {
    let (fixture, project) = with_chain();
    let run = chain_member(&fixture, project, "Run");
    let leaf = chain_member(&fixture, project, "Leaf");
    let forward = reach(&fixture, project, &run, "forward");
    assert!(forward.iter().any(|name| name.ends_with("Chain.Leaf")));
    assert!(!forward.iter().any(|name| name.ends_with("Chain.Island")));
    let backward = reach(&fixture, project, &leaf, "backward");
    assert!(backward.iter().any(|name| name.ends_with("Chain.Run")));
    assert_eq!(reach(&fixture, project, &leaf, "forward").len(), 0);
}

#[test]
fn the_reach_of_an_unknown_symbol_is_refused() {
    let (fixture, project) = with_chain();
    assert!(
        fixture
            .call(
                "symbols.path_reach",
                json!({ "project": project, "symbol": 999_999, "way": "forward" }),
            )
            .is_err()
    );
}
