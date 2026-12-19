//! The commands that change the bridge rules, through the path the server takes (ADR 0126).

use std::fs;

use serde_json::{Value, json};

use super::rules_tests::with_rules;
use super::tests::Fixture;
use crate::principal;

const OLD: &str = "# mine\n[keys]\nmax_files = 100\n";

fn rule(name: &str, provider: &str, consumer: &str) -> Value {
    json!({
        "name": name, "kind": "name", "contract": "shop asks calculator",
        "provider": { "symbols": [provider] },
        "consumer": { "symbols": [consumer] }
    })
}

fn good() -> Value {
    rule("totals", "Demo.Calculator.Add", "Demo.Shop.Total")
}

fn edit(id: u64, rules: &Value) -> Value {
    json!({ "project": id, "rules": rules })
}

fn file(fixture: &Fixture) -> std::path::PathBuf {
    fixture.root.path().join("app").join(".codeskimr.toml")
}

#[test]
fn set_writes_the_rules_keeps_the_rest_and_shows_the_links() {
    let (fixture, id) = with_rules(OLD);
    let saved = fixture
        .call("bridges.set", edit(id, &json!([good()])))
        .unwrap();
    assert_eq!(saved["rules"], 1);
    let text = fs::read_to_string(file(&fixture)).unwrap();
    assert!(
        text.starts_with("# mine\n[keys]\nmax_files = 100"),
        "{text}"
    );
    let shown = fixture
        .call("bridges.show", json!({ "project": id }))
        .unwrap();
    assert_eq!(shown["rules"][0]["links"], 1);
    assert!(
        shown["file_version"]
            .as_str()
            .is_some_and(|v| !v.is_empty())
    );
}

#[test]
fn a_preview_shows_the_links_without_writing() {
    let (fixture, id) = with_rules(OLD);
    let shown = fixture
        .call("bridges.preview", edit(id, &json!([good()])))
        .unwrap();
    assert_eq!(shown["scanned"], true);
    assert_eq!(shown["rules"][0]["links"], 1);
    assert_eq!(fs::read_to_string(file(&fixture)).unwrap(), OLD);
}

#[test]
fn a_rule_that_is_too_wide_is_judged_in_the_preview() {
    let (fixture, id) = with_rules(OLD);
    let wide = rule("wide", "*", "*");
    let mut input = edit(id, &json!([wide]));
    input["max_links"] = json!(3);
    let shown = fixture.call("bridges.preview", input).unwrap();
    assert_eq!(shown["rules"][0]["code"], "CFG-107");
}

#[test]
fn invalid_rules_fail_with_their_code_and_leave_the_file_alone() {
    let (fixture, id) = with_rules(OLD);
    let twin = json!([good(), good()]);
    assert_eq!(fixture.call("bridges.set", edit(id, &twin)), Err("CFG-101"));
    let open = json!([{ "name": "x", "kind": "key", "contract": "k",
        "provider": {}, "consumer": { "symbols": ["a"] } }]);
    assert_eq!(fixture.call("bridges.set", edit(id, &open)), Err("CFG-101"));
    assert_eq!(fs::read_to_string(file(&fixture)).unwrap(), OLD);
}

#[test]
fn a_file_changed_since_it_was_shown_is_not_overwritten() {
    let (fixture, id) = with_rules(OLD);
    let shown = fixture
        .call("bridges.show", json!({ "project": id }))
        .unwrap();
    let changed = format!("{OLD}# added by hand\n");
    fs::write(file(&fixture), &changed).unwrap();
    let mut input = edit(id, &json!([good()]));
    input["file_version"] = shown["file_version"].clone();
    assert_eq!(fixture.call("bridges.set", input), Err("CFG-106"));
    assert_eq!(fs::read_to_string(file(&fixture)).unwrap(), changed);
}

#[test]
fn the_rules_are_removed_again_with_an_empty_list() {
    let (fixture, id) = with_rules(OLD);
    fixture
        .call("bridges.set", edit(id, &json!([good()])))
        .unwrap();
    fixture.call("bridges.set", edit(id, &json!([]))).unwrap();
    let text = fs::read_to_string(file(&fixture)).unwrap();
    assert!(!text.contains("bridges"), "{text}");
}

#[test]
fn a_reader_may_preview_but_not_write() {
    let (fixture, id) = with_rules(OLD);
    let input = edit(id, &json!([good()]));
    assert_eq!(
        fixture.call_as(principal::reader(), "bridges.set", input.clone()),
        Err("AUTH-401")
    );
    assert_eq!(fs::read_to_string(file(&fixture)).unwrap(), OLD);
    let shown = fixture
        .call_as(principal::reader(), "bridges.preview", input)
        .unwrap();
    assert_eq!(shown["rules"][0]["links"], 1);
}

#[test]
fn a_git_project_writes_its_local_project_file() {
    let fixture = Fixture::installed(None);
    fixture.registered_git(7);
    let input = edit(7, &json!([good()]));
    fixture.call("bridges.set", input).unwrap();
    let local = fixture
        .locations
        .data_dir
        .join("project-files/7/.codeskimr.toml");
    assert!(fs::read_to_string(local).unwrap().contains("bridges"));
}

#[test]
fn too_many_rules_in_one_call_are_refused() {
    let (fixture, id) = with_rules(OLD);
    let many: Vec<Value> = (0..501)
        .map(|n| rule(&format!("r{n}"), "Demo.Calculator.Add", "Demo.Shop.Total"))
        .collect();
    assert_eq!(
        fixture.call("bridges.set", edit(id, &json!(many))),
        Err("CFG-101")
    );
    assert_eq!(fs::read_to_string(file(&fixture)).unwrap(), OLD);
}

#[test]
fn max_links_is_written_and_read_back() {
    let (fixture, id) = with_rules(OLD);
    let mut input = edit(id, &json!([good()]));
    input["max_links"] = json!(7);
    fixture.call("bridges.set", input).unwrap();
    let shown = fixture
        .call("bridges.show", json!({ "project": id }))
        .unwrap();
    assert_eq!(shown["max_links"], 7);
    assert_eq!(shown["rules"][0]["links"], 1);
}
