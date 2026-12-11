//! The drift report (ADR 0219), through the path the server takes.

use serde_json::{Value, json};

use crate::ui_commands::tests::Fixture;

fn drift(fixture: &Fixture, input: Value) -> Result<Value, &'static str> {
    fixture.call("stats.drift", input)
}

#[test]
fn a_scanned_project_has_a_series_per_figure_and_a_table() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    let report = drift(&fixture, json!({ "project": id })).unwrap();
    assert_eq!(report["schema"], 1);
    assert_eq!(report["grouping"], "scan");
    assert_eq!(report["scans"], 1);
    assert_eq!(report["series"].as_array().unwrap().len(), 4);
    assert_eq!(report["rows"].as_array().unwrap().len(), 4);
    assert_eq!(report["markers"], json!([]));
    assert!(report["first_at"].is_i64(), "{report}");
}

#[test]
fn the_grouping_and_the_window_are_taken_and_a_wrong_grouping_is_refused() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    let report = drift(
        &fixture,
        json!({ "project": id, "grouping": "week", "window_days": 7 }),
    )
    .unwrap();
    assert_eq!(report["grouping"], "week");
    assert!(drift(&fixture, json!({ "project": id, "grouping": "year" })).is_err());
}

#[test]
fn an_unknown_project_is_refused() {
    let fixture = Fixture::installed(None);
    assert!(drift(&fixture, json!({ "project": 999 })).is_err());
}
