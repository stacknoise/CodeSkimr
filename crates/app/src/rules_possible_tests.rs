//! `rules.possible`, the list of possible violations under the rules (issue 1889), through the path
//! the server takes.

use serde_json::json;

use crate::ui_commands::tests::Fixture;

#[test]
fn a_project_without_a_scan_has_nothing_to_judge_and_an_unknown_one_is_refused() {
    let fixture = Fixture::installed(None);
    fixture.registered(7);
    let answer = fixture
        .call("rules.possible", json!({ "project": 7 }))
        .unwrap();
    assert_eq!(answer, json!({ "scanned": false, "violations": [] }));
    let unknown = fixture.call("rules.possible", json!({ "project": 999 }));
    assert_eq!(unknown, Err("PRJ-201"));
}

#[test]
fn a_scanned_project_without_forbidden_references_lists_no_possible_violation() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    let answer = fixture
        .call("rules.possible", json!({ "project": id }))
        .unwrap();
    assert_eq!(answer["scanned"], true);
    assert_eq!(answer["violations"], json!([]));
}
