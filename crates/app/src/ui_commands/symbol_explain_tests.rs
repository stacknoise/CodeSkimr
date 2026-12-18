//! The flow diagram of a symbol (ADR 0158), through the path the server takes.

use std::fs;

use serde_json::{Value, json};

use super::tests::{Fixture, added, member_id, run_as, type_id};
use crate::principal;

/// A class whose method has a branch, a loop and an exit in the middle.
const SHOP: &str = "namespace Demo;\n\npublic class Shop\n{\n    public int Total(int[] prices)\n    {\n        var sum = 0;\n        foreach (var price in prices)\n        {\n            if (price < 0) { return -1; }\n            sum += price;\n        }\n        return sum;\n    }\n}\n";

fn kinds(flow: &Value, key: &str) -> Vec<String> {
    flow[key]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["kind"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn a_method_is_drawn_as_a_graph_with_the_lines_of_its_nodes() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let add = member_id(&fixture, project, "Add");
    let shown = fixture
        .call(
            "symbols.explain",
            json!({ "project": project, "symbol": add }),
        )
        .unwrap();
    assert_eq!(shown["mode"], "flow");
    assert_eq!(shown["name"], "Demo.Calculator.Add");
    assert_eq!(shown["language"], "csharp");
    assert_eq!(shown["first_line"], 5);
    assert_eq!(
        shown["lines"][0],
        "    public int Add(int a, int b) { return a + b; }"
    );
    assert_eq!(kinds(&shown["flow"], "nodes"), ["start", "return", "end"]);
    assert_eq!(shown["flow"]["nodes"][1]["first_line"], 5);
    assert_eq!(shown["flow"]["max_nodes"], 60);
    assert_ne!(shown["tokens"].as_array().unwrap().len(), 0);
}

#[test]
fn branches_and_loops_become_decisions_and_loop_heads() {
    let fixture = Fixture::new();
    fs::write(fixture.root.path().join("app/Calculator.cs"), SHOP).unwrap();
    let project = added(&fixture);
    let shown = fixture
        .call(
            "symbols.explain",
            json!({ "project": project, "name": "Demo.Shop.Total" }),
        )
        .unwrap();
    let nodes = kinds(&shown["flow"], "nodes");
    assert!(nodes.contains(&"loop".to_owned()));
    assert!(nodes.contains(&"decision".to_owned()));
    assert_eq!(nodes.iter().filter(|kind| *kind == "return").count(), 2);
    let edges = kinds(&shown["flow"], "edges");
    assert!(edges.contains(&"back".to_owned()));
    assert!(edges.contains(&"yes".to_owned()));
    assert_eq!(shown["last_line"], 14);
}

/// A TypeScript module with a function and an arrow function that branch.
const ORDER_TS: &str = "export function total(prices: number[]): number {\n  let sum = 0;\n  for (const price of prices) {\n    if (price < 0) { return -1; }\n    sum += price;\n  }\n  return sum;\n}\n\nexport const double = (x: number): number => {\n  if (x < 0) { return 0; }\n  return x * 2;\n};\n";

#[test]
fn a_typescript_function_and_an_arrow_function_are_drawn_too() {
    let fixture = Fixture::new();
    fs::write(fixture.root.path().join("app/order.ts"), ORDER_TS).unwrap();
    let project = added(&fixture);
    for (name, first, last, returns) in [("order.total", 1, 8, 2), ("order.double", 10, 13, 2)] {
        let shown = fixture
            .call(
                "symbols.explain",
                json!({ "project": project, "name": name }),
            )
            .unwrap();
        assert_eq!(shown["language"], "typescript", "{name}");
        assert_eq!(shown["first_line"], first, "{name}");
        assert_eq!(shown["last_line"], last, "{name}");
        let nodes = kinds(&shown["flow"], "nodes");
        assert!(nodes.contains(&"decision".to_owned()), "{name}");
        assert_eq!(
            nodes.iter().filter(|kind| *kind == "return").count(),
            returns,
            "{name}"
        );
    }
}

/// A Rust function and a Java method that branch and return early.
const SIGN_RS: &str =
    "pub fn sign(x: i32) -> i32 {\n    if x < 0 {\n        return -1;\n    }\n    1\n}\n";
const SIGN_JAVA: &str = "package demo;\n\npublic class Sign {\n    public int sign(int x) {\n        if (x < 0) {\n            return -1;\n        }\n        return 1;\n    }\n}\n";

#[test]
fn a_rust_function_and_a_java_method_are_drawn_too() {
    let fixture = Fixture::new();
    fs::write(fixture.root.path().join("app/sign.rs"), SIGN_RS).unwrap();
    fs::write(fixture.root.path().join("app/Sign.java"), SIGN_JAVA).unwrap();
    let project = added(&fixture);
    for (name, language) in [("sign::sign", "rust"), ("demo.Sign.sign", "java")] {
        let shown = fixture
            .call(
                "symbols.explain",
                json!({ "project": project, "name": name }),
            )
            .unwrap();
        assert_eq!(shown["language"], language, "{name}");
        let nodes = kinds(&shown["flow"], "nodes");
        assert!(nodes.contains(&"decision".to_owned()), "{name}");
        assert!(nodes.contains(&"return".to_owned()), "{name}");
    }
}

#[test]
fn a_type_has_no_body_to_explain() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let class = type_id(&fixture, project);
    let refused = fixture.call(
        "symbols.explain",
        json!({ "project": project, "symbol": class }),
    );
    assert_eq!(refused.unwrap_err(), "XPL-201");
}

#[test]
fn a_type_has_a_code_view_but_no_flow() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let class = type_id(&fixture, project);
    let flow = fixture.call(
        "symbols.explain",
        json!({ "project": project, "symbol": class, "mode": "flow" }),
    );
    assert_eq!(flow.unwrap_err(), "XPL-201");
    let code = fixture
        .call(
            "symbols.explain",
            json!({ "project": project, "symbol": class, "mode": "code" }),
        )
        .unwrap();
    assert_eq!(code["kind"], "class");
    assert!(code["lines"].as_array().unwrap().len() > 2);
}

#[test]
fn a_language_without_a_flow_description_is_not_covered() {
    let fixture = Fixture::new();
    fs::write(
        fixture.root.path().join("app/Tool.swift"),
        "func total(prices: [Int]) -> Int {\n    return prices.reduce(0, +)\n}\n",
    )
    .unwrap();
    let project = added(&fixture);
    let refused = fixture.call(
        "symbols.explain",
        json!({ "project": project, "name": "Tool.total" }),
    );
    assert_eq!(refused.unwrap_err(), "XPL-202");
}

#[test]
fn a_kotlin_function_has_a_flow_description() {
    let fixture = Fixture::new();
    fs::write(
        fixture.root.path().join("app/Tool.kt"),
        "fun total(prices: List<Int>): Int {\n    if (prices.isEmpty()) {\n        return 0\n    }\n    return prices.sum()\n}\n",
    )
    .unwrap();
    let project = added(&fixture);
    let out = fixture
        .call(
            "symbols.explain",
            json!({ "project": project, "name": "total" }),
        )
        .unwrap();
    assert_eq!(out["mode"], "flow");
    assert!(!out["flow"]["nodes"].as_array().unwrap().is_empty());
}

#[test]
fn the_code_alone_is_offered_for_a_language_without_a_flow_description() {
    let fixture = Fixture::new();
    fs::write(
        fixture.root.path().join("app/Tool.swift"),
        "func total(prices: [Int]) -> Int {\n    return prices.reduce(0, +)\n}\n",
    )
    .unwrap();
    let project = added(&fixture);
    let out = fixture
        .call(
            "symbols.explain",
            json!({ "project": project, "name": "Tool.total", "mode": "code" }),
        )
        .unwrap();
    assert_eq!(out["mode"], "code");
    assert_eq!(out["flow"]["nodes"].as_array().unwrap().len(), 0);
    assert_eq!(out["lines"].as_array().unwrap().len(), 3);
}

#[test]
fn a_symbol_must_be_named_and_the_mode_must_exist() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let none = fixture.call("symbols.explain", json!({ "project": project }));
    assert_eq!(none.unwrap_err(), "MCP-101");
    let mode = fixture.call(
        "symbols.explain",
        json!({ "project": project, "name": "Demo.Calculator.Add", "mode": "pseudo" }),
    );
    assert!(mode.is_err());
}

#[test]
fn a_caller_who_may_not_read_source_gets_no_explanation() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let input = json!({ "project": project, "name": "Demo.Calculator.Add" });
    for caller in [principal::reader(), principal::nobody()] {
        let refused = run_as(&fixture, caller, "symbols.explain", input.clone());
        assert_eq!(refused.unwrap_err(), "AUTH-401");
    }
}

#[test]
fn a_file_that_changed_since_the_scan_is_marked_stale() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let input = json!({ "project": project, "name": "Demo.Calculator.Add" });
    let fresh = fixture.call("symbols.explain", input.clone()).unwrap();
    assert_eq!(fresh["stale"], false);
    let file = fixture.root.path().join("app/Calculator.cs");
    let text = fs::read_to_string(&file).unwrap();
    fs::write(&file, text.replace("a + b", "a - b")).unwrap();
    let edited = fixture.call("symbols.explain", input.clone()).unwrap();
    assert_eq!(edited["stale"], true);
    fs::write(&file, format!("// moved down\n{text}")).unwrap();
    let moved = fixture.call("symbols.explain", input);
    assert_eq!(moved.unwrap_err(), "XPL-301");
}
