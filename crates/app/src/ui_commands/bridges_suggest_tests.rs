//! The command `bridges.suggest` through the path the server takes (ADR 0126).

use std::fs;

use serde_json::json;

use super::rules_tests::with_rules;
use super::tests::Fixture;
use crate::principal;

const SPEC: &str = r#"{"openapi":"3.0.0","paths":{
  "/orders/{id}":{"get":{"operationId":"getOrder"}},
  "/orders":{"post":{"operationId":"createOrder"},"get":{}}}}"#;

fn write(fixture: &Fixture, path: &str, text: &str) {
    let full = fixture.root.path().join("app").join(path);
    fs::create_dir_all(full.parent().unwrap()).unwrap();
    fs::write(full, text).unwrap();
}

#[test]
fn every_operation_with_an_id_is_suggested_with_its_file() {
    let (fixture, id) = with_rules("");
    write(&fixture, "api/openapi.json", SPEC);
    write(&fixture, "node_modules/x/openapi.json", SPEC);
    write(&fixture, "package.json", "{\"name\":\"x\"}");
    let answer = fixture
        .call("bridges.suggest", json!({ "project": id }))
        .unwrap();
    assert_eq!(answer["files"].as_array().unwrap().len(), 1, "{answer}");
    assert_eq!(answer["files"][0]["path"], "api/openapi.json");
    assert_eq!(answer["files"][0]["skipped"], 1);
    let rules = answer["suggestions"].as_array().unwrap();
    assert_eq!(rules.len(), 2);
    assert_eq!(rules[0]["contract"], "POST /orders");
    assert_eq!(rules[0]["source"], "api/openapi.json");
    assert_eq!(rules[0]["kind"], "route");
    assert_eq!(answer["truncated"], false);
}

#[test]
fn a_rule_with_the_name_of_a_draft_is_not_suggested_again() {
    let (fixture, id) = with_rules("");
    write(&fixture, "openapi.json", SPEC);
    let first = fixture
        .call("bridges.suggest", json!({ "project": id }))
        .unwrap();
    let kept = json!([first["suggestions"][0]
        .as_object()
        .map(|rule| {
            let mut copy = rule.clone();
            copy.remove("source");
            copy
        })
        .unwrap()]);
    fixture
        .call("bridges.set", json!({ "project": id, "rules": kept }))
        .unwrap();
    let again = fixture
        .call("bridges.suggest", json!({ "project": id }))
        .unwrap();
    assert_eq!(again["suggestions"].as_array().unwrap().len(), 1);
    assert_eq!(again["already"], 1);
}

#[test]
fn a_git_project_and_a_caller_without_the_right_are_refused() {
    let fixture = Fixture::installed(None);
    fixture.registered_git(7);
    assert_eq!(
        fixture.call("bridges.suggest", json!({ "project": 7 })),
        Err("PRJ-101")
    );
    assert_eq!(
        fixture.call_as(
            principal::nobody(),
            "bridges.suggest",
            json!({ "project": 7 })
        ),
        Err("AUTH-401")
    );
}

#[test]
fn the_search_keeps_to_its_limits() {
    let (fixture, id) = with_rules("");
    write(&fixture, "a/b/c/d/e/f/openapi.json", SPEC);
    write(&fixture, "a/b/c/d/e/f/g/openapi.json", SPEC);
    let deep = fixture
        .call("bridges.suggest", json!({ "project": id }))
        .unwrap();
    let paths: Vec<_> = deep["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|file| file["path"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(
        paths,
        ["a/b/c/d/e/f/openapi.json"],
        "six folders deep is the limit"
    );
    let big = format!(
        "{{\"openapi\":\"3\",\"paths\":{{}},\"pad\":\"{}\"}}",
        "x".repeat(9 * 1024 * 1024)
    );
    write(&fixture, "big/openapi.json", &big);
    for number in 0..25 {
        write(&fixture, &format!("many/openapi{number:02}.json"), SPEC);
    }
    let many = fixture
        .call("bridges.suggest", json!({ "project": id }))
        .unwrap();
    let files = many["files"].as_array().unwrap();
    assert_eq!(files.len(), 20, "at most 20 files per kind");
    assert_eq!(many["search_cut"], true, "the cut is reported");
    assert!(files.iter().all(|file| file["path"] != "big/openapi.json"));
}

#[test]
fn more_drafts_than_one_call_takes_are_cut_and_say_so() {
    let (fixture, id) = with_rules("");
    let operations: Vec<String> = (0..501)
        .map(|number| format!("\"/p{number}\":{{\"get\":{{\"operationId\":\"op{number}\"}}}}"))
        .collect();
    let spec = format!(
        "{{\"openapi\":\"3\",\"paths\":{{{}}}}}",
        operations.join(",")
    );
    write(&fixture, "openapi.json", &spec);
    let answer = fixture
        .call("bridges.suggest", json!({ "project": id }))
        .unwrap();
    assert_eq!(answer["suggestions"].as_array().unwrap().len(), 500);
    assert_eq!(answer["truncated"], true);
}

#[test]
fn a_proto_file_gives_one_draft_per_call() {
    let (fixture, id) = with_rules("");
    write(
        &fixture,
        "proto/orders.proto",
        "service Orders { rpc GetOrder (A) returns (B); rpc Watch (A) returns (stream B); }",
    );
    let answer = fixture
        .call("bridges.suggest", json!({ "project": id }))
        .unwrap();
    assert_eq!(answer["files"][0]["path"], "proto/orders.proto");
    assert_eq!(answer["files"][0]["operations"], 2);
    let rules = answer["suggestions"].as_array().unwrap();
    assert_eq!(rules[0]["contract"], "Orders/GetOrder");
    assert_eq!(rules[0]["kind"], "name");
    assert_eq!(rules[0]["source"], "proto/orders.proto");
}

#[test]
fn proto_and_openapi_files_have_a_limit_each_and_empty_protos_are_not_listed() {
    let (fixture, id) = with_rules("");
    for number in 0..25 {
        write(&fixture, &format!("a/openapi{number:02}.json"), SPEC);
    }
    write(
        &fixture,
        "z/orders.proto",
        "service Orders { rpc Get (A) returns (B); }",
    );
    write(&fixture, "z/types.proto", "message A {}");
    let answer = fixture
        .call("bridges.suggest", json!({ "project": id }))
        .unwrap();
    let paths: Vec<_> = answer["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|file| file["path"].as_str().unwrap().to_owned())
        .collect();
    assert!(
        paths.contains(&"z/orders.proto".to_owned()),
        "not crowded out"
    );
    assert!(
        !paths.contains(&"z/types.proto".to_owned()),
        "no service, not listed"
    );
    assert_eq!(answer["search_cut"], true);
}

#[test]
fn route_attributes_in_code_give_drafts_and_excluded_folders_are_not_entered() {
    let (fixture, id) = with_rules("");
    write(
        &fixture,
        "src/Orders.cs",
        "[HttpGet(\"/orders\")]\npublic int List() { }",
    );
    write(
        &fixture,
        "bin/Debug/Built.cs",
        "[HttpGet(\"/built\")]\npublic int Built() { }",
    );
    write(
        &fixture,
        "node_modules/Hidden.cs",
        "[HttpGet(\"/hidden\")]\npublic int Hidden() { }",
    );
    let answer = fixture
        .call("bridges.suggest", json!({ "project": id }))
        .unwrap();
    let rules = answer["suggestions"].as_array().unwrap();
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0]["name"], "attr-get-orders");
    assert_eq!(rules[0]["source"], "src/Orders.cs");
    assert_eq!(rules[0]["provider"]["language"], "csharp");
    assert_eq!(answer["search_cut"], false);
}

#[test]
fn the_search_for_source_files_keeps_to_its_limits() {
    let (fixture, id) = with_rules("");
    let big = format!(
        "[HttpGet(\"/big\")]\npublic int Big() {{ }}\n// {}",
        "x".repeat(600 * 1024)
    );
    write(&fixture, "big/Big.cs", &big);
    for number in 0..201 {
        write(
            &fixture,
            &format!("many/C{number:03}.cs"),
            &format!("[HttpGet(\"/r{number}\")]\npublic int H{number}() {{ }}"),
        );
    }
    let answer = fixture
        .call("bridges.suggest", json!({ "project": id }))
        .unwrap();
    let files = answer["files"].as_array().unwrap();
    assert!(
        files.len() <= 200 && files.len() >= 190,
        "at most 200 source files are read"
    );
    assert!(files.iter().all(|file| file["path"] != "big/Big.cs"));
    assert_eq!(answer["search_cut"], true);
}

#[test]
fn a_yaml_openapi_file_gives_drafts_like_a_json_one() {
    let (fixture, id) = with_rules("");
    write(
        &fixture,
        "api/openapi.yaml",
        "openapi: 3.0.0\npaths:\n  /orders/{id}:\n    get:\n      operationId: getOrder\n",
    );
    let answer = fixture
        .call("bridges.suggest", json!({ "project": id }))
        .unwrap();
    assert_eq!(answer["files"][0]["path"], "api/openapi.yaml");
    let rules = answer["suggestions"].as_array().unwrap();
    assert_eq!(rules[0]["name"], "openapi-getOrder");
    assert_eq!(rules[0]["contract"], "GET /orders/{id}");
}

#[test]
fn files_that_are_too_big_or_too_deep_are_counted_as_left_out() {
    let (fixture, id) = with_rules("");
    let big = format!(
        "{{\"openapi\":\"3\",\"paths\":{{}},\"pad\":\"{}\"}}",
        "x".repeat(9 * 1024 * 1024)
    );
    write(&fixture, "big/openapi.json", &big);
    let deep = format!("openapi: 3\nx: {}{}\n", "[".repeat(70), "]".repeat(70));
    write(&fixture, "deep/openapi.yaml", &deep);
    write(&fixture, "api/openapi.json", SPEC);
    let answer = fixture
        .call("bridges.suggest", json!({ "project": id }))
        .unwrap();
    assert_eq!(answer["left_out"], 2, "{answer}");
    assert_eq!(answer["suggestions"].as_array().unwrap().len(), 2);
}

#[test]
fn a_source_file_that_is_not_utf8_is_still_read() {
    let (fixture, id) = with_rules("");
    let mut text = b"// caf\xe9\n[HttpGet(\"/orders\")]\npublic int List() { }".to_vec();
    text.push(b'\n');
    let full = fixture.root.path().join("app/Old.cs");
    fs::write(full, text).unwrap();
    let answer = fixture
        .call("bridges.suggest", json!({ "project": id }))
        .unwrap();
    assert_eq!(answer["suggestions"][0]["name"], "attr-get-orders");
}

#[test]
fn files_without_a_route_attribute_do_not_use_up_the_limit_of_source_files() {
    let (fixture, id) = with_rules("");
    for number in 0..250 {
        write(
            &fixture,
            &format!("a/Plain{number:03}.cs"),
            "public class X { }",
        );
    }
    write(
        &fixture,
        "z/Orders.cs",
        "[HttpGet(\"/orders\")]\npublic int List() { }",
    );
    let answer = fixture
        .call("bridges.suggest", json!({ "project": id }))
        .unwrap();
    assert_eq!(answer["suggestions"][0]["name"], "attr-get-orders");
    assert_eq!(answer["search_cut"], false);
}
