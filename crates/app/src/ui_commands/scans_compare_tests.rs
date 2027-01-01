//! The comparison of two scans and its impact (ADR 0097), through the path the server takes.

use std::fs;

use serde_json::{Value, json};

use super::tests::Fixture;

const CALLER: &str = "namespace Demo;\n\npublic class Caller\n{\n    public int Run() { return new Calculator().Add(1, 2); }\n}\n";
const CHANGED: &str = "namespace Demo;\n\npublic class Calculator\n{\n    public int Add(int a, int b, int c) { return a + b + c; }\n}\n";

/// A project with two scans: the second one gives `Calculator.Add` another parameter list, and the
/// untouched class `Caller` still calls it.
fn two_scans(fixture: &Fixture) -> u64 {
    fs::write(fixture.root.path().join("app/Caller.cs"), CALLER).unwrap();
    let id = fixture.scanned();
    fs::write(fixture.root.path().join("app/Calculator.cs"), CHANGED).unwrap();
    fixture
        .call("projects.rescan", json!({ "project": id }))
        .unwrap();
    id
}

fn ask(fixture: &Fixture, command: &str, input: Value) -> Result<Value, &'static str> {
    fixture.call(command, input)
}

#[test]
fn the_comparison_lists_the_symbols_without_the_usages() {
    let fixture = Fixture::installed(None);
    let id = two_scans(&fixture);
    let answer = ask(&fixture, "scans.compare", json!({ "project": id })).unwrap();
    assert_eq!(answer["schema"], 1);
    assert!(answer["base"]["snapshot"].as_u64() < answer["target"]["snapshot"].as_u64());
    assert_eq!(answer["added"]["total"], 0);
    assert_eq!(answer["removed"]["total"], 0);
    assert_eq!(answer["changed"]["total"], 2);
    assert_eq!(
        answer["changed"]["items"][1]["base"]["qualified_name"],
        "Demo.Calculator.Add"
    );
    assert_eq!(answer["changed"]["items"][1]["reasons"][0], "signature");
    assert_eq!(answer["impact"], Value::Null);
    assert_eq!(answer["direct_usages_only"], true);
    assert_eq!(answer["note_key"], "compare-direct-only-note");
}

#[test]
fn the_impact_names_the_usage_that_was_not_touched() {
    let fixture = Fixture::installed(None);
    let id = two_scans(&fixture);
    let answer = ask(&fixture, "scans.impact", json!({ "project": id })).unwrap();
    let symbol = &answer["impact"]["items"][0];
    assert_eq!(symbol["cause"], "changed");
    assert_eq!(symbol["symbol"]["qualified_name"], "Demo.Calculator.Add");
    let usage = &symbol["usages"]["items"][0];
    assert_eq!(usage["from"]["qualified_name"], "Demo.Caller.Run");
    assert_eq!(usage["status"], "not_touched");
    assert_eq!(symbol["not_touched"], 1);
    assert_eq!(answer["summary"]["usages_not_touched"], 1);
}

#[test]
fn two_scans_can_be_named() {
    let fixture = Fixture::installed(None);
    let id = two_scans(&fixture);
    let scans = ask(&fixture, "scans.list", json!({ "project": id })).unwrap();
    let rows = scans["scans"].as_array().unwrap();
    let (newest, oldest) = (&rows[0]["snapshot"], &rows[1]["snapshot"]);
    let named = ask(
        &fixture,
        "scans.compare",
        json!({ "project": id, "base": oldest, "target": newest }),
    )
    .unwrap();
    assert_eq!(&named["base"]["snapshot"], oldest);
    assert_eq!(&named["target"]["snapshot"], newest);
}

#[test]
fn a_base_that_is_not_older_is_refused_with_its_code() {
    let fixture = Fixture::installed(None);
    let id = two_scans(&fixture);
    let scans = ask(&fixture, "scans.list", json!({ "project": id })).unwrap();
    let newest = scans["scans"][0]["snapshot"].clone();
    let oldest = scans["scans"][1]["snapshot"].clone();
    let refused = ask(
        &fixture,
        "scans.compare",
        json!({ "project": id, "base": newest, "target": oldest }),
    );
    assert_eq!(refused.unwrap_err(), "CMP-101");
}

#[test]
fn a_project_with_one_scan_has_nothing_to_compare() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    let refused = ask(&fixture, "scans.impact", json!({ "project": id }));
    assert_eq!(refused.unwrap_err(), "CMP-201");
}

#[test]
fn an_unknown_project_is_refused() {
    let fixture = Fixture::installed(None);
    assert!(ask(&fixture, "scans.compare", json!({ "project": 999 })).is_err());
}

#[test]
fn the_markdown_is_the_text_of_the_command_line_in_the_chosen_language() {
    let fixture = Fixture::installed(None);
    let id = two_scans(&fixture);
    let english = ask(
        &fixture,
        "scans.impact_markdown",
        json!({ "project": id, "language": "en" }),
    )
    .unwrap();
    let german = ask(
        &fixture,
        "scans.impact_markdown",
        json!({ "project": id, "language": "de" }),
    )
    .unwrap();
    let text = english["markdown"].as_str().unwrap();
    assert!(text.contains("Demo.Caller.Run"));
    assert!(text.starts_with("<!-- codeskimr-change -->"));
    assert_ne!(text, german["markdown"].as_str().unwrap());
    let plain = ask(&fixture, "scans.impact_markdown", json!({ "project": id })).unwrap();
    assert_eq!(plain["markdown"], english["markdown"]);
}

#[test]
fn the_markdown_of_an_unknown_project_is_refused() {
    let fixture = Fixture::installed(None);
    assert!(ask(&fixture, "scans.impact_markdown", json!({ "project": 999 })).is_err());
}

#[test]
fn the_metrics_answer_names_the_level_and_has_both_lists() {
    let fixture = Fixture::installed(None);
    let id = two_scans(&fixture);
    let answer = ask(
        &fixture,
        "scans.metrics",
        json!({ "project": id, "level": "type", "metrics": ["cc"] }),
    )
    .unwrap();
    assert_eq!(answer["schema"], 1);
    assert_eq!(answer["level"], "type");
    assert!(answer["worse"]["items"].is_array());
    assert!(answer["better"]["items"].is_array());
}

#[test]
fn a_level_or_metric_that_is_not_known_is_refused() {
    let fixture = Fixture::installed(None);
    let id = two_scans(&fixture);
    let level = json!({ "project": id, "level": "galaxy" });
    assert_eq!(
        ask(&fixture, "scans.metrics", level).unwrap_err(),
        "API-101"
    );
    let metric = json!({ "project": id, "metrics": ["cc_max"] });
    assert_eq!(
        ask(&fixture, "scans.metrics", metric).unwrap_err(),
        "API-101"
    );
}

#[test]
fn a_project_with_one_scan_has_no_metrics_to_compare() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    let refused = ask(&fixture, "scans.metrics", json!({ "project": id }));
    assert_eq!(refused.unwrap_err(), "CMP-201");
}

#[test]
fn the_metrics_markdown_is_the_text_of_the_command_line_in_the_chosen_language() {
    let fixture = Fixture::installed(None);
    let id = two_scans(&fixture);
    let english = ask(
        &fixture,
        "scans.metrics_markdown",
        json!({ "project": id, "language": "en" }),
    )
    .unwrap();
    let text = english["markdown"].as_str().unwrap();
    assert!(text.starts_with("<!-- codeskimr-metrics -->"), "{text}");
    assert!(text.contains("metric changes from snapshot"), "{text}");
    let german = ask(
        &fixture,
        "scans.metrics_markdown",
        json!({ "project": id, "language": "de", "level": "type" }),
    )
    .unwrap();
    assert!(
        german["markdown"]
            .as_str()
            .unwrap()
            .contains("Kennzahlen von Snapshot")
    );
}

#[test]
fn the_metrics_markdown_refuses_a_level_that_is_not_known() {
    let fixture = Fixture::installed(None);
    let id = two_scans(&fixture);
    let refused = ask(
        &fixture,
        "scans.metrics_markdown",
        json!({ "project": id, "level": "galaxy" }),
    );
    assert_eq!(refused.unwrap_err(), "API-101");
}

/// The commands of the reviews (ADR 0291), from the comparison to the tick that is lost again.
mod review {
    use std::fs;

    use serde_json::{Value, json};

    use super::super::tests::Fixture;
    use super::two_scans;
    use crate::principal;

    const NAME: &str = "Calculator rework";
    const METHOD: &str = "Demo.Calculator.Add";
    const REWRITTEN: &str = "namespace Demo;\n\npublic class Calculator\n{\n    public int Add(int a, int b, int c) { return c + b + a + 1; }\n}\n";

    fn item<'a>(answer: &'a Value, name: &str) -> &'a Value {
        item_in(&answer["items"], name)
    }

    fn item_in<'a>(list: &'a Value, name: &str) -> &'a Value {
        list.as_array()
            .unwrap()
            .iter()
            .find(|item| item["name"] == name)
            .unwrap()
    }

    fn state_of(fixture: &Fixture, id: u64, review: u64, state: &str) -> Value {
        let method = item(
            &fixture
                .call("review.get", json!({ "project": id, "review": review }))
                .unwrap(),
            METHOD,
        )
        .clone();
        fixture
            .call(
                "review.set_state",
                json!({
                    "project": id, "review": review, "state": state,
                    "kind": method["kind"], "name": METHOD, "parameters": method["parameters"],
                }),
            )
            .unwrap()
    }

    /// A project with two scans and a review of the difference: its id and the id of the review.
    fn started(fixture: &Fixture) -> (u64, Value) {
        let id = two_scans(fixture);
        let made = fixture
            .call("review.create", json!({ "project": id, "name": NAME }))
            .unwrap();
        (id, made)
    }

    #[test]
    fn a_tick_holds_until_the_symbol_changes_again() {
        let fixture = Fixture::installed(None);
        let (id, made) = started(&fixture);
        assert_eq!(made["name"], NAME);
        assert_eq!(made["progress"]["total"], 2);
        assert_eq!(item(&made, METHOD)["state"], "open");

        let done = state_of(&fixture, id, made["id"].as_u64().unwrap(), "checked");
        assert_eq!(done["item"]["state"], "checked");
        let review = made["id"].as_u64().unwrap();
        let shown = fixture
            .call("review.get", json!({ "project": id, "review": review }))
            .unwrap();
        assert_eq!(shown["progress"]["checked"], 1);
        assert_eq!(shown.get("author"), None);

        fs::write(fixture.root.path().join("app/Calculator.cs"), REWRITTEN).unwrap();
        fixture
            .call("projects.rescan", json!({ "project": id }))
            .unwrap();
        let again = fixture
            .call("review.get", json!({ "project": id, "review": review }))
            .unwrap();
        assert_eq!(item(&again, METHOD)["freshness"], "content");
        assert_eq!(again["progress"]["changed_again"], 1);
        assert_eq!(again["progress"]["checked"], 0);
    }

    #[test]
    fn a_name_is_unique_and_a_review_can_be_listed_and_deleted() {
        let fixture = Fixture::installed(None);
        let (id, made) = started(&fixture);
        assert_eq!(
            fixture.call("review.create", json!({ "project": id, "name": NAME })),
            Err("RVW-301")
        );
        let listed = fixture
            .call("review.list", json!({ "project": id }))
            .unwrap();
        assert_eq!(listed["reviews"][0]["name"], NAME);
        assert_eq!(listed["reviews"][0]["items"], json!([]));
        let review = made["id"].as_u64().unwrap();
        fixture
            .call("review.delete", json!({ "project": id, "review": review }))
            .unwrap();
        assert_eq!(
            fixture.call("review.get", json!({ "project": id, "review": review })),
            Err("RVW-201")
        );
    }

    #[test]
    fn the_levels_of_a_review_name_its_symbols_with_a_level_and_reasons_and_no_author() {
        let fixture = Fixture::installed(None);
        let (id, made) = started(&fixture);
        let review = made["id"].as_u64().unwrap();
        let shown = fixture
            .call_as(
                principal::reader(),
                "review.levels",
                json!({ "project": id, "review": review }),
            )
            .unwrap();
        assert_eq!(shown["review"], review);
        let method = item_in(&shown["levels"], METHOD);
        let level = method["level"].as_str().unwrap();
        assert!(["high", "medium", "routine"].contains(&level), "{level}");
        assert!(method["reasons"].is_array());
        assert!(!shown.to_string().contains("author"), "{shown}");
        let unknown = fixture.call(
            "review.levels",
            json!({ "project": id, "review": review + 1 }),
        );
        assert_eq!(unknown.unwrap_err(), "RVW-201");
    }

    const THIRD: &str = "namespace Demo;\n\npublic class Calculator\n{\n    public int Add(int a, int b, int c, int d) { return a + b + c + d; }\n}\n";

    /// A project with three scans and the id of its snapshots, oldest first.
    fn three_scans(fixture: &Fixture) -> (u64, Vec<u64>) {
        let id = two_scans(fixture);
        fs::write(fixture.root.path().join("app/Calculator.cs"), THIRD).unwrap();
        fixture
            .call("projects.rescan", json!({ "project": id }))
            .unwrap();
        let snapshots = snapshot_ids_of(fixture, id);
        (id, snapshots)
    }

    /// A project with three scans and a review over the scope that `scope` makes of their
    /// snapshot ids, oldest first.
    fn three_scan_review(fixture: &Fixture, scope: fn(&[u64]) -> Value) -> (u64, Value) {
        let (id, snapshots) = three_scans(fixture);
        (id, review_over(fixture, id, scope(&snapshots)))
    }

    /// The snapshot ids of a project, oldest first.
    fn snapshot_ids_of(fixture: &Fixture, project: u64) -> Vec<u64> {
        let listed = fixture
            .call("snapshots.list", json!({ "project": project }))
            .unwrap();
        let mut found: Vec<u64> = listed["snapshots"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["snapshot"].as_u64().unwrap())
            .collect();
        found.sort_unstable();
        found
    }

    /// A review named `NAME` over the scope (`base`, `target`, `more_targets`) in the project.
    fn review_over(fixture: &Fixture, project: u64, scope: Value) -> Value {
        let mut input = scope;
        input["project"] = json!(project);
        input["name"] = json!(NAME);
        fixture.call("review.create", input).unwrap()
    }

    /// The kind and name of every item of a list, in a fixed order.
    fn names_in(list: &Value) -> Vec<String> {
        let mut found: Vec<String> = list
            .as_array()
            .unwrap()
            .iter()
            .map(|item| format!("{} {}", item["kind"], item["name"]))
            .collect();
        found.sort();
        found
    }

    #[test]
    fn the_levels_of_a_review_of_several_targets_list_what_the_review_lists() {
        let fixture = Fixture::installed(None);
        let (id, made) = three_scan_review(
            &fixture,
            |at| json!({ "base": at[0], "target": at[2], "more_targets": [at[1]] }),
        );
        let shown = fixture
            .call(
                "review.levels",
                json!({ "project": id, "review": made["id"] }),
            )
            .unwrap();
        let (listed, leveled) = (names_in(&made["items"]), names_in(&shown["levels"]));
        assert!(listed.len() > 1, "{listed:?}");
        assert_eq!(leveled, listed);
    }

    #[test]
    fn the_levels_of_a_review_whose_snapshot_was_deleted_are_refused() {
        let fixture = Fixture::installed(None);
        let (id, made) =
            three_scan_review(&fixture, |at| json!({ "base": at[0], "target": at[1] }));
        let snapshots = snapshot_ids_of(&fixture, id);
        let input = json!({ "project": id, "review": made["id"] });
        fixture.call("review.levels", input.clone()).unwrap();
        fixture
            .call(
                "snapshots.delete",
                json!({ "project": id, "snapshots": [snapshots[0]] }),
            )
            .unwrap();
        assert_eq!(fixture.call("review.levels", input), Err("CMP-201"));
    }

    #[test]
    fn the_code_of_an_item_needs_the_right_to_read_source() {
        let fixture = Fixture::installed(None);
        let (id, made) = started(&fixture);
        let listed = item(&made, METHOD);
        let input = json!({
            "project": id,
            "review": made["id"],
            "kind": listed["kind"],
            "name": METHOD,
            "parameters": listed["parameters"],
        });
        let refused = fixture.call_as(principal::reader(), "review.code_diff", input.clone());
        assert_eq!(refused.unwrap_err(), "AUTH-401");
        // A folder project has no commits to read the old text from; the answer says so and holds no code.
        let shown = fixture.call("review.code_diff", input).unwrap();
        assert_eq!(shown["available"], false);
        assert_eq!(shown["reason"], "not_git");
        assert_eq!(shown["rows"], json!([]));
        // A file the review does not list is not handed out.
        let other = json!({ "project": id, "review": made["id"], "path": "Other.cs" });
        assert_eq!(
            fixture.call("review.code_diff", other).unwrap_err(),
            "RVW-202"
        );
    }

    #[test]
    fn a_review_can_get_another_scope_and_keeps_its_ticks() {
        let fixture = Fixture::installed(None);
        let (id, made) = started(&fixture);
        let review = made["id"].as_u64().unwrap();
        state_of(&fixture, id, review, "checked");
        let input = json!({ "project": id, "review": review });
        let refused = fixture.call_as(principal::reader(), "review.change_scope", input.clone());
        assert_eq!(refused.unwrap_err(), "AUTH-401");
        let changed = fixture.call("review.change_scope", input).unwrap();
        assert_eq!(changed["progress"]["total"], 2);
        assert_eq!(changed["progress"]["checked"], 1);
        let unknown = json!({ "project": id, "review": review + 1 });
        let missing = fixture.call("review.change_scope", unknown);
        assert_eq!(missing.unwrap_err(), "RVW-201");
    }

    #[test]
    fn an_objection_is_shown_copied_and_taken_away_by_checking() {
        let fixture = Fixture::installed(None);
        let (id, made) = started(&fixture);
        let review = made["id"].as_u64().unwrap();
        let listed = item(&made, METHOD);
        let object = json!({
            "project": id, "review": review, "objection": "missing_test",
            "reason": "no \"test\" here", "kind": listed["kind"], "name": METHOD,
            "parameters": listed["parameters"],
        });
        let refused = fixture.call_as(principal::reader(), "review.object", object.clone());
        assert_eq!(refused.unwrap_err(), "AUTH-401");
        fixture.call("review.object", object).unwrap();
        let shown = fixture
            .call("review.get", json!({ "project": id, "review": review }))
            .unwrap();
        let objection = &item(&shown, METHOD)["objection"];
        assert_eq!(objection["kind"], "missing_test");
        assert_eq!(objection["improved"], false);
        let input = json!({ "project": id, "review": review });
        let copy = fixture
            .call_as(principal::reader(), "review.copy", input.clone())
            .unwrap();
        let text = copy["text"].as_str().unwrap();
        assert!(
            text.contains("reason: quote: \"no \\\"test\\\" here\""),
            "{text}"
        );
        assert_eq!(copy["length"], text.chars().count());
        assert_eq!(copy["objections"], 1);
        state_of(&fixture, id, review, "checked");
        let after = fixture.call("review.copy", input).unwrap();
        assert_eq!(after["objections"], 0);
        let unknown = json!({ "project": id, "review": review, "path": "Other.cs" });
        assert_eq!(
            fixture.call("review.withdraw", unknown).unwrap_err(),
            "RVW-202"
        );
    }

    const CALLER_REWRITTEN: &str = "namespace Demo;\n\npublic class Caller\n{\n    public int Run() { return new Calculator().Add(1, 2) + 1; }\n}\n";

    const RUN: &str = "Demo.Caller.Run";

    fn run_item(fixture: &Fixture, id: u64, review: u64) -> Value {
        let got = fixture
            .call("review.get", json!({ "project": id, "review": review }))
            .unwrap();
        item(&got, RUN).clone()
    }

    fn check_run(fixture: &Fixture, id: u64, review: u64) {
        let run = run_item(fixture, id, review);
        let input = json!({
            "project": id, "review": review, "state": "checked",
            "kind": run["kind"], "name": RUN, "parameters": run["parameters"],
        });
        fixture.call("review.set_state", input).unwrap();
    }

    #[test]
    fn a_checked_item_shows_that_its_environment_changed() {
        let fixture = Fixture::installed(None);
        let app = fixture.root.path().join("app");
        fs::write(app.join("Caller.cs"), super::CALLER).unwrap();
        let id = fixture.scanned();
        fs::write(app.join("Caller.cs"), CALLER_REWRITTEN).unwrap();
        let rescan = || {
            fixture
                .call("projects.rescan", json!({ "project": id }))
                .unwrap()
        };
        rescan();
        let made = fixture
            .call("review.create", json!({ "project": id, "name": NAME }))
            .unwrap();
        let review = made["id"].as_u64().unwrap();
        check_run(&fixture, id, review);
        assert_eq!(run_item(&fixture, id, review)["environment_changed"], false);
        fs::write(app.join("Calculator.cs"), super::CHANGED).unwrap();
        rescan();
        let after = run_item(&fixture, id, review);
        assert_eq!(
            after["freshness"], "current",
            "the item itself did not change"
        );
        assert_eq!(after["environment_changed"], true);
    }

    #[test]
    fn nobody_may_read_or_change_a_review() {
        let fixture = Fixture::installed(None);
        let id = two_scans(&fixture);
        for (command, input) in [
            ("review.list", json!({ "project": id })),
            ("review.create", json!({ "project": id, "name": NAME })),
        ] {
            assert!(
                fixture
                    .call_as(principal::nobody(), command, input)
                    .is_err(),
                "{command}"
            );
        }
    }

    #[test]
    fn a_reader_sees_reviews_but_cannot_start_change_or_delete_one() {
        let fixture = Fixture::installed(None);
        let (id, made) = started(&fixture);
        let review = made["id"].as_u64().unwrap();
        let reader = principal::reader;
        for (command, input) in [
            ("review.create", json!({ "project": id, "name": "Other" })),
            (
                "review.set_state",
                json!({ "project": id, "review": review, "state": "checked",
                        "kind": "method", "name": METHOD }),
            ),
            ("review.delete", json!({ "project": id, "review": review })),
        ] {
            assert!(
                fixture.call_as(reader(), command, input).is_err(),
                "{command}"
            );
        }
        let listed = fixture
            .call_as(reader(), "review.list", json!({ "project": id }))
            .unwrap();
        assert_eq!(listed["reviews"][0]["name"], NAME);
        let shown = fixture
            .call_as(
                reader(),
                "review.get",
                json!({ "project": id, "review": review }),
            )
            .unwrap();
        assert!(!shown.to_string().contains("author"), "{shown}");
    }
}
