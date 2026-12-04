//! The entries of the held state of the rules through the path the server takes (ADR 0176).

use std::fs;

use serde_json::{Value, json};

use super::rules_tests::with_rules;
use super::tests::Fixture;
use crate::principal;

const FORBID: &str = "[[rules.forbid]]\nfrom = \"Demo.Shop\"\nto = \"Demo.Calculator\"\n\n[[rules.forbid]]\nfrom = \"Demo.Calculator\"\nto = \"Demo.Shop\"\n";

fn entries(fixture: &Fixture, id: u64) -> Value {
    fixture
        .call("rules.baseline_entries", json!({ "project": id }))
        .unwrap()
}

#[test]
fn the_held_violations_are_listed_and_a_gone_one_is_done() {
    let (fixture, id) = with_rules(FORBID);
    assert_eq!(entries(&fixture, id)["entries"], json!([]));
    fixture
        .call("rules.hold", json!({ "project": id }))
        .unwrap();
    let held = entries(&fixture, id);
    assert_eq!(held["scanned"], true);
    assert_eq!(held["entries"].as_array().unwrap().len(), 2, "{held}");
    assert!(
        held["entries"]
            .as_array()
            .unwrap()
            .iter()
            .all(|e| e["done"] == false)
    );
    let app = fixture.root.path().join("app");
    let mut file = fs::read_to_string(app.join(".codeskimr-baseline.toml")).unwrap();
    file.push_str("\n[[entries]]\nrule = \"forbid:Demo.Shop>Demo.Calculator\"\nfrom = \"Demo.Shop.Gone\"\nto = \"Demo.Calculator.Add\"\n");
    fs::write(app.join(".codeskimr-baseline.toml"), file).unwrap();
    let after = entries(&fixture, id);
    let gone: Vec<_> = after["entries"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["done"] == true)
        .collect();
    assert_eq!(gone.len(), 1, "{after}");
    assert_eq!(gone[0]["from"], "Demo.Shop.Gone");
}

#[test]
fn a_removed_entry_is_a_new_violation_again_and_none_is_added() {
    let (fixture, id) = with_rules(FORBID);
    fixture
        .call("rules.hold", json!({ "project": id }))
        .unwrap();
    let first = entries(&fixture, id)["entries"][0].clone();
    let edited = fixture
        .call(
            "rules.baseline_edit",
            json!({ "project": id, "remove": [
                { "rule": first["rule"], "from": first["from"], "to": first["to"] },
                { "rule": "nope", "from": "a", "to": "b" }
            ] }),
        )
        .unwrap();
    assert_eq!(edited["removed"], 1);
    assert_eq!(edited["entries"], 1);
    let shown = fixture
        .call("rules.show", json!({ "project": id }))
        .unwrap();
    assert_eq!(shown["new"], 1, "{shown}");
}

#[test]
fn editing_needs_the_right_to_manage_and_a_held_state() {
    let (fixture, id) = with_rules(FORBID);
    let none = json!({ "project": id, "remove": [] });
    assert!(fixture.call("rules.baseline_edit", none.clone()).is_err());
    fixture
        .call("rules.hold", json!({ "project": id }))
        .unwrap();
    let refused = fixture.call_as(principal::reader(), "rules.baseline_edit", none);
    assert!(refused.is_err());
}

#[test]
fn an_edit_of_the_held_state_waits_for_the_lock_of_the_project_files() {
    let (fixture, id) = with_rules(FORBID);
    fixture
        .call("rules.hold", json!({ "project": id }))
        .unwrap();
    let file = fixture
        .root
        .path()
        .join("app")
        .join(".codeskimr-baseline.toml");
    let before = fs::read_to_string(&file).unwrap();
    let first = entries(&fixture, id)["entries"][0].clone();
    let named = json!({ "rule": first["rule"], "from": first["from"], "to": first["to"] });
    let held = crate::project_file::lock_project_files();
    std::thread::scope(|scope| {
        let edit = scope.spawn(|| {
            fixture
                .call(
                    "rules.baseline_edit",
                    json!({ "project": id, "remove": [named] }),
                )
                .unwrap()
        });
        std::thread::sleep(std::time::Duration::from_millis(300));
        assert!(!edit.is_finished());
        assert_eq!(fs::read_to_string(&file).unwrap(), before);
        drop(held);
        edit.join().unwrap();
    });
    assert_ne!(fs::read_to_string(&file).unwrap(), before);
}
