//! The table of convention rules through the path the server takes (ADR 0134).

use std::fmt::Write as _;
use std::fs;

use serde_json::{Value, json};

use super::tests::{Fixture, run_as};
use crate::principal;

fn file(fixture: &Fixture) -> std::path::PathBuf {
    fixture.root.path().join("app").join(".codeskimr.toml")
}

fn installed() -> (Fixture, u64) {
    let fixture = Fixture::new();
    fixture.registered(9);
    (fixture, 9)
}

fn rule<'a>(shown: &'a Value, id: &str) -> &'a Value {
    shown["rules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|rule| rule["id"] == id)
        .unwrap_or_else(|| panic!("rule {id}: {shown}"))
}

fn set(fixture: &Fixture, id: u64, changes: &Value) -> Result<Value, &'static str> {
    fixture.call(
        "conventions.set",
        json!({ "project": id, "changes": changes }),
    )
}

/// A C# method with `lines` statements, over the limit of 40 lines.
fn long_method(lines: u32) -> String {
    let mut body = String::new();
    for number in 0..lines {
        writeln!(body, "        total += values[{number}];").unwrap();
    }
    format!(
        "namespace Demo;\n\npublic class Long\n{{\n    public int Sum(int[] values)\n    {{\n        var total = 0;\n{body}        return total;\n    }}\n}}\n"
    )
}

#[test]
fn the_rules_are_listed_with_their_limits_and_defaults() {
    let (fixture, id) = installed();
    let shown = fixture
        .call("conventions.rules", json!({ "project": id }))
        .unwrap();
    assert_eq!(shown["rules"].as_array().unwrap().len(), 7);
    let complexity = rule(&shown, "CHK-105");
    assert_eq!(
        (&complexity["value"], &complexity["default"]),
        (&json!(15), &json!(15))
    );
    assert_eq!(complexity["enabled"], true);
    assert_eq!(rule(&shown, "CHK-103")["fixed"], true);
    assert!(rule(&shown, "CHK-101")["value"].is_null());
}

#[test]
fn the_constructor_limit_is_a_row_of_its_own_that_follows_the_parameter_limit() {
    let (fixture, id) = installed();
    let row = "CHK-106.constructor";
    let shown = fixture
        .call("conventions.rules", json!({ "project": id }))
        .unwrap();
    let constructor = rule(&shown, row);
    assert_eq!(constructor["code"], "CHK-106");
    assert_eq!(constructor["value"], rule(&shown, "CHK-106")["value"]);
    set(
        &fixture,
        id,
        &json!([{ "id": row, "enabled": true, "value": 7 }]),
    )
    .unwrap();
    let text = fs::read_to_string(file(&fixture)).unwrap();
    assert!(text.contains("max_constructor_parameters = 7"), "{text}");
    let changed = fixture
        .call("conventions.rules", json!({ "project": id }))
        .unwrap();
    assert_eq!(rule(&changed, row)["value"], 7);
    assert_eq!(
        rule(&changed, "CHK-106")["value"],
        rule(&shown, "CHK-106")["value"]
    );
    set(
        &fixture,
        id,
        &json!([{ "id": row, "enabled": true, "reset": true }]),
    )
    .unwrap();
    let text = fs::read_to_string(file(&fixture)).unwrap();
    assert!(!text.contains("max_constructor_parameters"), "{text}");
}

#[test]
fn the_severity_of_a_rule_is_shown_and_written_into_the_lists_of_the_file() {
    let (fixture, id) = installed();
    let shown = |fixture: &Fixture| {
        fixture
            .call("conventions.rules", json!({ "project": id }))
            .unwrap()
    };
    assert_eq!(rule(&shown(&fixture), "CHK-104")["severity"], "error");
    set(
        &fixture,
        id,
        &json!([{ "id": "CHK-104", "enabled": true, "severity": "warning" }]),
    )
    .unwrap();
    let text = fs::read_to_string(file(&fixture)).unwrap();
    assert!(text.contains("warning_rules = [\"CHK-104\"]"), "{text}");
    assert_eq!(rule(&shown(&fixture), "CHK-104")["severity"], "warning");
}

#[test]
fn the_layer_rule_has_a_severity_like_the_others() {
    let (fixture, id) = installed();
    set(
        &fixture,
        id,
        &json!([{ "id": "CHK-103", "enabled": true, "severity": "info" }]),
    )
    .unwrap();
    let text = fs::read_to_string(file(&fixture)).unwrap();
    assert!(text.contains("info_rules = [\"CHK-103\"]"), "{text}");
    let shown = fixture
        .call("conventions.rules", json!({ "project": id }))
        .unwrap();
    assert_eq!(rule(&shown, "CHK-103")["severity"], "info");
    // Its switch still follows the layers, and it has no limit.
    for change in [
        json!({ "id": "CHK-103", "enabled": false, "severity": "info" }),
        json!({ "id": "CHK-103", "enabled": true }),
        json!({ "id": "CHK-103", "enabled": true, "severity": "info", "value": 3 }),
    ] {
        assert_eq!(set(&fixture, id, &json!([change])), Err("CFG-101"));
    }
}

#[test]
fn a_rule_moves_between_the_lists_and_the_rows_of_one_code_share_the_severity() {
    let (fixture, id) = installed();
    let shown = |fixture: &Fixture| {
        fixture
            .call("conventions.rules", json!({ "project": id }))
            .unwrap()
    };
    // A rule moves from one list to the other, and the second row of a code shares its severity.
    set(
        &fixture,
        id,
        &json!([
            { "id": "CHK-104", "enabled": true, "severity": "info" },
            { "id": "CHK-106.constructor", "enabled": true, "severity": "warning" },
        ]),
    )
    .unwrap();
    let text = fs::read_to_string(file(&fixture)).unwrap();
    assert!(text.contains("info_rules = [\"CHK-104\"]"), "{text}");
    assert!(text.contains("warning_rules = [\"CHK-106\"]"), "{text}");
    let after = shown(&fixture);
    assert_eq!(rule(&after, "CHK-106")["severity"], "warning");
    assert_eq!(rule(&after, "CHK-106.constructor")["severity"], "warning");
    // Back to error: the code leaves both lists, and a change without severity leaves them alone.
    set(
        &fixture,
        id,
        &json!([{ "id": "CHK-104", "enabled": true, "severity": "error" }]),
    )
    .unwrap();
    set(
        &fixture,
        id,
        &json!([{ "id": "CHK-105", "enabled": true, "value": 12 }]),
    )
    .unwrap();
    let text = fs::read_to_string(file(&fixture)).unwrap();
    assert!(!text.contains("info_rules"), "{text}");
    assert!(text.contains("warning_rules = [\"CHK-106\"]"), "{text}");
}

#[test]
fn a_word_that_is_no_severity_is_refused() {
    let (fixture, id) = installed();
    let refused = set(
        &fixture,
        id,
        &json!([{ "id": "CHK-104", "enabled": true, "severity": "fatal" }]),
    );
    assert_eq!(refused.unwrap_err(), "CFG-101");
}

#[test]
fn a_change_is_written_keeps_the_rest_of_the_file_and_shows_in_the_table() {
    let (fixture, id) = installed();
    fs::write(file(&fixture), "# my own note\n[keys]\nmax_files = 7\n").unwrap();
    let changes = json!([
        { "id": "CHK-105", "enabled": true, "value": 12 },
        { "id": "CHK-106", "enabled": false },
    ]);
    assert_eq!(set(&fixture, id, &changes).unwrap()["changed"], 2);
    let text = fs::read_to_string(file(&fixture)).unwrap();
    assert!(text.starts_with("# my own note\n[keys]"), "{text}");
    assert!(text.contains("max_cognitive_complexity = 12"), "{text}");
    assert!(text.contains("disabled_rules = [\"CHK-106\"]"), "{text}");
    let shown = fixture
        .call("conventions.rules", json!({ "project": id }))
        .unwrap();
    assert_eq!(rule(&shown, "CHK-105")["value"], 12);
    assert_eq!(rule(&shown, "CHK-106")["enabled"], false);
}

#[test]
fn the_default_takes_the_key_out_and_switching_on_empties_the_list() {
    let (fixture, id) = installed();
    fs::write(
        file(&fixture),
        "[conventions]\nmax_parameters = 3\ndisabled_rules = [\"CHK-106\"]\n",
    )
    .unwrap();
    let back = json!([{ "id": "CHK-106", "enabled": true, "reset": true }]);
    set(&fixture, id, &back).unwrap();
    let text = fs::read_to_string(file(&fixture)).unwrap();
    assert!(
        !text.contains("max_parameters") && !text.contains("disabled_rules"),
        "{text}"
    );
}

#[test]
fn wrong_changes_are_refused_and_leave_the_file_alone() {
    let (fixture, id) = installed();
    fs::write(file(&fixture), "[keys]\nmax_files = 7\n").unwrap();
    for changes in [
        json!([{ "id": "CHK-103", "enabled": false,  }]),
        json!([{ "id": "CHK-999", "enabled": true,  }]),
        json!([{ "id": "CHK-101", "enabled": true, "value": 3 }]),
        json!([{ "id": "CHK-104", "enabled": true, "value": 0 }]),
        json!([{ "id": "CHK-102", "enabled": true, "value": 101 }]),
        json!([{ "id": "CHK-104", "enabled": true, "value": 1001 }]),
        json!([{ "id": "CHK-104", "enabled": true, "allowed_numbers": ["2"] }]),
        json!([{ "id": "CHK-101", "enabled": true, "allowed_numbers": ["two"] }]),
        json!([{ "id": "CHK-101", "enabled": true, "allowed_strings": ["x".repeat(201)] }]),
    ] {
        assert_eq!(set(&fixture, id, &changes), Err("CFG-101"), "{changes}");
    }
    assert_eq!(
        fs::read_to_string(file(&fixture)).unwrap(),
        "[keys]\nmax_files = 7\n"
    );
}

#[test]
fn a_file_that_changed_since_it_was_shown_is_not_overwritten() {
    let (fixture, id) = installed();
    let shown = fixture
        .call("conventions.rules", json!({ "project": id }))
        .unwrap();
    fs::write(file(&fixture), "[keys]\nmax_files = 9\n").unwrap();
    let input = json!({
        "project": id,
        "file_version": shown["file_version"],
        "changes": [{ "id": "CHK-105", "enabled": true, "value": 12 }],
    });
    assert_eq!(fixture.call("conventions.set", input), Err("CFG-106"));
}

#[test]
fn writing_needs_the_right_to_manage_and_previewing_the_right_to_read_source() {
    let (fixture, id) = installed();
    let input = json!({ "project": id, "changes": [] });
    for who in [principal::reader(), principal::nobody()] {
        assert_eq!(
            run_as(&fixture, who, "conventions.set", input.clone()),
            Err("AUTH-401")
        );
    }
    let preview = json!({ "project": id, "id": "CHK-104", "value": 50 });
    assert_eq!(
        run_as(
            &fixture,
            principal::reader(),
            "conventions.preview",
            preview
        ),
        Err("AUTH-401")
    );
}

/// How many findings of the rule `code` a fresh check of the project reports.
fn findings_of(fixture: &Fixture, id: u64, code: &str) -> usize {
    fixture
        .call("conventions.check", json!({ "project": id }))
        .unwrap();
    let answer = fixture
        .call(
            "conventions.findings",
            json!({ "project": id, "limit": 1000 }),
        )
        .unwrap();
    let findings = answer["findings"].as_array().unwrap();
    findings
        .iter()
        .filter(|finding| finding["code"] == code)
        .count()
}

/// Whether the check reports the long method of `Long.cs`.
fn reports_long_method(fixture: &Fixture, id: u64) -> bool {
    findings_of(fixture, id, "CHK-104") > 0
}

/// The preview of the limit `value` for the rule `CHK-104`.
fn preview(fixture: &Fixture, id: u64, value: u32) -> Value {
    fixture
        .call(
            "conventions.preview",
            json!({ "project": id, "id": "CHK-104", "value": value }),
        )
        .unwrap()
}

#[test]
fn a_switched_off_rule_reports_nothing() {
    let (fixture, id) = installed();
    fs::write(
        fixture.root.path().join("app").join("Long.cs"),
        long_method(60),
    )
    .unwrap();
    assert!(reports_long_method(&fixture, id));
    let off = json!([{ "id": "CHK-104", "enabled": false }]);
    set(&fixture, id, &off).unwrap();
    assert!(!reports_long_method(&fixture, id));
    assert_eq!(
        preview(&fixture, id, 10)["now"],
        1,
        "the preview still counts the rule"
    );
}

#[test]
fn a_preview_counts_the_findings_with_both_limits() {
    let (fixture, id) = installed();
    fs::write(
        fixture.root.path().join("app").join("Long.cs"),
        long_method(60),
    )
    .unwrap();
    let loose = preview(&fixture, id, 200);
    assert_eq!((&loose["now"], &loose["then"]), (&json!(1), &json!(0)));
    let tight = preview(&fixture, id, 10);
    assert_eq!((&tight["now"], &tight["then"]), (&json!(1), &json!(1)));
}

const WIDE: &str = "namespace Demo;\n\npublic class Wide\n{\n    public int Total;\n\n    public Wide(int a, int b, int c, int d, int e, int f)\n    {\n        Total = a + b + c + d + e + f;\n    }\n\n    public int Sum(int a, int b, int c, int d, int e, int f, int g)\n    {\n        return a + b + c + d + e + f + g;\n    }\n}\n";

#[test]
fn the_preview_of_the_constructor_row_counts_constructors_only() {
    let (fixture, id) = installed();
    fs::write(fixture.root.path().join("app").join("Wide.cs"), WIDE).unwrap();
    let ask = |value: u32| {
        let input = json!({ "project": id, "id": "CHK-106.constructor", "value": value });
        fixture.call("conventions.preview", input).unwrap()
    };
    let loose = ask(8);
    assert_eq!((&loose["now"], &loose["then"]), (&json!(1), &json!(0)));
    let tight = ask(3);
    assert_eq!((&tight["now"], &tight["then"]), (&json!(1), &json!(1)));
}

#[test]
fn the_switch_of_the_constructor_row_switches_the_rule_for_both_rows() {
    let (fixture, id) = installed();
    let off = json!([{ "id": "CHK-106.constructor", "enabled": false }]);
    set(&fixture, id, &off).unwrap();
    let text = fs::read_to_string(file(&fixture)).unwrap();
    assert_eq!(text.matches("CHK-106").count(), 1, "{text}");
    let shown = fixture
        .call("conventions.rules", json!({ "project": id }))
        .unwrap();
    assert_eq!(rule(&shown, "CHK-106")["enabled"], false);
    assert_eq!(rule(&shown, "CHK-106.constructor")["enabled"], false);
    let both = json!([
        { "id": "CHK-106", "enabled": false },
        { "id": "CHK-106.constructor", "enabled": false },
    ]);
    set(&fixture, id, &both).unwrap();
    let text = fs::read_to_string(file(&fixture)).unwrap();
    assert_eq!(text.matches("CHK-106").count(), 1, "{text}");
}

#[test]
fn a_rule_without_a_limit_has_no_preview() {
    let (fixture, id) = installed();
    let ask = json!({ "project": id, "id": "CHK-101", "value": 1 });
    assert_eq!(fixture.call("conventions.preview", ask), Err("CFG-101"));
}

#[test]
fn a_preview_refuses_a_limit_out_of_range() {
    let (fixture, id) = installed();
    for value in [0, 1001] {
        let ask = json!({ "project": id, "id": "CHK-104", "value": value });
        assert_eq!(fixture.call("conventions.preview", ask), Err("CFG-101"));
    }
}

#[test]
fn a_switched_off_rule_is_named_in_the_report() {
    let (fixture, id) = installed();
    set(
        &fixture,
        id,
        &json!([{ "id": "CHK-106", "enabled": false }]),
    )
    .unwrap();
    let answer = fixture
        .call("conventions.check", json!({ "project": id }))
        .unwrap();
    assert!(
        answer["not_checked"].to_string().contains("CHK-106"),
        "{answer}"
    );
}

fn literal_findings(fixture: &Fixture, id: u64) -> usize {
    findings_of(fixture, id, "CHK-101")
}

#[test]
fn the_allowed_numbers_and_texts_are_written_shown_and_used_by_the_check() {
    let (fixture, id) = installed();
    fs::write(
        fixture.root.path().join("app").join("Half.cs"),
        "namespace Demo;\n\npublic class Half\n{\n    public int Of(int value)\n    {\n        return value / 2;\n    }\n}\n",
    )
    .unwrap();
    assert_eq!(literal_findings(&fixture, id), 1);
    let allow = json!([{
        "id": "CHK-101", "enabled": true,
        "allowed_numbers": ["2", "-1", "2", ""], "allowed_strings": ["/"],
    }]);
    set(&fixture, id, &allow).unwrap();
    let text = fs::read_to_string(file(&fixture)).unwrap();
    assert!(text.contains("allowed_numbers = [\"-1\", \"2\"]"), "{text}");
    assert!(text.contains("allowed_strings = [\"/\"]"), "{text}");
    let shown = fixture
        .call("conventions.rules", json!({ "project": id }))
        .unwrap();
    assert_eq!(shown["allowed_numbers"], json!(["-1", "2"]));
    assert_eq!(shown["allowed_strings"], json!(["/"]));
    assert_eq!(shown["default_allowed_numbers"], json!(["0", "1"]));
    assert_eq!(shown["default_allowed_strings"], json!([""]));
    assert_eq!(literal_findings(&fixture, id), 0);
    // an empty list is written as it is: it takes the standard 0, 1 and empty text away
    let none = json!([{
        "id": "CHK-101", "enabled": true, "allowed_numbers": [], "allowed_strings": [],
    }]);
    set(&fixture, id, &none).unwrap();
    let text = fs::read_to_string(file(&fixture)).unwrap();
    assert!(text.contains("allowed_numbers = []"), "{text}");
    assert!(text.contains("allowed_strings = []"), "{text}");
    // the standard lists are the default again: the keys leave the file
    let back = json!([{
        "id": "CHK-101", "enabled": true, "allowed_numbers": ["1", "0"], "allowed_strings": [""],
    }]);
    set(&fixture, id, &back).unwrap();
    let text = fs::read_to_string(file(&fixture)).unwrap();
    assert!(!text.contains("allowed_"), "{text}");
    assert_eq!(literal_findings(&fixture, id), 1);
}
