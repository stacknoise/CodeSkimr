//! `scans.syntax_errors` through the path the server takes: the files that the parser read with
//! syntax errors, each with its first symbol.

use std::fs;

use serde_json::json;

use super::stats_tests::project;
use super::tests::Fixture;

const BROKEN: &str = "namespace Demo;\n\npublic class Broken\n{\n    public void Run( {\n}\n";

#[test]
fn a_broken_file_is_listed_with_its_first_symbol_and_a_clean_one_is_not() {
    let fixture = Fixture::installed(None);
    fs::write(fixture.root.path().join("app/Broken.cs"), BROKEN).unwrap();
    let id = project(&fixture);
    let answer = fixture
        .call("scans.syntax_errors", json!({ "project": id }))
        .unwrap();
    let files = answer["files"].as_array().unwrap();
    assert_eq!(files.len(), 1, "{answer}");
    assert_eq!(files[0]["path"], "Broken.cs");
    assert_eq!(files[0]["language"], "csharp");
    assert!(files[0]["loc"].as_u64().unwrap() > 0, "{answer}");
    // The parser recovers from the error as it can, so the symbol it finds first is not fixed.
    assert!(
        files[0]["symbol"]["name"]
            .as_str()
            .unwrap()
            .starts_with("Demo."),
        "{answer}"
    );
    assert!(files[0]["symbol"]["kind"].is_string(), "{answer}");
}

#[test]
fn a_project_without_broken_files_and_an_unknown_project_are_answered_plainly() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    let none = fixture
        .call("scans.syntax_errors", json!({ "project": id }))
        .unwrap();
    assert_eq!(none["files"].as_array().unwrap().len(), 0, "{none}");
    let unknown = fixture.call("scans.syntax_errors", json!({ "project": 9999 }));
    assert_eq!(unknown, Err("PRJ-201"));
}
