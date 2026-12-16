//! The screen "Conventions" through the path the server takes (ADR 0116).

use std::fmt::Write as _;
use std::fs;

use serde_json::{Value, json};

use super::tests::{Fixture, run_as, waits_for_the_file_lock};
use codeskimr_codes::{Coded, ErrorCode};

use crate::principal;

/// A C# class whose method has `lines` statements, so that it is over the limit of 40 lines.
fn long_method(lines: u32) -> String {
    let mut body = String::new();
    for number in 0..lines {
        writeln!(body, "        total += values[{number}];").unwrap();
    }
    format!(
        "namespace Demo;\n\npublic class Long\n{{\n    public int Sum(int[] values)\n    {{\n        var total = 0;\n{body}        return total;\n    }}\n}}\n"
    )
}

/// The finding of the method that is over the limit of lines.
fn long_finding(answer: &Value) -> &Value {
    answer["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|finding| finding["code"] == "CHK-104")
        .unwrap_or_else(|| panic!("a finding for the long method: {answer}"))
}

/// A scanned project whose folder holds a method over the limit, and that folder.
fn with_long_method() -> (Fixture, u64, std::path::PathBuf) {
    let fixture = Fixture::new();
    let project = fixture.scanned();
    let app = fixture.root.path().join("app");
    fs::write(app.join("Long.cs"), long_method(60)).unwrap();
    (fixture, project, app)
}

/// Asks `command` for the project as the principals that may not use it.
fn refused_for(fixture: &Fixture, project: u64, command: &str) {
    let input = json!({ "project": project });
    for who in [principal::reader(), principal::nobody()] {
        assert_eq!(
            run_as(fixture, who, command, input.clone()),
            Err("AUTH-401")
        );
    }
}

/// The check of the project with all its findings, the known ones too: the answer of the check
/// has none (ADR 0242), they come from the command that lists them.
fn check(fixture: &Fixture, project: u64) -> Value {
    let mut answer = checked_only(fixture, project);
    let window = fixture
        .call(
            "conventions.findings",
            json!({ "project": project, "show_known": true, "limit": 1000 }),
        )
        .unwrap();
    answer["findings"] = window["findings"].clone();
    answer
}

/// What `conventions.check` answers itself.
fn checked_only(fixture: &Fixture, project: u64) -> Value {
    fixture
        .call("conventions.check", json!({ "project": project }))
        .unwrap()
}

fn findings(fixture: &Fixture, project: u64, query: &Value) -> Value {
    let mut input = json!({ "project": project });
    for (key, value) in query.as_object().unwrap() {
        input[key] = value.clone();
    }
    fixture.call("conventions.findings", input).unwrap()
}

#[test]
fn a_function_over_the_limit_is_found_in_a_file_no_scan_has_seen() {
    let (fixture, project, _) = with_long_method();
    let answer = check(&fixture, project);
    let found = long_finding(&answer);
    assert!(
        found["symbol_ref"].is_null(),
        "a file no scan has seen: {found}"
    );
    assert_eq!(found["path"], "Long.cs");
    assert_eq!(found["symbol"], "Demo.Long.Sum");
    assert!(found["lines"].as_u64().unwrap() > found["max_lines"].as_u64().unwrap());
    assert!(answer["files_checked"].as_u64().unwrap() >= 1);
    assert_eq!(
        answer["total"],
        answer["findings"].as_array().unwrap().len()
    );
}

#[test]
fn a_clean_folder_has_no_finding_and_still_lists_what_was_not_checked() {
    let fixture = Fixture::new();
    let project = fixture.scanned();
    let answer = check(&fixture, project);
    assert_eq!(answer["total"], 0, "{answer}");
    assert!(answer["not_checked"].is_array());
}

#[test]
fn reading_the_code_needs_the_right_to_read_source() {
    let fixture = Fixture::new();
    let project = fixture.scanned();
    refused_for(&fixture, project, "conventions.check");
}

#[test]
fn the_exports_need_the_right_to_read_source_too() {
    let fixture = Fixture::new();
    let project = fixture.scanned();
    refused_for(&fixture, project, "conventions.markdown");
    refused_for(&fixture, project, "conventions.sarif");
}

#[test]
fn the_exports_give_the_text_of_the_console() {
    let (fixture, project, _) = with_long_method();
    let markdown = fixture
        .call(
            "conventions.markdown",
            json!({ "project": project, "language": "en" }),
        )
        .unwrap();
    assert!(
        markdown["text"].as_str().unwrap().contains("CHK-104"),
        "{markdown}"
    );
    let sarif = fixture
        .call("conventions.sarif", json!({ "project": project }))
        .unwrap();
    let parsed: Value = serde_json::from_str(sarif["text"].as_str().unwrap()).unwrap();
    assert_eq!(parsed["version"], "2.1.0");
}

#[test]
fn an_unknown_project_is_refused_with_its_code() {
    let fixture = Fixture::new();
    assert_eq!(
        fixture.call("conventions.check", json!({ "project": 999 })),
        Err("PRJ-201")
    );
}

#[test]
fn a_project_is_checked_by_one_run_at_a_time() {
    let runs = codeskimr_screens::conventions_runs::Runs::default();
    let first = runs.begin(7).unwrap();
    assert_eq!(
        runs.begin(7).unwrap_err().code(),
        ErrorCode::CheckInProgress
    );
    assert!(runs.begin(8).is_ok(), "another project is not held up");
    drop(first);
    assert!(runs.begin(7).is_ok(), "the project is free again");
}

#[test]
fn a_finding_in_a_scanned_file_names_its_symbol() {
    let fixture = Fixture::new();
    fs::write(
        fixture.root.path().join("app").join("Long.cs"),
        long_method(60),
    )
    .unwrap();
    let project = fixture.scanned();
    let answer = check(&fixture, project);
    let found = long_finding(&answer);
    assert!(found["symbol_ref"]["id"].is_u64(), "{found}");
    assert_eq!(found["symbol_ref"]["kind"], "method", "{found}");
}

/// Two methods with the same body in two classes, so the second one is a copy (`CHK-102`).
fn copied_method(class: &str, method: &str) -> String {
    format!(
        "namespace Demo;\n\npublic class {class}\n{{\n    public int {method}(int[] values)\n    {{\n        var sum = 0;\n        foreach (var value in values)\n        {{\n            if (value > 0) {{ sum += value * value; }} else {{ sum -= value; }}\n        }}\n        return sum;\n    }}\n}}\n"
    )
}

#[test]
fn a_copy_names_the_function_it_copies_with_its_symbol() {
    let fixture = Fixture::new();
    let app = fixture.root.path().join("app");
    fs::write(
        app.join("Calculator.cs"),
        copied_method("Calculator", "Total"),
    )
    .unwrap();
    fs::write(app.join("Ledger.cs"), copied_method("Ledger", "Balance")).unwrap();
    let project = fixture.scanned();
    let answer = check(&fixture, project);
    let copy = answer["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|finding| finding["code"] == "CHK-102")
        .unwrap_or_else(|| panic!("a finding for the copy: {answer}"));
    let of = &copy["duplicate_of"];
    assert_eq!(of["symbol"], "Demo.Calculator.Total", "{copy}");
    assert!(of["symbol_ref"]["id"].is_u64(), "{copy}");
}

#[test]
fn without_a_scan_every_finding_has_no_symbol_but_the_check_still_runs() {
    let fixture = Fixture::new();
    fs::write(
        fixture.root.path().join("app").join("Long.cs"),
        long_method(60),
    )
    .unwrap();
    fixture.registered(9);
    let answer = check(&fixture, 9);
    assert!(long_finding(&answer)["symbol_ref"].is_null(), "{answer}");
}

#[test]
fn the_baseline_written_from_the_screen_hides_the_findings_it_lists() {
    let (fixture, project, app) = with_long_method();
    let before = check(&fixture, project);
    let found = before["total"].as_u64().unwrap();
    assert!(found >= 1, "{before}");
    let written = fixture
        .call("conventions.baseline", json!({ "project": project }))
        .unwrap();
    assert_eq!(written["written"], found);
    assert_eq!(written["added"], found);
    assert_eq!(written["dropped"], 0);
    assert!(app.join(".codeskimr-conventions-baseline.toml").exists());
    let after = check(&fixture, project);
    assert_eq!(after["known"], found, "{after}");
    assert_eq!(after["baseline_entries"], found);
    assert!(
        after["findings"]
            .as_array()
            .unwrap()
            .iter()
            .all(|finding| finding["known"] == true),
        "{after}"
    );
    assert_eq!(
        fixture
            .call("conventions.baseline", json!({ "project": project }))
            .unwrap()["added"],
        0
    );
}

#[test]
fn writing_the_baseline_needs_the_right_to_manage() {
    let fixture = Fixture::new();
    let project = fixture.scanned();
    refused_for(&fixture, project, "conventions.baseline");
}

#[test]
fn the_entries_of_the_baseline_are_listed_and_a_removed_one_is_a_new_finding_again() {
    let (fixture, project, _app) = with_long_method();
    fixture
        .call("conventions.baseline", json!({ "project": project }))
        .unwrap();
    let listed = fixture
        .call(
            "conventions.baseline_entries",
            json!({ "project": project }),
        )
        .unwrap();
    let all = listed["entries"].as_array().unwrap().len() as u64;
    let entry = listed["entries"][0].clone();
    assert!(all >= 1, "{listed}");
    let named = json!({ "rule": entry["rule"], "path": entry["path"], "symbol": entry["symbol"] });
    let edited = fixture
        .call(
            "conventions.baseline_edit",
            json!({ "project": project, "remove": [named] }),
        )
        .unwrap();
    assert_eq!(edited["entries"], all - 1);
    assert_eq!(edited["removed"], 1);
    let after = check(&fixture, project);
    assert_eq!(after["known"], all - 1, "{after}");
}

#[test]
fn a_note_stays_with_its_entry_when_the_baseline_is_written_again() {
    let (fixture, project, app) = with_long_method();
    fixture
        .call("conventions.baseline", json!({ "project": project }))
        .unwrap();
    let entry = fixture
        .call(
            "conventions.baseline_entries",
            json!({ "project": project }),
        )
        .unwrap()["entries"][0]
        .clone();
    let noted = json!({
        "rule": entry["rule"], "path": entry["path"], "symbol": entry["symbol"],
        "note": "split with the order work"
    });
    fixture
        .call(
            "conventions.baseline_edit",
            json!({ "project": project, "notes": [noted] }),
        )
        .unwrap();
    fixture
        .call("conventions.baseline", json!({ "project": project }))
        .unwrap();
    let text = fs::read_to_string(app.join(".codeskimr-conventions-baseline.toml")).unwrap();
    assert!(text.contains("split with the order work"), "{text}");
    assert!(check(&fixture, project)["known"].as_u64().unwrap() >= 1);
}

#[test]
fn listing_and_editing_the_entries_need_their_rights() {
    let fixture = Fixture::new();
    let project = fixture.scanned();
    refused_for(&fixture, project, "conventions.baseline_edit");
    refused_for(&fixture, project, "conventions.baseline_entries");
}

#[test]
fn a_note_that_is_too_long_is_refused() {
    let (fixture, project, _app) = with_long_method();
    let long = "x".repeat(501);
    let error = fixture
        .call(
            "conventions.baseline_edit",
            json!({ "project": project, "notes": [{ "rule": "CHK-104", "path": "a", "symbol": "b", "note": long }] }),
        )
        .unwrap_err();
    assert_eq!(error, "CFG-101");
}

#[test]
fn an_edit_of_the_baseline_waits_for_the_lock_of_the_project_files() {
    let (fixture, project, app) = with_long_method();
    fixture
        .call("conventions.baseline", json!({ "project": project }))
        .unwrap();
    let file = app.join(".codeskimr-conventions-baseline.toml");
    let listed = fixture
        .call(
            "conventions.baseline_entries",
            json!({ "project": project }),
        )
        .unwrap();
    let entry = listed["entries"][0].clone();
    let named = json!({ "rule": entry["rule"], "path": entry["path"], "symbol": entry["symbol"] });
    waits_for_the_file_lock(&file, || {
        fixture
            .call(
                "conventions.baseline_edit",
                json!({ "project": project, "remove": [named] }),
            )
            .unwrap()
    });
}

#[test]
fn the_check_answers_the_figures_and_the_findings_come_in_windows() {
    let (fixture, project, _) = with_long_method();
    let answer = checked_only(&fixture, project);
    assert!(answer["total"].as_u64().unwrap() >= 1, "{answer}");
    assert_eq!(answer["findings"], json!([]));
    let window = findings(&fixture, project, &json!({}));
    assert_eq!(window["listed"], answer["total"], "{window}");
    assert_eq!(long_finding(&window)["symbol"], "Demo.Long.Sum");
    assert!(
        window["rules"]
            .as_array()
            .unwrap()
            .contains(&json!("CHK-104"))
    );
    let none = findings(&fixture, project, &json!({ "text": "no such function" }));
    assert_eq!(
        (none["shown"].clone(), none["listed"].clone()),
        (json!(0), window["listed"].clone())
    );
    let narrow = findings(&fixture, project, &json!({ "rule": "CHK-104", "limit": 1 }));
    assert_eq!(narrow["findings"].as_array().unwrap().len(), 1);
    let sorted = findings(
        &fixture,
        project,
        &json!({ "sort": "measure", "descending": true }),
    );
    assert_eq!(sorted["shown"], window["shown"]);
}

#[test]
fn the_findings_are_listed_without_an_earlier_check_and_only_with_the_right_to_read_source() {
    let (fixture, project, _) = with_long_method();
    let window = findings(&fixture, project, &json!({}));
    assert!(window["shown"].as_u64().unwrap() >= 1, "{window}");
    refused_for(&fixture, project, "conventions.findings");
}
