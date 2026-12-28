//! `graph.possible_cycles`, the rings among the modules that only exist over references the
//! resolver is not sure about (issue 1856), through the path the server takes.

use serde_json::json;

use crate::ui_commands::tests::Fixture;

#[test]
fn a_project_without_a_scan_has_no_possible_cycle_and_an_unknown_one_is_refused() {
    let fixture = Fixture::installed(None);
    fixture.registered(7);
    let answer = fixture
        .call("graph.possible_cycles", json!({ "project": 7 }))
        .unwrap();
    assert_eq!(answer, json!({ "snapshot": null, "cycles": [] }));
    let unknown = fixture.call("graph.possible_cycles", json!({ "project": 999 }));
    assert_eq!(unknown, Err("PRJ-201"));
}

#[test]
fn a_scanned_project_without_uncertain_dependencies_lists_no_possible_cycle() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    let answer = fixture
        .call(
            "graph.possible_cycles",
            json!({ "project": id, "depth": 1 }),
        )
        .unwrap();
    assert!(answer["snapshot"].is_u64());
    assert_eq!(answer["cycles"], json!([]));
}
