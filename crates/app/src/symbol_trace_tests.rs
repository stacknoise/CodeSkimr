//! The mapping of a stack trace (ADR 0311), through the path the server takes.

use codeskimr_domain::MAX_TRACE_BYTES;
use serde_json::json;

use codeskimr_screens::symbol_trace::TraceInput;

use crate::ui_commands::tests::{Fixture, added};

const TRACE: &str = "System.Exception: boom\n   at Demo.Calculator.Add(Int32 a, Int32 b) in /build/app/Calculator.cs:line 5\n   at System.Linq.Enumerable.First[T](IEnumerable`1 source)\n";

#[test]
fn a_trace_is_mapped_onto_the_newest_snapshot() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let shown = fixture
        .call(
            "symbols.trace",
            json!({ "project": project, "text": TRACE }),
        )
        .unwrap();
    assert_eq!(shown["language"], "csharp");
    assert_eq!(shown["frames"][0]["status"], "sure");
    assert_eq!(shown["frames"][0]["symbol"]["name"], "Demo.Calculator.Add");
    assert_eq!(shown["frames"][1]["status"], "outside");
    assert_eq!(shown["frames"][1]["name"], "System.Linq.Enumerable.First");
}

#[test]
fn text_that_is_no_trace_and_a_language_that_does_not_exist_are_refused() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let no_trace = fixture
        .call(
            "symbols.trace",
            json!({ "project": project, "text": "hello world" }),
        )
        .unwrap_err();
    assert_eq!(no_trace, "TRC-101");
    let wrong = fixture
        .call(
            "symbols.trace",
            json!({ "project": project, "text": TRACE, "language": "go" }),
        )
        .unwrap_err();
    assert_eq!(wrong, "MCP-101");
}

#[test]
fn a_snapshot_that_is_none_of_the_project_is_refused() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let refused = fixture
        .call(
            "symbols.trace",
            json!({ "project": project, "snapshot": 987_654_321_u64, "text": TRACE }),
        )
        .unwrap_err();
    assert_eq!(refused, "MCP-101");
}

#[test]
fn an_unknown_project_is_refused() {
    let fixture = Fixture::new();
    let refused = fixture
        .call(
            "symbols.trace",
            json!({ "project": 987_654_u64, "text": TRACE }),
        )
        .unwrap_err();
    assert_eq!(refused, "PRJ-201");
}

#[test]
fn a_text_over_the_limit_is_cut_and_says_so() {
    let fixture = Fixture::new();
    let project = added(&fixture);
    let filler = "x".repeat(MAX_TRACE_BYTES);
    let text = format!("{TRACE}{filler}\n   at Demo.Calculator.Add(Int32 a, Int32 b)\n");
    let shown = fixture
        .call("symbols.trace", json!({ "project": project, "text": text }))
        .unwrap();
    assert_eq!(shown["cut"], true);
    assert_eq!(shown["frames"][0]["status"], "sure");
}

#[test]
fn the_debug_output_of_the_input_holds_nothing_of_the_text() {
    let input = TraceInput {
        project: 1,
        snapshot: None,
        text: "   at Marker.Secret.Run()".to_owned(),
        language: Some("csharp".to_owned()),
    };
    let printed = format!("{input:?}").to_lowercase();
    assert!(!printed.contains("marker"));
    assert!(!printed.contains("secret"));
}
