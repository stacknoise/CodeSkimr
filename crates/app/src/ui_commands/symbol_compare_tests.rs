//! The comparison of two symbols and places side by side (ADR 0154), through the path the server
//! takes.

use std::fs;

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
    assert_ne!(rows.len(), 0);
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

/// A secret that must not leave a file the scan does not read.
const CANARY: &str = "canary-secret-7f3a91";

/// The place of lines `first` to `last` of `path`.
fn place(path: &str, first: u32, last: u32) -> Value {
    json!({ "path": path, "first_line": first, "last_line": last })
}

/// Waits until the project list shows a finished scan.
fn wait_for_scan(fixture: &Fixture) {
    for _ in 0..200 {
        let rows = fixture.call("projects.list", Value::Null).unwrap();
        if rows[0]["scan"] != Value::Null {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    panic!("the scan did not finish");
}

#[test]
fn a_place_in_a_file_the_scan_does_not_read_is_refused_and_leaks_nothing() {
    let fixture = Fixture::new();
    let app = fixture.root.path().join("app");
    for hidden in [".git/config", ".env", "node_modules/pkg/Secret.cs"] {
        let file = app.join(hidden);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, format!("// {CANARY}\nclass Hidden {{}}\n")).unwrap();
    }
    let project = added(&fixture);
    wait_for_scan(&fixture);
    // A file that appears after the scan is no file of the scan either.
    fs::write(
        app.join("Later.cs"),
        format!("// {CANARY}\nclass Later {{}}\n"),
    )
    .unwrap();
    for hidden in [
        ".git/config",
        ".env",
        "node_modules/pkg/Secret.cs",
        "Later.cs",
    ] {
        let refused = fixture.call(
            "symbols.compare",
            json!({ "project": project, "left": place(hidden, 1, 2),
                "right": place("Calculator.cs", 3, 4) }),
        );
        assert_eq!(refused.unwrap_err(), "SRC-201", "{hidden}");
    }
    let control = fixture.call(
        "symbols.compare",
        json!({ "project": project, "left": place("Calculator.cs", 3, 4),
            "right": place("Calculator.cs", 3, 5) }),
    );
    assert!(!control.unwrap().to_string().contains(CANARY));
}

#[test]
fn a_symbol_can_be_named_by_its_qualified_name() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let add = member_id(&fixture, project, "Add");
    let by_name = fixture
        .call(
            "symbols.compare",
            json!({ "project": project, "left": { "name": "Demo.Calculator" },
                "right": { "symbol": add } }),
        )
        .unwrap();
    assert_eq!(by_name["left"]["name"], "Demo.Calculator");
    let unknown = fixture.call(
        "symbols.compare",
        json!({ "project": project, "left": { "name": "Demo.Nothing" },
            "right": { "symbol": add } }),
    );
    assert_eq!(unknown.unwrap_err(), "MCP-202");
}

#[test]
fn a_side_longer_than_the_limit_is_shown_without_rows() {
    let fixture = Fixture::installed_with(None, Some("[compare]\nmax_lines = 2\n"));
    let project = added(&fixture);
    let shown = fixture
        .call(
            "symbols.compare",
            json!({ "project": project, "left": place("Calculator.cs", 3, 6),
                "right": place("Calculator.cs", 3, 4) }),
        )
        .unwrap();
    assert_eq!(shown["rows_skipped"], true);
    assert_eq!(shown["rows"], json!([]));
    assert_ne!(shown["left"]["lines"].as_array().unwrap().len(), 0);
}

#[test]
fn white_space_counts_only_when_the_input_says_so() {
    let fixture = Fixture::new();
    let app = fixture.root.path().join("app");
    fs::write(app.join("Twin.cs"), "namespace Demo;\n\npublic class Twin\n{\n        public int Add(int a, int b) { return a + b; }\n}\n").unwrap();
    let project = added(&fixture);
    let ask = |ignore: bool| {
        fixture
            .call(
                "symbols.compare",
                json!({ "project": project, "ignore_whitespace": ignore,
                    "left": place("Calculator.cs", 5, 5), "right": place("Twin.cs", 5, 5) }),
            )
            .unwrap()
    };
    assert_eq!(ask(false)["changed"], 1);
    assert_eq!(ask(true)["changed"], 0);
}

#[test]
fn a_git_source_has_no_folder_to_read_so_it_has_no_code_to_compare() {
    let fixture = Fixture::new();
    fixture.registered_git(7);
    let refused = fixture.call(
        "symbols.compare",
        json!({ "project": 7, "left": place("a.cs", 1, 2), "right": place("b.cs", 1, 2) }),
    );
    assert_eq!(refused.unwrap_err(), "CMP-402");
}
