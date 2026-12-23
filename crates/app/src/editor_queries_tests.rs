//! The four read commands of the editor over a really scanned project (ADR 0261, decision 2), and
//! the recorded answers in `docs/editor/contract/` that the shells of both editors test against.
//!
//! The contract files are the answers of the commands for one small project, with the values that
//! change from run to run (the folder, the time of the scan) replaced by fixed ones. A test makes the
//! answers again and compares them with the files; run with `CODESKIMR_UPDATE_CONTRACT=1` to write
//! them anew after a change of the contract (the schema number then goes up).

use std::fs;
use std::num::NonZeroU32;
use std::path::PathBuf;

use codeskimr_application::ports::ProjectRepository;
use codeskimr_domain::{Layer, LayerName, ProjectId, QualifiedName};
use codeskimr_storage::SqliteStore;
use serde_json::{Value, json};

use crate::ui_commands::tests::Fixture;

/// The folder with the recorded answers.
fn contract_folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/editor/contract")
}

const CALLS: &str = "namespace Demo;\n\npublic class Program\n{\n    public int Run()\n    {\n        var calculator = new Calculator();\n        return calculator.Add(2, 3);\n    }\n}\n";
const MAGIC: &str = "namespace Demo;\n\npublic class Magic\n{\n    public int Price(int net)\n    {\n        return net * 1234 + 5678 + 9012 + 3456;\n    }\n}\n";

/// The demo project with two more files, scanned, with a layer for the namespace `Demo`.
fn scanned() -> (Fixture, u64) {
    let fixture = Fixture::new();
    let folder = fixture.root.path().join("app");
    fs::write(folder.join("Program.cs"), CALLS).unwrap();
    fs::write(folder.join("Magic.cs"), MAGIC).unwrap();
    let project = fixture.scanned();
    let store = SqliteStore::open(&fixture.locations.database(), NonZeroU32::MIN).unwrap();
    let mut stored = store.project(ProjectId::new(project)).unwrap();
    stored.layers = vec![Layer {
        may_use: None,
        name: LayerName::new("domain").unwrap(),
        namespaces: vec![QualifiedName::new("Demo").unwrap()],
        level: None,
    }];
    store.save_project(&stored).unwrap();
    (fixture, project)
}

/// The answer of a command of the editor.
fn answer(fixture: &Fixture, id: &str, input: Value) -> Value {
    fixture.call(id, input).unwrap()
}

/// The answer with what differs from run to run replaced by fixed values.
fn fixed(mut answer: Value, fixture: &Fixture) -> Value {
    let folder = fixture.folder();
    let mut text = answer
        .to_string()
        .replace(&folder.replace('\\', "\\\\"), "<folder>");
    text = text.replace(&folder, "<folder>");
    answer = serde_json::from_str(&text).unwrap();
    let mut stack = vec![&mut answer];
    while let Some(node) = stack.pop() {
        match node {
            Value::Object(map) => {
                for (member, fixed) in [("scanned_at", 1_700_000_000), ("snapshot", 1)] {
                    if let Some(number) = map.get_mut(member).filter(|number| number.is_number()) {
                        *number = json!(fixed);
                    }
                }
                stack.extend(map.values_mut());
            }
            Value::Array(items) => stack.extend(items.iter_mut()),
            _ => {}
        }
    }
    answer
}

/// Compares the answer with the recorded one `name`, or writes it if asked to.
fn recorded(name: &str, request: &Value, response: &Value) {
    let path = contract_folder().join(format!("{name}.json"));
    let now = json!({ "request": request, "response": response });
    let text = format!("{}\n", serde_json::to_string_pretty(&now).unwrap());
    if std::env::var_os("CODESKIMR_UPDATE_CONTRACT").is_some() {
        fs::write(&path, text).unwrap();
        return;
    }
    let before = fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("{name} is missing; run with CODESKIMR_UPDATE_CONTRACT=1"));
    let before: Value = serde_json::from_str(&before).unwrap();
    assert_eq!(before, now, "{name}.json is out of date");
}

#[test]
fn the_projects_name_the_folder_and_the_scan() {
    let (fixture, project) = scanned();
    let projects = answer(&fixture, "editor.projects", Value::Null);
    let listed = &projects["projects"][0];
    assert_eq!(listed["id"], project);
    assert_eq!(
        (listed["kind"].clone(), listed["remote"].clone()),
        (json!("folder"), Value::Null)
    );
    assert_eq!(listed["folder"], json!(fixture.folder()));
    assert_eq!(
        (projects["schema"].clone(), projects["preliminary"].clone()),
        (json!(1), json!(false))
    );
    assert!(listed["scanned_at"].is_i64());
    // The folder is the very value that the list of the app gives.
    let list = answer(&fixture, "projects.list", Value::Null);
    assert_eq!(list[0]["location"], listed["folder"]);
    recorded("projects", &Value::Null, &fixed(projects, &fixture));
}

#[test]
fn a_file_overview_has_the_numbers_of_the_codelens_and_the_hash_of_the_scan() {
    let (fixture, project) = scanned();
    let request = json!({ "project": project, "path": "Calculator.cs" });
    let overview = answer(&fixture, "editor.file_overview", request.clone());
    let source = fs::read(fixture.root.path().join("app/Calculator.cs")).unwrap();
    assert_eq!(
        overview["file_hash"],
        blake3::hash(&source).to_hex().as_str()
    );
    let symbols = overview["symbols"].as_array().unwrap();
    let add = symbols
        .iter()
        .find(|symbol| symbol["name"] == "Add")
        .unwrap();
    assert_eq!(add["line"], 4);
    assert_eq!(add["layer"], "domain");
    assert_eq!(add["critical"], false);
    let used = add["uses_checked"].as_u64().unwrap() + add["uses_presumed"].as_u64().unwrap();
    assert_eq!(used, 1, "{add}");
    assert_eq!(add["unused"], Value::Null);
    assert_eq!(
        overview["preliminary"],
        add["uses_presumed"].as_u64().unwrap() > 0
    );
    recorded("file_overview", &request, &fixed(overview, &fixture));
}

#[test]
fn a_symbol_that_nobody_uses_says_so() {
    let (fixture, project) = scanned();
    let overview = answer(
        &fixture,
        "editor.file_overview",
        json!({ "project": project, "path": "Program.cs" }),
    );
    let run = overview["symbols"]
        .as_array()
        .unwrap()
        .iter()
        .find(|symbol| symbol["name"] == "Run")
        .unwrap();
    assert_eq!(run["unused"], "approximate");
    assert_eq!(run["uses_checked"], 0);
}

#[test]
fn the_symbol_at_a_place_is_the_innermost_one() {
    let (fixture, project) = scanned();
    let request = json!({ "project": project, "path": "Calculator.cs", "line": 4, "column": 30 });
    let found = answer(&fixture, "editor.symbol_at", request.clone());
    assert_eq!(found["symbol"]["name"], "Add");
    let class = answer(
        &fixture,
        "editor.symbol_at",
        json!({ "project": project, "path": "Calculator.cs", "line": 2, "column": 0 }),
    );
    assert_eq!(class["symbol"]["name"], "Calculator");
    let none = answer(
        &fixture,
        "editor.symbol_at",
        json!({ "project": project, "path": "Calculator.cs", "line": 99, "column": 0 }),
    );
    assert_eq!(none["symbol"], Value::Null);
    recorded("symbol_at", &request, &fixed(found, &fixture));
}

#[test]
fn the_findings_of_a_file_hold_rule_line_severity_and_state() {
    let (fixture, project) = scanned();
    let request = json!({ "project": project, "path": "Magic.cs" });
    let findings = answer(&fixture, "editor.file_findings", request.clone());
    let list = findings["findings"].as_array().unwrap();
    assert!(!list.is_empty(), "{findings}");
    let first = &list[0];
    assert_eq!(first["source"], "convention");
    assert!(first["rule"].as_str().unwrap().starts_with("CHK-"));
    assert_eq!(first["state"], "new");
    assert!(first["line"].as_u64().unwrap() < 8);
    let clean = answer(
        &fixture,
        "editor.file_findings",
        json!({ "project": project, "path": "Calculator.cs" }),
    );
    assert_eq!(clean["findings"], json!([]));
    recorded("file_findings", &request, &fixed(findings, &fixture));
}

#[test]
fn a_bad_path_or_a_file_that_was_not_scanned_gives_a_coded_error() {
    let (fixture, project) = scanned();
    let ask = |path: &str| {
        fixture.call(
            "editor.file_overview",
            json!({ "project": project, "path": path }),
        )
    };
    for bad in [
        "../x",
        "/etc/passwd",
        "a/../b",
        "",
        "a\\b",
        "C:/x",
        "./Calculator.cs",
    ] {
        assert_eq!(ask(bad), Err("EDT-101"), "{bad:?}");
    }
    assert_eq!(ask("Nothing.cs"), Err("EDT-203"));
    let unknown = fixture.call(
        "editor.file_overview",
        json!({ "project": 99, "path": "Calculator.cs" }),
    );
    assert_eq!(unknown, Err("PRJ-201"));
    let wrong = fixture.call(
        "editor.file_overview",
        json!({ "project": project, "x": 1 }),
    );
    assert!(wrong.is_err());
}

#[test]
fn the_errors_are_part_of_the_contract() {
    let (fixture, project) = scanned();
    let mut codes = serde_json::Map::new();
    for (name, path) in [("path_invalid", "../x"), ("file_not_found", "Nothing.cs")] {
        let code = fixture
            .call(
                "editor.file_overview",
                json!({ "project": project, "path": path }),
            )
            .unwrap_err();
        codes.insert(name.to_owned(), json!(code));
    }
    recorded("errors", &Value::Null, &Value::Object(codes));
}

#[test]
fn a_project_before_its_first_scan_has_no_overview() {
    let fixture = Fixture::new();
    fixture.registered(1);
    let projects = answer(&fixture, "editor.projects", Value::Null);
    assert_eq!(projects["projects"][0]["scanned_at"], Value::Null);
    let refused = fixture.call(
        "editor.file_overview",
        json!({ "project": 1, "path": "Calculator.cs" }),
    );
    assert_eq!(refused, Err("MCP-203"));
}

#[test]
fn a_git_project_is_found_by_its_normalised_remote() {
    let fixture = Fixture::new();
    fixture.registered_git(7);
    let projects = answer(&fixture, "editor.projects", Value::Null);
    let git = &projects["projects"][0];
    assert_eq!(git["kind"], "git");
    assert_eq!(git["remote"], "example.org/demo");
    assert_eq!(git["branch"], "main");
    assert_eq!(git["folder"], Value::Null);
}

#[test]
fn the_normalised_remote_follows_the_shared_vectors() {
    let path = contract_folder().join("remote_vectors.json");
    let vectors: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    for pair in vectors["vectors"].as_array().unwrap() {
        let input = pair["input"].as_str().unwrap();
        let expected = pair["normalised"].as_str().unwrap();
        assert_eq!(
            codeskimr_domain::normalised_remote(input),
            expected,
            "{input}"
        );
    }
}

#[test]
fn the_hash_follows_the_shared_vectors() {
    let path = contract_folder().join("blake3_vectors.json");
    let vectors: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    for pair in vectors["vectors"].as_array().unwrap() {
        let input = pair["input"].as_str().unwrap();
        let expected = pair["blake3"].as_str().unwrap();
        assert_eq!(blake3::hash(input.as_bytes()).to_hex().as_str(), expected);
    }
}

#[test]
fn a_changed_folder_makes_the_answers_stale_but_keeps_the_hash_of_the_scan() {
    let (fixture, project) = scanned();
    let request = json!({ "project": project, "path": "Calculator.cs" });
    let before = answer(&fixture, "editor.file_overview", request.clone());
    assert_eq!(before["stale"], false);
    // The freshness of a folder is read once in two seconds.
    std::thread::sleep(std::time::Duration::from_millis(2100));
    let file = fixture.root.path().join("app/Calculator.cs");
    fs::write(&file, "// changed\n").unwrap();
    let after = answer(&fixture, "editor.file_overview", request);
    assert_eq!(after["stale"], true);
    assert_eq!(after["file_hash"], before["file_hash"]);
}

/// S-05: a file of the working copy that was replaced by a link out of the project folder is not
/// read; the answer holds none of its content.
#[cfg(unix)]
#[test]
fn a_link_out_of_the_project_folder_is_not_checked() {
    let (fixture, project) = scanned();
    let outside = tempfile::tempdir().unwrap();
    let target = outside.path().join("Outside.cs");
    fs::write(&target, MAGIC).unwrap();
    let file = fixture.root.path().join("app").join("Magic.cs");
    fs::remove_file(&file).unwrap();
    std::os::unix::fs::symlink(&target, &file).unwrap();
    let result = fixture.call(
        "editor.file_findings",
        json!({ "project": project, "path": "Magic.cs" }),
    );
    match result {
        Err(code) => assert!(
            code.starts_with("EDT-") || code.starts_with("SRC-"),
            "{code}"
        ),
        Ok(answer) => assert_eq!(answer["findings"], json!([]), "{answer}"),
    }
}
