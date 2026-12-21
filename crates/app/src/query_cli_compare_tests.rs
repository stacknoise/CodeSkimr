//! `codeskimr scans`, `compare` and `change` over a project with two scans (ADR 0097): the JSON a
//! script reads, the text a person reads and the Markdown of `change --markdown`.

use std::fs;

use codeskimr_cli::{
    BaseArg, BridgesQuery, ChangeFilterArgs, CompactQuery, CompareQuery, DbSizesQuery, DriftQuery,
    MetricsOptions, MetricsSide, QueryAction, QueryTarget, RetentionChange, RetentionQuery,
    ScansQuery, SnapshotsQuery, SyntaxErrorsQuery,
};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::ScanMode;
use serde_json::Value;

use crate::query_cli_tests::World;

const CHANGED: &str = "namespace Demo;\n\npublic class Target\n{\n    public static int Do(int x, int y)\n    {\n        return x + y;\n    }\n}\n";
/// The first line of `change --markdown`.
const MARKER: &str = "<!-- codeskimr-change -->";

/// The demo project of the query tests, with a second scan in which `Target.Do` got another
/// parameter list.
fn two_scans() -> World {
    let world = World::new();
    fs::write(world.folder.join("Target.cs"), CHANGED).unwrap();
    world.session.scan_quick(ScanMode::Incremental).unwrap();
    world
}

impl World {
    fn text(&self, action: &QueryAction) -> String {
        self.run(action, "en").unwrap()
    }
}

fn target(json: bool) -> QueryTarget {
    QueryTarget {
        project: None,
        json,
    }
}

fn compare(json: bool) -> QueryAction {
    QueryAction::Compare(query(json, false))
}

fn change(json: bool, markdown: bool) -> QueryAction {
    QueryAction::Change(query(json, markdown))
}

fn query(json: bool, markdown: bool) -> CompareQuery {
    CompareQuery {
        filter: ChangeFilterArgs::default(),
        base: None,
        newer: None,
        markdown,
        metrics: None,
        target: target(json),
    }
}

#[test]
fn the_scans_are_listed_newest_first_in_json_and_text() {
    let world = two_scans();
    let scans = QueryAction::Scans(ScansQuery {
        target: target(true),
    });
    let answer = world.json(&scans);
    assert_eq!(answer["schema"], 1);
    assert_eq!(answer["scans"].as_array().unwrap().len(), 2);
    let text = world.text(&QueryAction::Scans(ScansQuery {
        target: target(false),
    }));
    assert!(text.contains("2 kept"), "{text}");
    assert!(text.contains("incremental"), "{text}");
}

#[test]
fn the_snapshots_are_listed_newest_first_in_json_and_text() {
    let world = two_scans();
    let answer = world.json(&QueryAction::Snapshots(SnapshotsQuery {
        target: target(true),
    }));
    assert_eq!(answer["schema"], 1);
    let snapshots = answer["snapshots"].as_array().unwrap();
    assert_eq!(snapshots.len(), 2, "{answer}");
    assert!(snapshots[0]["snapshot"].as_u64() > snapshots[1]["snapshot"].as_u64());
    assert_ne!(snapshots[0]["languages"].as_array().unwrap().len(), 0);
    let text = world.text(&QueryAction::Snapshots(SnapshotsQuery {
        target: target(false),
    }));
    assert!(text.contains("2 kept"), "{text}");
    assert!(text.contains("Languages: "), "{text}");
}

#[test]
fn the_drift_answers_in_json_and_text_for_a_scanned_project() {
    let world = two_scans();
    let query = |json, group: Option<&str>| {
        QueryAction::Drift(DriftQuery {
            window_days: Some(30),
            grouping: group.map(str::to_owned),
            target: target(json),
        })
    };
    let answer = world.json(&query(true, Some("day")));
    assert_eq!(answer["schema"], 1);
    assert_eq!(answer["grouping"], "day");
    assert_eq!(answer["series"].as_array().unwrap().len(), 4, "{answer}");
    assert_eq!(answer["rows"].as_array().unwrap().len(), 4, "{answer}");
    let text = world.text(&query(false, None));
    assert!(text.contains("Architecture drift: "), "{text}");
    assert!(text.contains("Layer violations (new): now "), "{text}");
}

const BROKEN: &str = "namespace Demo;\n\npublic class Broken\n{\n    public void Run( {\n}\n";

fn syntax_errors(json: bool) -> QueryAction {
    QueryAction::SyntaxErrors(SyntaxErrorsQuery {
        target: target(json),
    })
}

#[test]
fn syntax_errors_name_the_broken_files_in_json_and_text_or_say_there_are_none() {
    let world = two_scans();
    assert_eq!(
        world.json(&syntax_errors(true))["files"],
        serde_json::json!([])
    );
    let none = world.text(&syntax_errors(false));
    assert!(none.contains("No file with syntax errors"), "{none}");
    fs::write(world.folder.join("Broken.cs"), BROKEN).unwrap();
    world.session.scan_quick(ScanMode::Incremental).unwrap();
    let answer = world.json(&syntax_errors(true));
    assert_eq!(answer["files"][0]["path"], "Broken.cs", "{answer}");
    assert_eq!(answer["files"][0]["language"], "csharp");
    let text = world.text(&syntax_errors(false));
    assert!(text.contains("One file with syntax errors"), "{text}");
    assert!(text.contains("Broken.cs  (csharp, "), "{text}");
}

#[test]
fn db_sizes_lists_the_tables_and_indexes_in_json_and_text() {
    let world = two_scans();
    let query = |json| {
        QueryAction::DbSizes(DbSizesQuery {
            target: target(json),
        })
    };
    let answer = world.json(&query(true));
    let entries = answer["entries"].as_array().unwrap();
    assert!(
        entries.iter().any(|entry| entry["name"] == "files"),
        "{answer}"
    );
    assert!(answer["used_bytes"].as_u64().unwrap() > 0, "{answer}");
    let text = world.text(&query(false));
    assert!(text.contains("Database file: "), "{text}");
    assert!(text.contains("files (table): "), "{text}");
}

#[test]
fn compact_reports_the_size_before_and_after_in_json_and_text() {
    let world = two_scans();
    let query = |json| {
        QueryAction::Compact(CompactQuery {
            target: target(json),
        })
    };
    let answer = world.json(&query(true));
    assert!(answer["before_bytes"].as_u64().unwrap() > 0, "{answer}");
    assert!(answer["after_bytes"].as_u64().unwrap() > 0, "{answer}");
    let text = world.text(&query(false));
    assert!(text.contains("Database file shrunk: "), "{text}");
}

#[test]
fn retention_shows_asks_before_it_deletes_and_saves_with_yes() {
    let world = two_scans();
    let query = |json, change, confirmed| {
        QueryAction::Retention(RetentionQuery {
            target: target(json),
            change,
            recent: None,
            confirmed,
        })
    };
    let shown = world.json(&query(true, None, false));
    assert_eq!(shown["own"], false, "{shown}");
    assert_eq!(shown["kept"], 2, "{shown}");
    let asked = world.json(&query(true, Some(RetentionChange::Count(1)), false));
    assert_eq!(
        (asked["saved"].clone(), asked["deleted_scans"].clone()),
        (false.into(), 1.into())
    );
    assert_eq!(
        world.json(&query(true, None, false))["own"],
        false,
        "nothing was saved"
    );
    let text = world.text(&query(false, Some(RetentionChange::Count(1)), false));
    assert!(text.contains("Not saved: 1 older snapshots"), "{text}");
    // A number outside the limit is refused before the question, with or without `--yes`.
    let refused = world.run(&query(true, Some(RetentionChange::Count(0)), false), "en");
    assert!(refused.is_err(), "0 is refused without the question");
    let saved = world.json(&query(true, Some(RetentionChange::Count(1)), true));
    assert_eq!(
        (saved["saved"].clone(), saved["count"].clone()),
        (true.into(), 1.into())
    );
    let back = world.json(&query(true, Some(RetentionChange::Default), true));
    assert_eq!(back["own"], false, "{back}");
}

#[test]
fn retention_sets_the_number_of_last_scans_without_a_question() {
    let world = two_scans();
    let query = |json, recent| {
        QueryAction::Retention(RetentionQuery {
            target: target(json),
            change: None,
            recent,
            confirmed: false,
        })
    };
    let shown = world.json(&query(true, None));
    assert_eq!(
        (shown["recent"].clone(), shown["recent_own"].clone()),
        (5.into(), false.into()),
        "{shown}"
    );
    let saved = world.json(&query(true, Some(RetentionChange::Count(2))));
    assert_eq!(
        (
            saved["saved"].clone(),
            saved["recent"].clone(),
            saved["recent_own"].clone()
        ),
        (true.into(), 2.into(), true.into()),
        "{saved}"
    );
    let text = world.text(&query(false, None));
    assert!(
        text.contains("Last scans: 2 (number of the project)"),
        "{text}"
    );
    let refused = world.run(&query(true, Some(RetentionChange::Count(0))), "en");
    assert!(refused.is_err(), "0 is refused");
    let back = world.json(&query(true, Some(RetentionChange::Default)));
    assert_eq!(back["recent_own"], false, "{back}");
}

const BRIDGE_RULE: &str = "[[bridges.rule]]\nname = \"calls\"\nkind = \"name\"\ncontract = \"caller asks target\"\n[bridges.rule.provider]\nsymbols = [\"Demo.Target.Do\"]\n[bridges.rule.consumer]\nsymbols = [\"Demo.Caller.Run\"]\n";

#[test]
fn bridges_list_the_rules_and_their_links_in_json_and_text() {
    let world = two_scans();
    fs::write(world.folder.join(".codeskimr.toml"), BRIDGE_RULE).unwrap();
    let query = |json| {
        QueryAction::Bridges(BridgesQuery {
            target: target(json),
        })
    };
    let answer = world.json(&query(true));
    assert_eq!(answer["scanned"], true, "{answer}");
    assert_eq!(answer["rules"][0]["name"], "calls");
    assert_eq!(answer["rules"][0]["links"], 1);
    assert_eq!(
        answer["rules"][0]["sample"][0]["from"]["qualified_name"],
        "Demo.Caller.Run"
    );
    let text = world.text(&query(false));
    assert!(
        text.contains("calls (name, caller asks target): 1 link"),
        "{text}"
    );
    assert!(
        text.contains("Demo.Caller.Run (Caller.cs) uses Demo.Target.Do (Target.cs)"),
        "{text}"
    );
}

#[test]
fn compare_lists_the_symbols_but_not_the_usages() {
    let world = two_scans();
    let answer = world.json(&compare(true));
    assert_eq!(answer["impact"], Value::Null);
    assert_eq!(
        answer["changed"]["items"][1]["base"]["qualified_name"],
        "Demo.Target.Do"
    );
    assert_eq!(answer["changed"]["items"][1]["reasons"][0], "signature");
    assert_eq!(answer["added"]["total"], 0);
    assert_eq!(answer["removed"]["total"], 0);
    let text = world.text(&compare(false));
    assert!(text.contains("0 added, 0 removed, 2 changed"), "{text}");
    assert!(text.contains("Demo.Target.Do"), "{text}");
}

#[test]
fn change_names_the_usage_that_was_not_touched_and_the_limit_of_what_it_sees() {
    let world = two_scans();
    let answer = world.json(&change(true, false));
    assert_eq!(answer["direct_usages_only"], true);
    assert!(answer["note"].as_str().unwrap().contains("direct usages"));
    assert_eq!(answer["summary"]["usages_not_touched"], 1);
    let text = world.text(&change(false, false));
    assert!(text.contains("not touched"), "{text}");
    assert!(text.contains("Demo.Caller.Run"), "{text}");
    assert!(text.contains("Only direct usages are known"), "{text}");
}

#[test]
fn the_text_follows_the_language() {
    let world = two_scans();
    let german = world.run(&change(false, false), "de").unwrap();
    assert!(german.contains("nicht angefasst"), "{german}");
    assert!(
        german.contains("nur direkte Verwendungen")
            || german.contains("Bekannt sind nur direkte Verwendungen"),
        "{german}"
    );
}

#[test]
fn the_markdown_has_the_marker_the_numbers_the_checklist_and_the_limit() {
    let world = two_scans();
    let markdown = world.text(&change(false, true));
    let lines: Vec<&str> = markdown.lines().collect();
    assert_eq!(lines[0], MARKER);
    assert!(
        markdown.contains("- Changed symbols: 2, of them public: 2"),
        "{markdown}"
    );
    assert!(markdown.contains("- Usages: 1 sure"), "{markdown}");
    assert!(
        markdown.contains("- Not touched: 1 sure, 0 probable"),
        "{markdown}"
    );
    let item = lines
        .iter()
        .find(|line| line.starts_with("- [ ] "))
        .unwrap();
    assert!(item.contains("`Caller.cs:7`"), "{item}");
    assert!(item.contains("`Demo.Target.Do`"), "{item}");
    assert!(item.contains("`Demo.Caller.Run`"), "{item}");
    assert!(
        lines
            .last()
            .unwrap()
            .starts_with("> Only direct usages are known"),
        "{markdown}"
    );
    let german = world.run(&change(false, true), "de").unwrap();
    assert!(german.starts_with(MARKER), "{german}");
    assert!(german.contains("- [ ] "), "{german}");
}

#[test]
fn one_scan_has_nothing_to_compare() {
    let world = World::new();
    let failure = world.run(&compare(true), "en").unwrap_err();
    assert_eq!(failure.code(), ErrorCode::SnapshotNotFound);
    let scans = world.text(&QueryAction::Scans(ScansQuery {
        target: target(false),
    }));
    assert!(scans.contains("1 kept"), "{scans}");
}

#[test]
fn a_base_that_no_scan_read_is_not_found_and_not_guessed() {
    let world = two_scans();
    for base in [
        BaseArg::Tag("v9.9".to_owned()),
        BaseArg::Branch("gone".to_owned()),
        BaseArg::Commit("0123456".to_owned()),
    ] {
        let mut asked = query(true, false);
        asked.base = Some(base);
        let failure = world.run(&QueryAction::Change(asked), "en").unwrap_err();
        assert_eq!(failure.code(), ErrorCode::BaseNotFound);
    }
}

fn metrics(json: bool, level: &str) -> QueryAction {
    let mut found = query(json, false);
    found.metrics = Some(MetricsOptions {
        side: MetricsSide::Both,
        only: Vec::new(),
        level: Some(level.to_owned()),
        include_tests: false,
    });
    QueryAction::Compare(found)
}

#[test]
fn compare_metrics_answers_in_json_and_text_and_refuses_an_unknown_level() {
    let world = two_scans();
    let answer = world.json(&metrics(true, "member"));
    assert_eq!(answer["schema"], 1);
    assert_eq!(answer["level"], "member");
    assert!(answer["worse"]["items"].is_array());
    let text = world.text(&metrics(false, "type"));
    assert!(text.contains("worse"), "{text}");
    let failure = world.run(&metrics(true, "galaxy"), "en").unwrap_err();
    assert_eq!(failure.code(), ErrorCode::RequestInvalid);
}

#[test]
fn compare_metrics_prints_the_markdown_for_a_comment() {
    let world = two_scans();
    let QueryAction::Compare(mut found) = metrics(false, "member") else {
        panic!("not a compare");
    };
    found.markdown = true;
    let text = world.text(&QueryAction::Compare(found));
    assert!(text.starts_with("<!-- codeskimr-metrics -->"), "{text}");
    assert!(text.contains("metric changes from snapshot"), "{text}");
}
