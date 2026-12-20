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
    assert_eq!(files[0]["test"], false, "{answer}");
    // The problems say where the parser lost the thread (it recovers as it can), counted from one, with the line of the file.
    let problem = &files[0]["problems"][0];
    assert!(problem["line"].as_u64().unwrap() >= 1, "{answer}");
    assert!(problem["column"].as_u64().unwrap() >= 1, "{answer}");
    assert!(
        ["unexpected", "missing"].contains(&problem["kind"].as_str().unwrap()),
        "{answer}"
    );
    assert!(!problem["snippet"].as_str().unwrap().is_empty(), "{answer}");
    // The id is the one the explorer opens the symbol by.
    let symbol = fixture
        .call(
            "explorer.symbol",
            json!({ "project": id, "symbol": files[0]["symbol"]["id"] }),
        )
        .unwrap();
    assert_eq!(
        symbol["qualified_name"], files[0]["symbol"]["name"],
        "{symbol}"
    );
}

#[test]
fn a_broken_file_in_a_test_folder_is_marked_as_test() {
    let fixture = Fixture::installed(None);
    let tests = fixture.root.path().join("app/tests");
    fs::create_dir_all(&tests).unwrap();
    fs::write(tests.join("Broken.cs"), BROKEN).unwrap();
    fs::write(fixture.root.path().join("app/Other.cs"), BROKEN).unwrap();
    let id = project(&fixture);
    let answer = fixture
        .call("scans.syntax_errors", json!({ "project": id }))
        .unwrap();
    let marks: Vec<(String, bool)> = answer["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|file| {
            (
                file["path"].as_str().unwrap().to_owned(),
                file["test"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        marks,
        [
            ("Other.cs".to_owned(), false),
            ("tests/Broken.cs".to_owned(), true)
        ],
        "{answer}"
    );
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

#[test]
fn a_project_without_doubtful_places_lists_none_and_an_unknown_one_is_refused() {
    // `scans.ambiguous_places` shares the scan tab with the syntax notice.
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    let answer = fixture
        .call("scans.ambiguous_places", json!({ "project": id }))
        .unwrap();
    assert_eq!(answer["total"], 0, "{answer}");
    assert_eq!(answer["places"].as_array().unwrap().len(), 0, "{answer}");
    let refused = fixture.call("scans.ambiguous_places", json!({ "project": 9999 }));
    assert!(refused.is_err());
}
