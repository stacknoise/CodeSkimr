//! `codeskimr compare-symbols` over the demo project (ADR 0154): the JSON a script reads and the
//! text a person reads, for symbols named by their qualified name and for places.

use codeskimr_cli::{CompareSymbolsQuery, QueryAction, QueryTarget, SideArg};
use codeskimr_codes::ErrorCode;

use crate::query_cli_tests::World;

fn named(name: &str) -> SideArg {
    SideArg::Name(name.to_owned())
}

fn place(path: &str, first_line: u32, last_line: u32) -> SideArg {
    SideArg::Place {
        path: path.to_owned(),
        first_line,
        last_line,
    }
}

fn compare(left: SideArg, right: SideArg, json: bool) -> QueryAction {
    QueryAction::CompareSymbols(CompareSymbolsQuery {
        target: QueryTarget {
            project: None,
            json,
        },
        left,
        right,
        ignore_whitespace: false,
    })
}

#[test]
fn two_symbols_are_compared_in_json_and_text() {
    let world = World::new();
    let action = |json| compare(named("Demo.Target.Do"), named("Demo.Caller.Run"), json);
    let answer = world.json(&action(true));
    assert_eq!(answer["schema"], 1);
    assert_eq!(answer["stale"], false);
    assert_eq!(answer["left"]["name"], "Demo.Target.Do");
    assert_ne!(answer["rows"].as_array().unwrap().len(), 0);
    let text = world.run(&action(false), "en").unwrap();
    assert!(
        text.contains("Compared Demo.Target.Do with Demo.Caller.Run"),
        "{text}"
    );
    assert!(
        text.contains("Left: Demo.Target.Do (Target.cs:5-8)"),
        "{text}"
    );
    assert!(text.contains(" | "), "{text}");
    assert!(text.contains("return x + 1;"), "{text}");
    let metrics = answer["left"]["metrics"].as_array().unwrap();
    assert_ne!(metrics.len(), 0);
    for metric in metrics {
        let shown = format!(
            "{} {:.1}",
            metric["kind"].as_str().unwrap(),
            metric["value"].as_f64().unwrap()
        );
        assert!(text.contains(&shown), "{shown} in {text}");
    }
}

#[test]
fn the_text_follows_the_language() {
    let world = World::new();
    let action = compare(named("Demo.Target.Do"), named("Demo.Caller.Run"), false);
    let text = world.run(&action, "de").unwrap();
    assert!(text.contains("verglichen"), "{text}");
    assert!(text.contains("Links:"), "{text}");
}

#[test]
fn places_are_compared_like_symbols_and_a_place_is_not_compared_with_itself() {
    let world = World::new();
    let same = compare(place("Target.cs", 3, 9), place("Target.cs", 3, 9), true);
    let failure = world.run(&same, "en").err().unwrap();
    assert_eq!(failure.code(), ErrorCode::SymbolComparedWithItself);
    let text = world
        .run(
            &compare(place("Target.cs", 3, 5), place("Caller.cs", 3, 5), false),
            "en",
        )
        .unwrap();
    assert!(text.contains("Target.cs:3-5"), "{text}");
}

#[test]
fn an_unknown_name_and_a_missing_file_fail_with_their_codes() {
    let world = World::new();
    let unknown = compare(named("Demo.Missing"), named("Demo.Target.Do"), true);
    let failure = world.run(&unknown, "en").err().unwrap();
    assert_eq!(failure.code(), ErrorCode::SymbolNotFound);
    let missing = compare(place("Nowhere.cs", 1, 2), named("Demo.Target.Do"), true);
    assert_eq!(
        world.run(&missing, "en").err().unwrap().code(),
        ErrorCode::SourcePathNotFound
    );
}

fn explain(symbol: &str, json: bool) -> QueryAction {
    QueryAction::Explain(codeskimr_cli::ExplainQuery {
        target: QueryTarget {
            project: None,
            json,
        },
        symbol: symbol.to_owned(),
        mode: "flow".to_owned(),
    })
}

#[test]
fn a_method_is_explained_in_json_and_text() {
    let world = World::new();
    let answer = world.json(&explain("Demo.Target.Do", true));
    assert_eq!(answer["schema"], 1);
    assert_eq!(answer["mode"], "flow");
    assert_eq!(answer["name"], "Demo.Target.Do");
    assert_ne!(answer["flow"]["nodes"].as_array().unwrap().len(), 0);
    let text = world.run(&explain("Demo.Target.Do", false), "en").unwrap();
    assert!(text.contains("Demo.Target.Do (method, csharp)"), "{text}");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[1], "0: start -> next 1", "{text}");
    assert_eq!(lines[2], "1: return 7 -> next 2", "{text}");
    assert_eq!(lines[3], "2: end", "{text}");
    assert_eq!(answer["stale"], false);
    assert!(!text.contains("changed since the last scan"), "{text}");
    let german = world.run(&explain("Demo.Target.Do", false), "de").unwrap();
    assert!(german.contains("Zeilen"), "{german}");
    assert!(german.contains("Ende"), "{german}");
}

#[test]
fn a_changed_file_is_reported_in_json_and_text() {
    let world = World::new();
    let file = world.folder.join("Target.cs");
    let code = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, code.replace("x + 1", "x + 2")).unwrap();
    let answer = world.json(&explain("Demo.Target.Do", true));
    assert_eq!(answer["stale"], true);
    let text = world.run(&explain("Demo.Target.Do", false), "en").unwrap();
    assert!(text.contains("changed since the last scan"), "{text}");
}

#[test]
fn a_symbol_without_a_body_or_an_unknown_one_fails_with_its_code() {
    let world = World::new();
    let failure = world
        .run(&explain("Demo.Target", false), "en")
        .err()
        .unwrap();
    assert_eq!(failure.code(), ErrorCode::SymbolHasNoBody);
    let unknown = world
        .run(&explain("Demo.Missing", false), "en")
        .err()
        .unwrap();
    assert_eq!(unknown.code(), ErrorCode::SymbolNotFound);
}
