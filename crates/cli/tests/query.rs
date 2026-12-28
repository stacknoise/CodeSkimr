//! The query commands: their arguments, and the JSON and text they print.

use codeskimr_cli::{
    Action, BaseArg, ChangeFilterArgs, CompareQuery, ContextQuery, CouplingQuery, ImpactQuery,
    LayersSuggestQuery, MetricsSide, ModulesQuery, Parsed, PatternsQuery, QueryAction, QueryKind,
    QueryTarget, RenameQuery, ScansQuery, SnapshotsQuery, SymbolsQuery, TestsQuery, UnusedQuery,
    UsagesQuery, change_markdown, metrics_markdown, parse, query_code_report, query_error_json,
    query_json, query_text,
};
use codeskimr_i18n::Messages;
use serde_json::{Value, json};

#[cfg(test)]
fn action(arguments: &[&str]) -> QueryAction {
    let messages = Messages::load().unwrap();
    match parse(arguments.iter().copied(), &messages, "en").unwrap() {
        Parsed::Run(invocation) => match invocation.action {
            Action::Query(query) => *query,
            other => panic!("not a query: {other:?}"),
        },
        Parsed::Display(text) => panic!("unexpected output: {text}"),
    }
}

#[test]
fn symbols_reads_its_options() {
    assert_eq!(
        action(&[
            "codeskimr",
            "symbols",
            "ord",
            "--kind",
            "class",
            "--limit",
            "5",
            "--json"
        ]),
        QueryAction::Symbols(SymbolsQuery {
            query: "ord".to_owned(),
            kind: Some("class".to_owned()),
            limit: Some(5),
            offset: None,
            target: QueryTarget {
                project: None,
                json: true
            },
        })
    );
}

#[test]
fn usages_reads_its_options() {
    assert_eq!(
        action(&[
            "codeskimr",
            "usages",
            "A.B",
            "--direction",
            "outgoing",
            "--depth",
            "2",
            "--include-tests",
            "--project",
            "7",
        ]),
        QueryAction::Usages(UsagesQuery {
            symbol: "A.B".to_owned(),
            direction: Some("outgoing".to_owned()),
            depth: Some(2),
            include_tests: true,
            limit: None,
            offset: None,
            target: QueryTarget {
                project: Some("7".to_owned()),
                json: false
            },
        })
    );
}

#[test]
fn the_list_commands_read_the_offset_of_the_next_page() {
    for (name, subject) in [("symbols", "ord"), ("usages", "A.B"), ("impact", "A.B")] {
        let parsed = action(&["codeskimr", name, subject, "--limit", "5", "--offset", "10"]);
        let found = match parsed {
            QueryAction::Symbols(SymbolsQuery { offset, .. })
            | QueryAction::Usages(UsagesQuery { offset, .. })
            | QueryAction::Impact(ImpactQuery { offset, .. }) => offset,
            other => panic!("unexpected action: {other:?}"),
        };
        assert_eq!(found, Some(10), "{name}");
    }
}

#[test]
fn impact_and_context_read_their_options() {
    assert!(matches!(
        action(&["codeskimr", "impact", "A.B", "--limit", "9"]),
        QueryAction::Impact(ImpactQuery { limit: Some(9), .. })
    ));
    assert!(matches!(
        action(&["codeskimr", "context", "A.B", "--budget", "long"]),
        QueryAction::Context(ContextQuery { budget: Some(budget), .. }) if budget == "long"
    ));
}

#[test]
fn a_direction_or_budget_outside_the_list_is_a_usage_error() {
    let messages = Messages::load().unwrap();
    for arguments in [
        ["codeskimr", "usages", "A", "--direction", "sideways"],
        ["codeskimr", "context", "A", "--budget", "huge"],
    ] {
        assert!(parse(arguments.iter().copied(), &messages, "en").is_err());
    }
}

#[test]
fn the_json_adds_the_schema_and_the_staleness_to_the_answer() {
    let text = query_json(json!({"hits": []}), Some(true)).unwrap();
    let value: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value["schema"], 1);
    assert_eq!(value["stale"], true);
    assert_eq!(value["hits"], json!([]));
    let unknown: Value = serde_json::from_str(&query_json(json!({}), None).unwrap()).unwrap();
    assert_eq!(unknown["stale"], Value::Null);
    let error: Value =
        serde_json::from_str(&query_error_json(&json!({"code": "MCP-202"}))).unwrap();
    assert_eq!(error["schema"], 1);
    assert_eq!(error["error"]["code"], "MCP-202");
    assert_eq!(query_code_report("MCP-202"), json!({"code": "MCP-202"}));
}

#[test]
fn the_text_drops_control_characters_of_names_and_says_when_nothing_was_found() {
    let messages = Messages::load().unwrap();
    let hits = json!({"hits": [{
        "id": 4, "kind": "class", "path": "a.cs", "qualified_name": "App.\u{1b}[31mOrder"
    }]});
    let text = query_text(&messages, "en", QueryKind::Symbols, (&hits, None)).unwrap();
    assert!(!text.contains('\u{1b}'));
    assert!(text.contains("App. [31mOrder"));
    let none = query_text(
        &messages,
        "de",
        QueryKind::Symbols,
        (&json!({"hits": []}), None),
    );
    assert_eq!(none.unwrap(), "Nichts gefunden.");
}

#[test]
fn unused_reads_its_options_and_refuses_values_outside_its_lists() {
    assert_eq!(
        action(&[
            "codeskimr",
            "unused",
            "--kind",
            "functions",
            "--language",
            "csharp",
            "--assessment",
            "likely",
            "--reason",
            "private",
            "--include-tests",
            "--limit",
            "3",
        ]),
        QueryAction::Unused(UnusedQuery {
            kind: Some("functions".to_owned()),
            language: Some("csharp".to_owned()),
            assessment: Some("likely".to_owned()),
            reason: Some("private".to_owned()),
            include_tests: true,
            limit: Some(3),
            offset: None,
            target: QueryTarget::default(),
        })
    );
    let messages = Messages::load().unwrap();
    for arguments in [
        ["codeskimr", "unused", "--assessment", "dead"],
        ["codeskimr", "unused", "--reason", "dead"],
        ["codeskimr", "unused", "--kind", "everything"],
    ] {
        assert!(parse(arguments.iter().copied(), &messages, "en").is_err());
    }
}

#[test]
fn tests_reads_its_options_and_refuses_a_filter_outside_its_list() {
    assert_eq!(
        action(&[
            "codeskimr",
            "tests",
            "--symbol",
            "Demo.Shop.Total",
            "--filter",
            "not_reached",
            "--visibility",
            "public",
            "--only-checked",
            "--limit",
            "5",
        ]),
        QueryAction::Tests(TestsQuery {
            symbol: Some("Demo.Shop.Total".to_owned()),
            filter: Some("not_reached".to_owned()),
            visibility: Some("public".to_owned()),
            language: None,
            only_checked: true,
            sort: None,
            descending: false,
            limit: Some(5),
            offset: None,
            target: QueryTarget::default(),
        })
    );
    let messages = Messages::load().unwrap();
    let wrong = ["codeskimr", "tests", "--filter", "everything"];
    assert!(parse(wrong.iter().copied(), &messages, "en").is_err());
}

#[test]
fn the_text_of_tests_names_the_distance_and_the_state() {
    let messages = Messages::load().unwrap();
    let list = json!({
        "totals": {"symbols": 7, "not_reached": 1, "indirect": 2, "tests": 4},
        "symbols": [{
            "kind": "method", "qualified_name": "Demo.Shop.Orphan", "path": "Shop.cs",
            "reach": "not_reached"
        }]
    });
    let text = query_text(&messages, "en", QueryKind::Tests, (&list, None)).unwrap();
    assert!(
        text.contains("7 callables, 1 not reached by any test, 2 only indirectly, 4 tests"),
        "{text}"
    );
    assert!(
        text.contains("Demo.Shop.Orphan  Shop.cs  (not_reached)"),
        "{text}"
    );
    let one = json!({"tests": [{
        "qualified_name": "ShopTests.Total", "path": "ShopTests.cs", "distance": 3, "checked": true
    }]});
    let text = query_text(&messages, "de", QueryKind::Tests, (&one, None)).unwrap();
    assert!(
        text.contains("ShopTests.Total  ShopTests.cs  (3 Schritte, geprüft: true)"),
        "{text}"
    );
}

#[test]
fn unused_accepts_the_reason_tested_only() {
    assert_eq!(
        action(&["codeskimr", "unused", "--reason", "tested_only"]),
        QueryAction::Unused(UnusedQuery {
            kind: None,
            language: None,
            assessment: None,
            reason: Some("tested_only".to_owned()),
            include_tests: false,
            limit: None,
            offset: None,
            target: QueryTarget::default(),
        })
    );
}

#[test]
fn the_text_of_unused_names_the_reason_and_lists_what_the_exception_list_left_out() {
    let messages = Messages::load().unwrap();
    let answer = json!({
        "counts": {"left_out": 1},
        "unused": [{
            "kind": "function", "qualified_name": "Demo.Shop.Hidden", "path": "Shop.cs",
            "assessment": "likely", "reason": "private"
        }],
        "left_out": [{
            "kind": "function", "qualified_name": "Demo.Shop.Migrate", "path": "Shop.cs",
            "rule": {"reason": "called by the migration tool"}
        }]
    });
    let text = query_text(&messages, "en", QueryKind::Unused, (&answer, None)).unwrap();
    assert!(
        text.contains("Demo.Shop.Hidden  Shop.cs  (likely, private)"),
        "{text}"
    );
    assert!(
        text.contains("Left out by the exception list (1 of 1):"),
        "{text}"
    );
    assert!(
        text.contains("because: called by the migration tool"),
        "{text}"
    );
    let none = query_text(&messages, "de", QueryKind::Unused, (&json!({}), None));
    assert_eq!(none.unwrap(), "Nichts gefunden.");
}

#[test]
fn preview_rename_takes_the_symbol_and_the_new_name_and_both_are_required() {
    assert_eq!(
        action(&[
            "codeskimr",
            "preview-rename",
            "Shop.Order.Place",
            "Submit",
            "--limit",
            "5"
        ]),
        QueryAction::Rename(RenameQuery {
            symbol: "Shop.Order.Place".to_owned(),
            new_name: "Submit".to_owned(),
            limit: Some(5),
            offset: None,
            target: QueryTarget::default(),
        })
    );
    let messages = Messages::load().unwrap();
    for arguments in [
        vec!["codeskimr", "preview-rename"],
        vec!["codeskimr", "preview-rename", "Shop.Order.Place"],
    ] {
        assert!(parse(arguments.iter().copied(), &messages, "en").is_err());
    }
}

#[test]
fn the_text_of_a_rename_preview_says_what_it_cannot_see() {
    let messages = Messages::load().unwrap();
    let answer = json!({
        "symbol": {"qualified_name": "Shop.Order.Place"},
        "new_name": "Submit",
        "public_interface": true,
        "sites": {"total": 2, "files": 2, "verified": 1, "items": [
            {"kind": "declaration", "path": "Order.cs", "line": 5, "column": 3,
             "code": "public void Place() {"},
            {"kind": "usage", "path": "Api.cs", "line": 41, "column": 9,
             "confidence": "certain", "from": {"qualified_name": "Shop.Api.Post"},
             "code": "order.Place();"}
        ]},
        "conflicts": [{"kind": "method", "qualified_name": "Shop.Order.Submit",
                       "path": "Order.cs", "same_signature": true}],
        "text_hits": {"searched": true, "total": 1, "items": [
            {"path": "appsettings.json", "line": 18, "kind": "configuration", "text": "\"Place\""}
        ]}
    });
    let text = query_text(&messages, "en", QueryKind::Rename, (&answer, None)).unwrap();
    for expected in [
        "Rename preview: Shop.Order.Place -> Submit. CodeSkimr changes nothing.",
        "Places that would have to change: 2 in 2 files (1 checked by the indexer)",
        "Order.cs:5:3  declaration",
        "Api.cs:41:9",
        "    public void Place() {",
        "    order.Place();",
        "Name conflicts (1 of 1):",
        "same signature: the two clash",
        "appsettings.json:18  configuration",
        "The symbol is public.",
        "does not say whether the code compiles",
    ] {
        assert!(text.contains(expected), "{expected}: {text}");
    }
    let unsearched = json!({"sites": {}, "text_hits": {"searched": false}});
    let text = query_text(&messages, "de", QueryKind::Rename, (&unsearched, None)).unwrap();
    assert!(text.contains("nicht nach Text durchsucht"), "{text}");
}

fn scans_target(project: Option<&str>, json: bool) -> QueryTarget {
    QueryTarget {
        project: project.map(str::to_owned),
        json,
    }
}

#[test]
fn scans_takes_the_project_as_its_first_argument() {
    assert_eq!(
        action(&["codeskimr", "scans", "shop", "--json"]),
        QueryAction::Scans(ScansQuery {
            target: scans_target(Some("shop"), true),
        })
    );
    assert_eq!(
        action(&["codeskimr", "scans"]),
        QueryAction::Scans(ScansQuery {
            target: scans_target(None, false),
        })
    );
}

#[test]
fn snapshots_takes_the_project_as_its_first_argument() {
    assert_eq!(
        action(&["codeskimr", "snapshots", "shop", "--json"]),
        QueryAction::Snapshots(SnapshotsQuery {
            target: scans_target(Some("shop"), true),
        })
    );
    assert_eq!(
        action(&["codeskimr", "snapshots"]),
        QueryAction::Snapshots(SnapshotsQuery {
            target: scans_target(None, false),
        })
    );
}

#[test]
fn drift_reads_the_window_and_the_grouping_and_refuses_another_grouping() {
    let QueryAction::Drift(query) = action(&[
        "codeskimr",
        "drift",
        "shop",
        "--window",
        "90",
        "--group",
        "week",
        "--json",
    ]) else {
        panic!("not a drift");
    };
    assert_eq!(query.window_days, Some(90));
    assert_eq!(query.grouping.as_deref(), Some("week"));
    assert_eq!(query.target, scans_target(Some("shop"), true));
    let QueryAction::Drift(plain) = action(&["codeskimr", "drift"]) else {
        panic!("not a drift");
    };
    assert_eq!((plain.window_days, plain.grouping), (None, None));
    let messages = Messages::load().unwrap();
    let wrong = parse(["codeskimr", "drift", "--group", "year"], &messages, "en");
    assert!(wrong.is_err(), "a grouping that does not exist is refused");
}

/// A drift answer with two rows, a gap, and a marker of each kind.
fn drift_answer() -> Value {
    json!({
        "schema": 1, "grouping": "scan", "scans": 5, "first_at": 1_700_000_000,
        "series": [],
        "markers": [
            {"at": 1_700_000_100, "kind": "program_version", "program_version": "1.2.0"},
            {"at": 1_700_000_200, "kind": "rules_changed", "program_version": null}
        ],
        "rows": [
            {"figure": "layer_violations_new", "now": 5, "days_30": 12, "days_180": null,
             "verdict": "better"},
            {"figure": "module_cycles", "now": null, "days_30": null, "days_180": null,
             "verdict": "unknown"}
        ]
    })
}

#[test]
fn the_drift_text_has_the_table_the_markers_and_a_gap_sign() {
    let answer = drift_answer();
    let messages = Messages::load().unwrap();
    let text = query_text(&messages, "en", QueryKind::Drift, (&answer, None)).unwrap();
    assert!(text.contains("5 scans in the window"), "{text}");
    assert!(
        text.contains("Layer violations (new): now 5, 30 days ago 12, 6 months ago -  better"),
        "{text}"
    );
    assert!(text.contains("Cycles between modules: now -"), "{text}");
    assert!(text.contains("new program version 1.2.0"), "{text}");
    assert!(text.contains("layers, rules or baseline changed"), "{text}");
    let german = query_text(&messages, "de", QueryKind::Drift, (&answer, None)).unwrap();
    assert!(
        german.contains("Schichtverstöße (neu): jetzt 5"),
        "{german}"
    );
    assert!(german.contains("neue Programmversion 1.2.0"), "{german}");
    let none = query_text(
        &messages,
        "en",
        QueryKind::Drift,
        (&json!({"first_at": null}), None),
    )
    .unwrap();
    assert!(
        none.starts_with("The project has no scan with figures yet."),
        "{none}"
    );
}

#[test]
fn a_repeated_target_names_several_snapshots_of_one_target() {
    let QueryAction::Compare(query) = action(&[
        "codeskimr",
        "compare",
        "shop",
        "--base",
        "4",
        "--target",
        "9",
        "--target",
        "7",
    ]) else {
        panic!("compare expected");
    };
    assert_eq!((query.newer, query.more_newer), (Some(9), vec![7]));
}

#[test]
fn in_between_is_a_flag_of_compare_and_change() {
    let QueryAction::Compare(query) = action(&[
        "codeskimr",
        "compare",
        "--target",
        "9",
        "--target",
        "7",
        "--in-between",
    ]) else {
        panic!("compare expected");
    };
    assert!(query.filter.in_between);
    let QueryAction::Change(plain) = action(&["codeskimr", "change"]) else {
        panic!("change expected");
    };
    assert!(!plain.filter.in_between);
}

#[test]
fn change_takes_a_repeated_target_too() {
    let QueryAction::Change(query) =
        action(&["codeskimr", "change", "--target", "9", "--target", "7"])
    else {
        panic!("change expected");
    };
    assert_eq!((query.newer, query.more_newer), (Some(9), vec![7]));
}

#[test]
fn compare_and_change_read_the_two_scans() {
    let expected = CompareQuery {
        filter: ChangeFilterArgs::default(),
        base: Some(BaseArg::Snapshot(4)),
        newer: Some(9),
        more_newer: Vec::new(),
        markdown: false,
        metrics: None,
        target: scans_target(Some("shop"), false),
    };
    let arguments = ["shop", "--base", "4", "--target", "9"];
    assert_eq!(
        action(&[
            "codeskimr",
            "compare",
            arguments[0],
            arguments[1],
            arguments[2],
            arguments[3],
            arguments[4]
        ]),
        QueryAction::Compare(expected.clone())
    );
    assert_eq!(
        action(&[
            "codeskimr",
            "change",
            arguments[0],
            arguments[1],
            arguments[2],
            arguments[3],
            arguments[4]
        ]),
        QueryAction::Change(expected)
    );
}

#[test]
fn a_base_is_a_snapshot_a_tag_a_commit_or_a_branch() {
    let base = |text: &str| match action(&["codeskimr", "change", "shop", "--base", text]) {
        QueryAction::Change(query) => query.base,
        other => panic!("{other:?}"),
    };
    assert_eq!(base("7"), Some(BaseArg::Snapshot(7)));
    assert_eq!(base("tag:v1.0"), Some(BaseArg::Tag("v1.0".to_owned())));
    assert_eq!(
        base("commit:3fa9c21"),
        Some(BaseArg::Commit("3fa9c21".to_owned()))
    );
    assert_eq!(
        base("branch:main"),
        Some(BaseArg::Branch("main".to_owned()))
    );
    assert_eq!(
        base("release:v1.0.0"),
        Some(BaseArg::Release("v1.0.0".to_owned()))
    );
    assert!(BaseArg::parse("v1.0").is_err());
}

#[test]
fn change_without_options_takes_the_newest_scan_and_the_one_before() {
    assert_eq!(
        action(&["codeskimr", "change"]),
        QueryAction::Change(CompareQuery {
            filter: ChangeFilterArgs::default(),
            base: None,
            newer: None,
            more_newer: Vec::new(),
            markdown: false,
            metrics: None,
            target: scans_target(None, false),
        })
    );
}

#[test]
fn markdown_is_a_flag_of_change_that_excludes_json() {
    let QueryAction::Change(query) = action(&["codeskimr", "change", "--markdown"]) else {
        panic!("not a change");
    };
    assert!(query.markdown);
    let messages = Messages::load().unwrap();
    let both = parse(
        ["codeskimr", "change", "--markdown", "--json"],
        &messages,
        "en",
    );
    assert!(both.is_err(), "--json and --markdown exclude each other");
    let compare = parse(["codeskimr", "compare", "--markdown"], &messages, "en");
    assert!(compare.is_err(), "only change prints Markdown");
}

#[test]
fn a_name_cannot_break_out_of_the_code_span_of_the_markdown() {
    let answer = json!({
        "base": {"snapshot": 1}, "target": {"snapshot": 2},
        "summary": {"changed_symbols": 1, "public_symbols": 0, "usages_certain": 1,
                    "usages_probable": 0, "usages_not_touched": 1},
        "is_cut": true,
        "impact": {"items": [{
            "symbol": {"qualified_name": "A.`evil`\n# heading"},
            "cause": "removed",
            "usages": {"items": [{
                "from": {"qualified_name": "B.run"},
                "path": "b.cs", "line": 3, "kind": "call", "status": "not_touched"
            }]}
        }]},
    });
    let messages = Messages::load().unwrap();
    let markdown = change_markdown(&messages, "en", &answer).unwrap();
    let item = markdown
        .lines()
        .find(|line| line.starts_with("- [ ] "))
        .unwrap();
    assert!(item.contains("`A.'evil' # heading`"), "{item}");
    assert!(
        markdown.contains("cut to the configured limit"),
        "{markdown}"
    );
    assert_eq!(markdown.lines().next(), Some("<!-- codeskimr-change -->"));
}

/// An answer with one sure and one probable open place, as `scans.impact` has it.
fn answer_with_a_probable_open_place() -> serde_json::Value {
    let usage = |line: u32, confidence: &str| {
        json!({"from": {"qualified_name": "B.run"}, "path": "b.cs", "line": line,
               "kind": "call", "confidence": confidence, "status": "not_touched"})
    };
    json!({
        "base": {"snapshot": 1}, "target": {"snapshot": 2},
        "summary": {"changed_symbols": 1, "public_symbols": 0, "usages_certain": 1,
                    "usages_probable": 1, "usages_not_touched": 2,
                    "usages_not_touched_probable": 1},
        "impact": {"items": [{
            "symbol": {"qualified_name": "A.run"}, "cause": "removed",
            "usages": {"items": [usage(3, "certain"), usage(9, "probable")]}
        }]},
    })
}

#[test]
fn the_markdown_counts_sure_and_probable_open_places_apart() {
    let messages = Messages::load().unwrap();
    let answer = answer_with_a_probable_open_place();
    let markdown = change_markdown(&messages, "en", &answer).unwrap();
    assert!(
        markdown.contains("- Not touched: 1 sure, 1 probable"),
        "{markdown}"
    );
    let items: Vec<&str> = markdown
        .lines()
        .filter(|line| line.starts_with("- [ ] "))
        .collect();
    assert_eq!(items.len(), 2);
    assert!(!items[0].contains("probable"), "{}", items[0]);
    assert!(items[1].contains("probable"), "{}", items[1]);
    let german = change_markdown(&messages, "de", &answer).unwrap();
    assert!(
        german.contains("- Nicht angefasst: 1 sicher, 1 wahrscheinlich"),
        "{german}"
    );
}

#[test]
fn modules_reads_the_depth_the_limit_and_the_output() {
    assert_eq!(
        action(&[
            "codeskimr",
            "modules",
            "--depth",
            "2",
            "--limit",
            "20",
            "--json"
        ]),
        QueryAction::Modules(ModulesQuery {
            depth: Some(2),
            limit: Some(20),
            offset: None,
            from: None,
            to: None,
            target: QueryTarget {
                project: None,
                json: true
            },
        })
    );
}

#[test]
fn modules_reads_the_two_modules_of_a_dependency_and_wants_both() {
    let QueryAction::Modules(query) = action(&[
        "codeskimr",
        "modules",
        "--from",
        "App.Web",
        "--to",
        "App.Domain",
    ]) else {
        unreachable!("a modules command")
    };
    assert_eq!(query.from.as_deref(), Some("App.Web"));
    assert_eq!(query.to.as_deref(), Some("App.Domain"));
    let messages = Messages::load().unwrap();
    let alone = parse(
        ["codeskimr", "modules", "--from", "App.Web"],
        &messages,
        "en",
    );
    assert!(alone.is_err());
}

#[test]
fn the_text_of_the_places_of_a_dependency_lists_file_line_and_symbols_in_both_languages() {
    let messages = Messages::load().unwrap();
    let answer = json!({
        "level": "module", "from": "App.Web", "to": "App.Domain", "total": 3,
        "places": [
            {"path": "web/Page.cs", "line": 8, "from": "App.Web.Page.Show", "to": "App.Domain.Invoice.Total"},
            {"path": "web/Page.cs", "line": 20, "from": "App.Web.Page.Show", "to": "App.Domain.Invoice.Pay"}
        ]
    });
    let english = query_text(&messages, "en", QueryKind::Modules, (&answer, None)).unwrap();
    assert!(
        english.contains("Places of App.Web -> App.Domain: 2 of 3 shown."),
        "{english}"
    );
    assert!(
        english.contains("web/Page.cs:8  App.Web.Page.Show -> App.Domain.Invoice.Total"),
        "{english}"
    );
    let german = query_text(&messages, "de", QueryKind::Modules, (&answer, None)).unwrap();
    assert!(
        german.contains("Stellen von App.Web -> App.Domain: 2 von 3 gezeigt."),
        "{german}"
    );
    let none = json!({"from": "A", "to": "B", "total": 0, "places": []});
    let empty = query_text(&messages, "en", QueryKind::Modules, (&none, None)).unwrap();
    assert_eq!(empty, "No places of A -> B found.");
}

fn module_answer() -> Value {
    json!({
        "level": "module",
        "total": 3,
        "modules": [
            {"name": "App.Domain", "layer": "Domain", "incoming": 11, "outgoing": 2,
             "stability": 154, "types": 2, "in_cycle": true, "violations": 0},
            {"name": "App.Web", "layer": null, "incoming": 0, "outgoing": 7,
             "stability": 1000, "types": 1, "in_cycle": false, "violations": 1},
            {"name": "App.Lonely", "layer": null, "incoming": 0, "outgoing": 0,
             "stability": null, "types": 1, "in_cycle": false, "violations": 0}
        ],
        "cycles": [{
            "modules": ["App.Domain", "App.Application"],
            "edges": [],
            "resolution": [{"from": "App.Domain", "to": "App.Application", "count": 1}]
        }],
        "violations": [{
            "edge": {"from": "App.Web", "to": "App.Domain", "count": 4},
            "from_layer": "Web", "to_layer": "Domain"
        }],
        "risks": [{
            "module": "App.Domain", "incoming": 11, "stability": 154,
            "depends_on": "App.Web", "depends_on_stability": 1000
        }]
    })
}

#[test]
fn the_text_of_modules_names_rings_violations_and_risks_in_both_languages() {
    let messages = Messages::load().unwrap();
    let answer = module_answer();
    let english = query_text(&messages, "en", QueryKind::Modules, (&answer, None)).unwrap();
    assert!(english.contains("App.Domain [Domain]"), "{english}");
    assert!(english.contains("stability 0.15"), "{english}");
    assert!(english.contains("stability none"), "{english}");
    assert!(english.contains("in a cycle"), "{english}");
    assert!(
        english.contains("2 modules in a ring: App.Domain -> App.Application"),
        "{english}"
    );
    assert!(
        english.contains("Ending it takes away App.Domain -> App.Application (1 place)"),
        "{english}"
    );
    assert!(
        english.contains("App.Web (Web) -> App.Domain (Domain): 4 places"),
        "{english}"
    );
    assert!(english.contains("is used in 11 places"), "{english}");
    let german = query_text(&messages, "de", QueryKind::Modules, (&answer, None)).unwrap();
    assert!(german.contains("Stabilität 0,15"), "{german}");
    assert!(german.contains("im Zyklus"), "{german}");
    assert!(german.contains("1 Stelle"), "{german}");
}

#[test]
fn the_text_of_modules_rounds_the_stability_like_the_ui() {
    let messages = Messages::load().unwrap();
    let mut answer = module_answer();
    answer["modules"][0]["stability"] = json!(995);
    answer["modules"][1]["stability"] = json!(999);
    let english = query_text(&messages, "en", QueryKind::Modules, (&answer, None)).unwrap();
    assert!(english.contains("stability 1.00"), "{english}");
    assert!(!english.contains("stability 0.99"), "{english}");
    let german = query_text(&messages, "de", QueryKind::Modules, (&answer, None)).unwrap();
    assert!(german.contains("Stabilität 1,00"), "{german}");
}

#[test]
fn the_text_of_modules_says_when_there_are_none() {
    let messages = Messages::load().unwrap();
    let none = json!({"modules": [], "total": 0});
    let text = query_text(&messages, "en", QueryKind::Modules, (&none, None)).unwrap();
    assert_eq!(text, "No modules found.");
}

#[test]
fn the_scan_list_names_how_long_each_step_of_saving_took() {
    let answer = json!({
        "keep": 5, "average_ms": 900,
        "scans": [{
            "snapshot": 3, "created": 1_700_000_000, "mode": "full", "files": 4,
            "files_changed": 4, "duration_ms": 900, "commit": null,
            "steps": [
                {"step": "references", "duration_ms": 120},
                {"step": "reference_indexes", "duration_ms": 640}
            ]
        }, {
            "snapshot": 3, "created": 1_700_000_100, "mode": "incremental", "files": 4,
            "files_changed": 0, "duration_ms": 10, "commit": null, "steps": []
        }],
    });
    let messages = Messages::load().unwrap();
    let text = query_text(&messages, "en", QueryKind::Scans, (&answer, None)).unwrap();
    assert!(
        text.contains("Saving took: references 120 ms, reference_indexes 640 ms"),
        "{text}"
    );
    assert_eq!(text.matches("Saving took").count(), 1, "{text}");
}

#[test]
fn the_snapshot_list_names_the_confirming_scans_the_languages_and_the_steps() {
    let answer = json!({
        "snapshots": [{
            "snapshot": 3, "scan": 7, "created": 1_700_000_000, "mode": "full", "files": 4,
            "symbols": 12, "files_changed": null, "confirmed": 2, "commit": "abc",
            "steps": [{"step": "references", "duration_ms": 120}],
            "languages": [
                {"language": "rust", "files": 3, "loc": 200, "symbols": 10},
                {"language": "toml", "files": 1, "loc": 8, "symbols": 2}
            ]
        }],
    });
    let messages = Messages::load().unwrap();
    let text = query_text(&messages, "en", QueryKind::Snapshots, (&answer, None)).unwrap();
    assert!(text.contains("1 kept"), "{text}");
    assert!(text.contains("12 symbols"), "{text}");
    assert!(text.contains("confirmed by 2 scans"), "{text}");
    assert!(
        text.contains("Languages: rust 3 files, 200 lines, toml 1 files, 8 lines"),
        "{text}"
    );
    assert!(text.contains("Saving took: references 120 ms"), "{text}");
    let german = query_text(&messages, "de", QueryKind::Snapshots, (&answer, None)).unwrap();
    assert!(german.contains("von 2 Scans bestätigt"), "{german}");
    let none = query_text(
        &messages,
        "en",
        QueryKind::Snapshots,
        (&json!({"snapshots": []}), None),
    )
    .unwrap();
    assert_eq!(none, "The project has no snapshot yet.");
}

#[test]
fn compare_metrics_reads_the_side_the_level_and_the_metrics() {
    let QueryAction::Compare(query) = action(&[
        "codeskimr",
        "compare",
        "--metrics",
        "--worse",
        "--level",
        "type",
        "--metric",
        "cc",
        "--metric",
        "mi",
    ]) else {
        panic!("not a compare");
    };
    let options = query.metrics.unwrap();
    assert_eq!(options.side, MetricsSide::Worse);
    assert_eq!(options.level.as_deref(), Some("type"));
    assert_eq!(options.only, vec!["cc".to_owned(), "mi".to_owned()]);
    let QueryAction::Compare(plain) = action(&["codeskimr", "compare"]) else {
        panic!("not a compare");
    };
    assert!(plain.metrics.is_none());
}

fn metrics_answer() -> Value {
    json!({
        "level": "member", "looked_at": 12, "is_cut": false,
        "base": {"snapshot": 1, "created": 1_700_000_000},
        "target": {"snapshot": 2, "created": 1_700_000_100},
        "worse": {"total": 1, "is_cut": false, "items": [{
            "name": "Demo.Big.Run", "kind": "method", "path": "Big.cs", "verdict": "worse",
            "crosses": true,
            "moves": [{"metric": "cc", "from": 6.0, "to": 14.5, "direction": "worse",
                       "crossing": "into_poor"}]
        }]},
        "better": {"total": 0, "is_cut": false, "items": []},
    })
}

#[test]
fn the_text_of_compare_metrics_lists_the_moves_and_the_crossing() {
    let messages = Messages::load().unwrap();
    let kind = QueryKind::Metrics {
        worse: true,
        better: true,
    };
    let text = query_text(&messages, "en", kind, (&metrics_answer(), None)).unwrap();
    assert!(text.contains("1 worse, 0 better"), "{text}");
    assert!(text.contains("Demo.Big.Run"), "{text}");
    assert!(
        text.contains("complexity 6 -> 14.5 (now rated poor)"),
        "{text}"
    );
    let german = query_text(&messages, "de", kind, (&metrics_answer(), None)).unwrap();
    assert!(german.contains("Demo.Big.Run"), "{german}");
}

#[test]
fn compare_metrics_says_when_nothing_moved_by_its_threshold() {
    let messages = Messages::load().unwrap();
    let mut answer = metrics_answer();
    answer["worse"] = json!({"total": 0, "is_cut": false, "items": []});
    let kind = QueryKind::Metrics {
        worse: true,
        better: true,
    };
    let text = query_text(&messages, "en", kind, (&answer, None)).unwrap();
    assert!(text.contains("No object moved"), "{text}");
}

#[test]
fn the_markdown_of_compare_metrics_has_the_marker_the_counts_and_the_moves() {
    let messages = Messages::load().unwrap();
    let text = metrics_markdown(&messages, "en", &metrics_answer(), (true, true)).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "<!-- codeskimr-metrics -->");
    assert!(text.contains("- Got worse: 1, got better: 0"), "{text}");
    assert!(text.contains("### Got worse (1 of 1)"), "{text}");
    assert!(
        text.contains("`Demo.Big.Run` (`Big.cs`): complexity 6 -> 14.5 (now rated poor)"),
        "{text}"
    );
    assert!(!text.contains("### Got better"), "{text}");
    let only_better = metrics_markdown(&messages, "de", &metrics_answer(), (false, true)).unwrap();
    assert!(only_better.contains("Kein Objekt"), "{only_better}");
}

#[test]
fn markdown_is_a_flag_of_compare_metrics_that_needs_it_and_excludes_json() {
    let QueryAction::Compare(query) = action(&["codeskimr", "compare", "--metrics", "--markdown"])
    else {
        panic!("not a compare");
    };
    assert!(query.markdown);
    let messages = Messages::load().unwrap();
    let without: &[&str] = &["codeskimr", "compare", "--markdown"];
    let with_json: &[&str] = &["codeskimr", "compare", "--metrics", "--markdown", "--json"];
    for bad in [without, with_json] {
        assert!(parse(bad.iter().copied(), &messages, "en").is_err());
    }
}

#[test]
fn the_filter_of_change_is_read_from_its_options() {
    let QueryAction::Change(query) = action(&[
        "codeskimr",
        "change",
        "--match",
        "Pay",
        "--cause",
        "removed",
        "--kind",
        "method",
        "--public",
        "--only-open",
    ]) else {
        panic!("expected the query command change");
    };
    assert_eq!(
        query.filter,
        ChangeFilterArgs {
            name: Some("Pay".to_owned()),
            cause: Some("removed".to_owned()),
            kind: Some("method".to_owned()),
            public_only: true,
            only_open: true,
            in_between: false,
        }
    );
}

#[test]
fn an_unknown_cause_is_refused_by_the_parser() {
    let messages = Messages::load().unwrap();
    let arguments = ["codeskimr", "change", "--cause", "vanished"];
    assert!(parse(arguments.iter().copied(), &messages, "en").is_err());
}

#[test]
fn the_text_of_usages_lists_the_bridge_uses_under_the_usages() {
    let messages = Messages::load().unwrap();
    let via_bridge = json!({"total": 3, "usages": [{
        "origin": "bridge", "certainty": "declared", "rule": "orders-route", "kind": "route",
        "contract": "GET /orders/{id}", "path": "web/orders.ts",
        "other": {"id": 9, "qualified_name": "client.getOrder", "kind": "function"}
    }], "notices": []});
    let only_bridge = json!({"usages": [], "via_bridge": via_bridge});
    let text = query_text(&messages, "en", QueryKind::Usages, (&only_bridge, None)).unwrap();
    assert!(text.contains("(1 of 3)"), "{text}");
    assert!(
        text.contains("web/orders.ts  function client.getOrder  rule orders-route"),
        "{text}"
    );
    assert!(!text.contains("Nothing found."), "{text}");
    let none = json!({"usages": [], "via_bridge": {"total": 0, "usages": [], "notices": []}});
    let text = query_text(&messages, "en", QueryKind::Usages, (&none, None)).unwrap();
    assert_eq!(text, "Nothing found.");
}

#[test]
fn layers_suggest_reads_the_limit_the_writing_and_the_confirmation() {
    assert_eq!(
        action(&[
            "codeskimr",
            "layers",
            "suggest",
            "--max-layers",
            "4",
            "--write",
            "--yes",
            "--json"
        ]),
        QueryAction::LayersSuggest(LayersSuggestQuery {
            max_layers: Some(4),
            write: true,
            confirmed: true,
            target: QueryTarget {
                project: None,
                json: true
            },
        })
    );
}

#[test]
fn layers_suggest_wants_the_writing_for_the_confirmation_and_a_command() {
    let messages = Messages::load().unwrap();
    for arguments in [
        vec!["codeskimr", "layers", "suggest", "--yes"],
        vec!["codeskimr", "layers"],
    ] {
        assert!(parse(arguments, &messages, "en").is_err());
    }
}

#[test]
fn patterns_reads_its_options() {
    assert_eq!(
        action(&[
            "codeskimr",
            "patterns",
            "--pattern",
            "observer",
            "--certainty",
            "probable",
            "--limit",
            "7",
            "--json"
        ]),
        QueryAction::Patterns(PatternsQuery {
            pattern: Some("observer".to_owned()),
            certainty: Some("probable".to_owned()),
            sort: None,
            descending: false,
            limit: Some(7),
            offset: None,
            target: QueryTarget {
                project: None,
                json: true
            },
        })
    );
}

#[test]
fn patterns_reads_the_column_and_the_direction_of_its_sort() {
    let QueryAction::Patterns(query) =
        action(&["codeskimr", "patterns", "--sort", "role", "--descending"])
    else {
        panic!("not the command patterns");
    };
    assert_eq!(
        (query.sort, query.descending),
        (Some("role".to_owned()), true)
    );
}

#[test]
fn patterns_refuses_an_unknown_certainty_or_column_and_a_direction_without_a_sort() {
    let messages = Messages::load().unwrap();
    let refused = |extra: &[&str]| {
        let arguments = ["codeskimr", "patterns"]
            .into_iter()
            .chain(extra.iter().copied());
        parse(arguments, &messages, "en").is_err()
    };
    assert_eq!(
        (
            refused(&["--certainty", "sure"]),
            refused(&["--sort", "nonsense"]),
            refused(&["--descending"]),
        ),
        (true, true, true)
    );
}

#[test]
fn coupling_reads_its_options() {
    assert_eq!(
        action(&[
            "codeskimr",
            "coupling",
            "--min-shared",
            "8",
            "--hidden",
            "--limit",
            "5",
            "--json"
        ]),
        QueryAction::Coupling(CouplingQuery {
            min_shared: Some(8),
            hidden: true,
            limit: Some(5),
            offset: None,
            target: QueryTarget {
                project: None,
                json: true
            },
        })
    );
}

#[test]
fn the_text_of_coupling_lists_the_pairs_and_the_scans_it_read() {
    let messages = Messages::load().unwrap();
    let answer = json!({
        "total": 1, "scans": 90, "skipped": 4,
        "pairs": [{"a": "src/Order.cs", "b": "src/Invoice.cs", "shared": 37,
            "coupling": 86, "hidden": true}]
    });
    let text = query_text(&messages, "en", QueryKind::Coupling, (&answer, None)).unwrap();
    assert!(text.contains("One pair of files"), "{text}");
    assert!(
        text.contains("src/Order.cs  src/Invoice.cs  37 shared scans  86 %  (hidden: no dependency in the code)"),
        "{text}"
    );
    assert!(text.contains("90 scans read, 4 skipped"), "{text}");
    let none = query_text(&messages, "de", QueryKind::Coupling, (&json!({}), None)).unwrap();
    assert!(none.contains("Kein Dateipaar"), "{none}");
}

#[test]
fn compare_symbols_reads_an_id_a_qualified_name_and_a_place() {
    use codeskimr_cli::{CompareSymbolsQuery, SideArg};
    let expected = CompareSymbolsQuery {
        target: scans_target(Some("shop"), true),
        left: SideArg::Symbol(12),
        right: SideArg::Place {
            path: "src/Cart.cs".to_owned(),
            first_line: 10,
            last_line: 24,
        },
        ignore_whitespace: true,
    };
    assert_eq!(
        action(&[
            "codeskimr",
            "compare-symbols",
            "12",
            "src/Cart.cs:10-24",
            "--project",
            "shop",
            "--ignore-whitespace",
            "--json",
        ]),
        QueryAction::CompareSymbols(expected)
    );
}

#[test]
fn path_reads_both_ends_the_depth_and_the_number_of_paths() {
    use codeskimr_cli::PathQuery;
    let expected = PathQuery {
        from: "Shop.Cart.Add".to_owned(),
        to: "7".to_owned(),
        depth: Some(5),
        paths: Some(2),
        include_tests: true,
        target: scans_target(Some("shop"), true),
    };
    assert_eq!(
        action(&[
            "codeskimr",
            "path",
            "--from",
            "Shop.Cart.Add",
            "--to",
            "7",
            "--depth",
            "5",
            "--paths",
            "2",
            "--include-tests",
            "--project",
            "shop",
            "--json",
        ]),
        QueryAction::Path(expected)
    );
}

#[test]
fn the_text_of_patterns_lists_the_places_and_says_what_it_did_not_judge() {
    let messages = Messages::load().unwrap();
    let answer = json!({
        "total": 1, "left_out": 4, "not_judged": ["abap", "go"],
        "places": [{
            "pattern": "observer", "role": "holder", "qualified_name": "Demo.EventBus",
            "path": "src/bus.ts", "certainty": "probable"
        }]
    });
    let text = query_text(&messages, "en", QueryKind::Patterns, (&answer, None)).unwrap();
    assert!(text.contains("One place of a design pattern"), "{text}");
    assert!(
        text.contains("observer  holder  Demo.EventBus  src/bus.ts  (probable)"),
        "{text}"
    );
    assert!(text.contains("4 more places are not listed"), "{text}");
    assert!(
        text.contains("Not judged for these languages: abap, go."),
        "{text}"
    );
    let none = query_text(&messages, "de", QueryKind::Patterns, (&json!({}), None)).unwrap();
    assert!(none.contains("Kein Entwurfsmuster gefunden."), "{none}");
}

#[test]
fn a_side_that_is_no_id_and_no_place_is_a_qualified_name() {
    use codeskimr_cli::{SideArg, parse_side};
    assert_eq!(
        parse_side("Shop::Cart::total"),
        SideArg::Name("Shop::Cart::total".to_owned())
    );
    assert_eq!(
        parse_side("src/a.rs:7"),
        SideArg::Place {
            path: "src/a.rs".to_owned(),
            first_line: 7,
            last_line: 7
        }
    );
    assert_eq!(
        parse_side("Shop.Cart:total"),
        SideArg::Name("Shop.Cart:total".to_owned())
    );
}

#[test]
fn explain_reads_a_symbol_and_a_view() {
    use codeskimr_cli::ExplainQuery;
    let expected = ExplainQuery {
        target: scans_target(Some("shop"), true),
        symbol: "Shop.Cart.total".to_owned(),
        mode: "flow".to_owned(),
    };
    assert_eq!(
        action(&[
            "codeskimr",
            "explain",
            "Shop.Cart.total",
            "--project",
            "shop",
            "--json"
        ]),
        QueryAction::Explain(expected)
    );
}

#[test]
fn trace_reads_a_file_a_scan_and_a_language() {
    use codeskimr_cli::TraceQuery;
    let expected = TraceQuery {
        target: scans_target(Some("shop"), true),
        file: "-".to_owned(),
        scan: Some(3),
        language: Some("java".to_owned()),
    };
    assert_eq!(
        action(&[
            "codeskimr",
            "trace",
            "--file",
            "-",
            "--snapshot",
            "3",
            "--language",
            "java",
            "--project",
            "shop",
            "--json"
        ]),
        QueryAction::Trace(expected)
    );
}

#[test]
fn trace_needs_a_file_and_knows_two_languages() {
    let messages = Messages::load().unwrap();
    let refused = |arguments: &[&str]| parse(arguments.iter().copied(), &messages, "en").is_err();
    assert!(refused(&["codeskimr", "trace"]));
    assert!(refused(&[
        "codeskimr",
        "trace",
        "--file",
        "t.txt",
        "--language",
        "go"
    ]));
}

#[test]
fn trace_prints_a_line_per_frame_and_one_per_candidate() {
    let messages = Messages::load().unwrap();
    let symbol = |name: &str| {
        json!({
            "id": 1, "name": name, "kind": "method", "path": "src/Cart.cs",
            "first_line": 5, "last_line": 9
        })
    };
    let answer = json!({
        "snapshot": 1, "language": "csharp", "cut": true,
        "frames": [
            {"index": 0, "status": "sure", "symbol": symbol("Shop.Cart.Pay"), "candidates": []},
            {"index": 1, "status": "choice", "symbol": null,
             "candidates": [symbol("Shop.Cart.Add"), symbol("Shop.Cart.Add")]},
            {"index": 2, "status": "outside", "symbol": null, "candidates": []},
            {"index": 3, "status": "not_found", "symbol": null, "candidates": []}
        ]
    });
    let text = query_text(&messages, "en", QueryKind::Trace, (&answer, None)).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "Stack trace (csharp), 4 frames", "{text}");
    assert_eq!(
        lines[1],
        "The text was longer than the limits; the rest was not read."
    );
    assert_eq!(lines[2], "0: sure: Shop.Cart.Pay (src/Cart.cs, lines 5-9)");
    assert_eq!(lines[3], "1: 2 symbols fit, the trace does not tell which");
    assert_eq!(lines[4], "    Shop.Cart.Add (src/Cart.cs, lines 5-9)");
    assert!(lines[6].starts_with("2: code of the framework"), "{text}");
    assert_eq!(lines[7], "3: no symbol of the snapshot fits");
}
