//! The hotspots from the Git history (ADR 0263, package 4a), through the path the server takes.

use serde_json::json;

use crate::ui_commands::tests::Fixture;

#[test]
fn the_hotspots_are_off_while_the_history_is_off() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    let answer = fixture
        .call("git_history.hotspots", json!({ "project": id }))
        .unwrap();
    assert_eq!(answer["enabled"], false);
    assert_eq!(answer["files"], json!([]));
    assert_eq!(answer["months"], 3);
}

#[test]
fn the_months_are_cut_to_the_limits_and_an_unknown_project_is_refused() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    let long = fixture
        .call(
            "git_history.hotspots",
            json!({ "project": id, "months": 9999 }),
        )
        .unwrap();
    assert_eq!(long["months"], 60);
    let unknown = fixture.call("git_history.hotspots", json!({ "project": 999 }));
    assert_eq!(unknown, Err("PRJ-201"));
}
