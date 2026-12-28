//! `codeskimr symbols`, `usages`, `impact`, `context` and `unused` over a real, scanned project:
//! the JSON a script reads (`schema`, `stale`, the failure with its code) and the text a person
//! reads.

use std::fs;
use std::path::PathBuf;

use codeskimr_cli::{
    ContextQuery, GlobalOptions, ImpactQuery, LayersSuggestQuery, ModulesQuery, PathQuery,
    QueryAction, QueryTarget, RenameQuery, RulesQuery, ScopeArgs, SymbolsQuery, TestsQuery,
    UnusedQuery, UsagesQuery,
};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::ScanMode;
use codeskimr_i18n::Messages;
use serde_json::Value;

use crate::annotations_cli::Surroundings;
use crate::annotations_cli_tests::scanned;
use crate::locations::Locations;
use crate::query_cli;
use crate::scan::Session;

const TARGET: &str = "namespace Demo;\n\npublic class Target\n{\n    public static int Do(int x)\n    {\n        return x + 1;\n    }\n}\n";
const CALLER: &str = "namespace Demo;\n\npublic class Caller\n{\n    public int Run()\n    {\n        return Target.Do(1);\n    }\n}\n";
const SYMBOL: &str = "Demo.Target.Do";

pub(crate) struct World {
    _root: tempfile::TempDir,
    pub(crate) folder: PathBuf,
    data: Locations,
    global: GlobalOptions,
    messages: Messages,
    pub(crate) session: Session,
}

impl World {
    pub(crate) fn new() -> Self {
        let done = scanned(&[("Target.cs", TARGET), ("Caller.cs", CALLER)]);
        Self {
            _root: done.root,
            folder: done.folder,
            data: done.data,
            global: done.global,
            messages: Messages::load().unwrap(),
            session: done.session,
        }
    }

    /// The data folder the project was scanned into.
    pub(crate) fn locations(&self) -> &Locations {
        &self.data
    }

    /// The database file of the project, for a test that seeds data the scan does not write.
    pub(crate) fn database(&self) -> PathBuf {
        self.data.database()
    }

    pub(crate) fn run(
        &self,
        action: &QueryAction,
        language: &str,
    ) -> Result<String, query_cli::QueryFailure> {
        let around = Surroundings {
            global: &self.global,
            locations: &self.data,
            messages: &self.messages,
            language,
        };
        query_cli::run(action, &around, &self.folder).map(|answered| answered.text)
    }

    fn answered(&self, action: &QueryAction) -> query_cli::Answered {
        let around = Surroundings {
            global: &self.global,
            locations: &self.data,
            messages: &self.messages,
            language: "en",
        };
        query_cli::run(action, &around, &self.folder).unwrap()
    }

    pub(crate) fn json(&self, action: &QueryAction) -> Value {
        serde_json::from_str(&self.run(action, "en").unwrap()).unwrap()
    }
}

fn target(json: bool) -> QueryTarget {
    QueryTarget {
        project: None,
        json,
    }
}

fn context(json: bool) -> QueryAction {
    QueryAction::Context(ContextQuery {
        symbol: SYMBOL.to_owned(),
        budget: None,
        target: target(json),
    })
}

#[test]
fn every_json_answer_names_its_schema_and_says_the_scan_is_current() {
    let world = World::new();
    let search = QueryAction::Symbols(SymbolsQuery {
        query: "Do".to_owned(),
        kind: None,
        limit: None,
        offset: None,
        target: target(true),
    });
    let found = world.json(&search);
    assert_eq!(found["schema"], 1);
    assert_eq!(found["stale"], false);
    assert!(
        found["hits"]
            .as_array()
            .unwrap()
            .iter()
            .any(|hit| hit["qualified_name"] == SYMBOL)
    );
}

#[test]
fn the_context_holds_the_callers_the_affected_files_and_no_source() {
    let world = World::new();
    let answer = world.json(&context(true));
    assert_eq!(answer["symbol"]["qualified_name"], SYMBOL);
    assert_eq!(answer["callers"]["total"], 1);
    assert_eq!(
        answer["callers"]["items"][0]["from"]["qualified_name"],
        "Demo.Caller.Run"
    );
    let files: Vec<&str> = answer["affected_files"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|file| file.as_str().unwrap())
        .collect();
    assert!(files.contains(&"Caller.cs"));
    assert!(!answer.to_string().contains("return x + 1"));
}

#[test]
fn usages_and_impact_answer_like_their_tools() {
    let world = World::new();
    let usages = QueryAction::Usages(UsagesQuery {
        symbol: SYMBOL.to_owned(),
        direction: None,
        depth: None,
        include_tests: false,
        limit: None,
        offset: None,
        target: target(true),
    });
    assert_eq!(world.json(&usages)["total"], 1);
    let impact = QueryAction::Impact(ImpactQuery {
        symbol: SYMBOL.to_owned(),
        limit: Some(5),
        offset: None,
        target: target(true),
    });
    assert_eq!(
        world.json(&impact)["symbols"][0]["qualified_name"],
        "Demo.Caller.Run"
    );
}

#[test]
fn a_file_changed_after_the_scan_makes_the_answer_stale_and_the_text_says_so() {
    let world = World::new();
    fs::write(
        world.folder.join("Target.cs"),
        TARGET.replace("x + 1", "x + 2"),
    )
    .unwrap();
    assert_eq!(world.json(&context(true))["stale"], true);
    let english = world.run(&context(false), "en").unwrap();
    assert!(english.contains("Callers (1 of 1):"), "{english}");
    assert!(english.contains("may be out of date"), "{english}");
    let german = world.run(&context(false), "de").unwrap();
    assert!(german.contains("Aufrufer (1 von 1):"), "{german}");
    assert!(german.contains("veraltet"), "{german}");
}

#[test]
fn a_file_that_went_away_or_came_new_makes_the_answer_stale_too() {
    let world = World::new();
    assert_eq!(world.json(&context(true))["stale"], false);
    fs::write(
        world.folder.join("Extra.cs"),
        TARGET.replace("Target", "Extra"),
    )
    .unwrap();
    assert_eq!(world.json(&context(true))["stale"], true);
    fs::remove_file(world.folder.join("Extra.cs")).unwrap();
    assert_eq!(world.json(&context(true))["stale"], false);
    fs::remove_file(world.folder.join("Caller.cs")).unwrap();
    assert_eq!(world.json(&context(true))["stale"], true);
}

#[test]
fn a_new_file_in_a_folder_the_scope_leaves_out_does_not_make_the_answer_stale() {
    let world = World::new();
    fs::create_dir_all(world.folder.join("legacy")).unwrap();
    fs::write(
        world.folder.join("legacy/Old.cs"),
        TARGET.replace("Target", "Old"),
    )
    .unwrap();
    assert_eq!(world.json(&context(true))["stale"], true);
    let around = Surroundings {
        global: &world.global,
        locations: &world.data,
        messages: &world.messages,
        language: "en",
    };
    let args = ScopeArgs {
        project: world.folder.to_string_lossy().into_owned(),
        without_folders: vec!["legacy".to_owned()],
        ..ScopeArgs::default()
    };
    crate::scope_cli::run_scope(&args, &around).unwrap();
    assert_eq!(world.json(&context(true))["stale"], false);
}

#[test]
fn an_unknown_symbol_fails_with_its_registered_code_as_json() {
    let world = World::new();
    let action = QueryAction::Context(ContextQuery {
        symbol: "Demo.Missing".to_owned(),
        budget: None,
        target: target(true),
    });
    let failure = world.run(&action, "en").err().unwrap();
    assert_eq!(failure.code(), ErrorCode::SymbolNotFound);
    let json: Value = serde_json::from_str(&failure.json()).unwrap();
    assert_eq!(json["schema"], 1);
    assert_eq!(json["error"]["code"], "MCP-202");
    assert_eq!(json["error"]["params"]["symbol"], "Demo.Missing");
}

#[test]
fn the_project_can_be_named_by_id_or_by_folder() {
    let world = World::new();
    for project in ["1".to_owned(), world.folder.to_string_lossy().into_owned()] {
        let action = QueryAction::Context(ContextQuery {
            symbol: SYMBOL.to_owned(),
            budget: Some("short".to_owned()),
            target: QueryTarget {
                project: Some(project),
                json: true,
            },
        });
        assert_eq!(world.json(&action)["budget"], "short");
    }
}

impl World {
    /// Registers and scans one more project of one file in a folder next to the first one.
    fn add_project(&self, folder: &str, file: (&str, &str), name: &str) {
        let other = self.folder.with_file_name(folder);
        fs::create_dir_all(&other).unwrap();
        fs::write(other.join(file.0), file.1).unwrap();
        let args = codeskimr_cli::ScanArgs {
            base: None,
            source: other.to_string_lossy().into_owned(),
            branch: None,
            credential: None,
            json: false,
            watch: false,
            name: Some(name.to_owned()),
        };
        let prepared = crate::scan::prepare(&args).unwrap();
        let secrets = crate::memory_keystore::secrets();
        let session = crate::scan::open(prepared, &self.global, &self.data, &secrets).unwrap();
        session
            .scan_quick(codeskimr_domain::ScanMode::Full)
            .unwrap();
    }
}

fn context_of(project: &str) -> QueryAction {
    QueryAction::Context(ContextQuery {
        symbol: SYMBOL.to_owned(),
        budget: Some("short".to_owned()),
        target: QueryTarget {
            project: Some(project.to_owned()),
            json: true,
        },
    })
}

#[test]
fn the_project_can_be_named_by_its_display_name() {
    let world = World::new();
    // The folder is called `project`, so that is the name of the project, in any letter case.
    for name in ["project", "PROJECT"] {
        assert_eq!(world.json(&context_of(name))["budget"], "short");
    }
}

#[test]
fn a_text_that_is_no_project_fails_with_the_hint_and_a_shared_name_asks_for_the_id() {
    let world = World::new();
    let failure = world
        .run(&context_of("No Such Project"), "en")
        .err()
        .unwrap();
    assert_eq!(failure.code(), ErrorCode::ProjectSourceInvalid);
    // A second project with the same display name makes the name ambiguous.
    world.add_project("second", ("Target.cs", TARGET), "project");
    let failure = world.run(&context_of("project"), "en").err().unwrap();
    assert_eq!(failure.code(), ErrorCode::ProjectNameAmbiguous);
}

#[test]
fn an_existing_folder_wins_over_a_project_that_carries_its_path_as_name() {
    let world = World::new();
    // A second project, without the symbol, is named like the folder of the first one.
    let other = ("Other.cs", "namespace Demo;\n\npublic class Other\n{\n}\n");
    world.add_project("decoy", other, &world.folder.to_string_lossy());
    let path = world.folder.to_string_lossy().into_owned();
    assert_eq!(world.json(&context_of(&path))["budget"], "short");
}

#[test]
fn an_unregistered_folder_falls_back_to_the_project_of_that_name() {
    let world = World::new();
    let plain = world.folder.with_file_name("plain-folder");
    fs::create_dir_all(&plain).unwrap();
    let name = plain.to_string_lossy().into_owned();
    world.add_project("named", ("Target.cs", TARGET), &name);
    assert_eq!(world.json(&context_of(&name))["budget"], "short");
}

fn unused(json: bool) -> QueryAction {
    QueryAction::Unused(UnusedQuery {
        kind: Some("functions".to_owned()),
        language: None,
        assessment: None,
        reason: None,
        include_tests: false,
        limit: None,
        offset: None,
        target: target(json),
    })
}

fn unused_names(answer: &Value) -> Vec<&str> {
    answer["unused"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["qualified_name"].as_str().unwrap())
        .collect()
}

#[test]
fn unused_lists_what_nobody_calls_with_the_reason_and_leaves_out_what_is_called() {
    let world = World::new();
    let answer = world.json(&unused(true));
    assert_eq!(answer["schema"], 1);
    let names = unused_names(&answer);
    assert!(names.contains(&"Demo.Caller.Run"), "{names:?}");
    assert!(!names.contains(&SYMBOL), "{names:?}");
    assert!(answer["unused"][0]["reason"].is_string());
    assert_eq!(answer["left_out"], serde_json::json!([]));
    let text = world.run(&unused(false), "en").unwrap();
    assert!(text.contains("Demo.Caller.Run"), "{text}");
}

#[test]
fn an_entry_of_the_exception_list_moves_the_symbol_to_left_out_with_its_reason() {
    let world = World::new();
    let list = "[[unused.ignore]]\nsymbols = [\"*.Run\"]\nreason = \"called by the host\"\n";
    fs::write(world.folder.join(".codeskimr.toml"), list).unwrap();
    let answer = world.json(&unused(true));
    let names = unused_names(&answer);
    assert!(!names.contains(&"Demo.Caller.Run"), "{names:?}");
    assert_eq!(answer["left_out"][0]["qualified_name"], "Demo.Caller.Run");
    assert_eq!(
        answer["left_out"][0]["rule"]["reason"],
        "called by the host"
    );
    assert_eq!(answer["counts"]["left_out"], 1);
    let text = world.run(&unused(false), "en").unwrap();
    assert!(text.contains("because: called by the host"), "{text}");
}

#[test]
fn a_broken_exception_list_fails_the_command_with_its_code() {
    let world = World::new();
    let file = world.folder.join(".codeskimr.toml");
    for (text, code) in [
        (
            "[[unused.ignore]]\nsymbols = [\"*.Run\"]\n",
            ErrorCode::ConfigInvalidValue,
        ),
        ("[[unused.ignore]\n", ErrorCode::ConfigParseFailed),
    ] {
        fs::write(&file, text).unwrap();
        let failure = world.run(&unused(true), "en").unwrap_err();
        assert_eq!(failure.code(), code, "{text}");
        assert!(failure.json().contains(code.id()), "{text}");
    }
}

#[test]
fn every_assessment_and_kind_the_command_line_offers_is_accepted_by_the_tool() {
    let world = World::new();
    for assessment in ["likely", "public", "approximate"] {
        for kind in ["all", "types", "functions"] {
            let action = QueryAction::Unused(UnusedQuery {
                kind: Some(kind.to_owned()),
                language: None,
                assessment: Some(assessment.to_owned()),
                reason: None,
                include_tests: false,
                limit: None,
                offset: None,
                target: target(true),
            });
            assert!(world.run(&action, "en").is_ok(), "{assessment} {kind}");
        }
    }
}

fn tests(symbol: Option<&str>) -> QueryAction {
    QueryAction::Tests(TestsQuery {
        symbol: symbol.map(str::to_owned),
        filter: Some("all".to_owned()),
        visibility: None,
        language: None,
        only_checked: false,
        sort: None,
        descending: false,
        limit: None,
        offset: None,
        target: target(true),
    })
}

#[test]
fn tests_lists_the_code_no_test_reaches_and_finds_no_test_for_a_symbol_without_any() {
    let world = World::new();
    let answer = world.json(&tests(None));
    assert_eq!(answer["schema"], 1);
    assert_eq!(answer["totals"]["tests"], 0);
    assert_eq!(answer["totals"]["direct"], 0);
    assert!(answer["totals"]["not_reached"].as_u64().unwrap() > 0);
    assert_eq!(answer["symbols"][0]["reach"], "not_reached");
    let one = world.json(&tests(Some(SYMBOL)));
    assert_eq!(one["total"], 0);
    assert_eq!(one["reach"], "not_reached");
    assert!(world.run(&tests(None), "en").is_ok());
}

fn rename(new_name: &str, json: bool) -> QueryAction {
    QueryAction::Rename(RenameQuery {
        symbol: SYMBOL.to_owned(),
        new_name: new_name.to_owned(),
        limit: None,
        offset: None,
        target: target(json),
    })
}

#[test]
fn the_rename_preview_lists_the_declaration_and_the_usages_and_says_what_it_cannot_know() {
    let world = World::new();
    let answer = world.json(&rename("Calculate", true));
    assert_eq!(answer["schema"], 1);
    assert_eq!(answer["new_name"], "Calculate");
    let places: Vec<(&str, &str)> = answer["sites"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|site| {
            (
                site["path"].as_str().unwrap(),
                site["kind"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        places,
        [("Caller.cs", "usage"), ("Target.cs", "declaration")]
    );
    assert_eq!(answer["conflicts"], serde_json::json!([]));
    let text = world.run(&rename("Calculate", false), "en").unwrap();
    assert!(text.contains("CodeSkimr changes nothing"), "{text}");
    assert!(
        text.contains("does not say whether the code compiles"),
        "{text}"
    );
}

#[test]
fn the_rename_preview_finds_the_old_name_in_files_the_index_does_not_know() {
    let world = World::new();
    fs::write(
        world.folder.join("notes.md"),
        "Call Do in the host.\nDoes not match: Done.\n",
    )
    .unwrap();
    let answer = world.json(&rename("Calculate", true));
    let texts = &answer["text_hits"];
    assert_eq!(texts["searched"], true);
    assert_eq!(texts["total"], 1, "{texts}");
    assert_eq!(texts["items"][0]["path"], "notes.md");
    assert_eq!(texts["items"][0]["kind"], "documentation");
    let text = world.run(&rename("Calculate", false), "en").unwrap();
    assert!(text.contains("notes.md:1  documentation"), "{text}");
}

#[test]
fn the_rename_preview_finds_a_conflict_in_the_same_scope_and_refuses_a_bad_name() {
    let world = World::new();
    let answer = world.json(&rename("Run", true));
    assert_eq!(answer["conflicts"], serde_json::json!([]));
    let clash = r"namespace Demo;

public class Target
{
    public static int Do(int x) { return x; }
    public static int Calculate(int x) { return x; }
}
";
    let session = scanned(&[("Target.cs", clash), ("Caller.cs", CALLER)]);
    let other = World {
        _root: session.root,
        folder: session.folder,
        data: session.data,
        global: session.global,
        messages: Messages::load().unwrap(),
        session: session.session,
    };
    let found = other.json(&rename("Calculate", true));
    assert_eq!(
        found["conflicts"][0]["qualified_name"],
        "Demo.Target.Calculate"
    );
    assert_eq!(found["conflicts"][0]["same_signature"], true);
    let failure = world.run(&rename("not a name", true), "en").unwrap_err();
    assert_eq!(failure.code(), ErrorCode::ToolArgumentsInvalid);
}

fn rules(json: bool) -> QueryAction {
    QueryAction::Rules(RulesQuery {
        limit: None,
        offset: None,
        hold: false,
        explain: false,
        target: target(json),
    })
}

fn hold_rules(json: bool) -> QueryAction {
    QueryAction::Rules(RulesQuery {
        limit: None,
        offset: None,
        hold: true,
        explain: false,
        target: target(json),
    })
}

const FORBID: &str = "[[rules.forbid]]\nfrom = \"Demo.Caller\"\nto = \"Demo.Target\"\n";
const HELD: &str = "held_on = \"2026-11-25\"\n\n[[entries]]\nrule = \"forbid:Demo.Caller>Demo.Target\"\nfrom = \"Demo.Caller.Run\"\nto = \"Demo.Target.Do\"\n\n[[entries]]\nrule = \"forbid:Demo.Caller>Demo.Target\"\nfrom = \"Demo.Caller.Run\"\nto = \"Demo.Target\"\n";

#[test]
fn a_new_violation_of_a_rule_is_listed_with_its_place_and_fails_the_run() {
    let world = World::new();
    fs::write(world.folder.join(".codeskimr.toml"), FORBID).unwrap();
    let answered = world.answered(&rules(true));
    assert!(answered.failing);
    let answer: Value = serde_json::from_str(&answered.text).unwrap();
    // The class and its method are two references of the one call.
    assert_eq!(answer["new"], 2);
    let violation = &answer["rules"][0]["violations"][1];
    assert_eq!(violation["from"], "Demo.Caller.Run");
    assert_eq!(violation["to"], "Demo.Target.Do");
    assert_eq!(violation["places"][0]["path"], "Caller.cs");
    let text = world.answered(&rules(false)).text;
    assert!(text.contains("Demo.Caller.Run -> Demo.Target.Do"), "{text}");
    assert!(text.contains("NEW"), "{text}");
}

#[test]
fn a_held_violation_is_an_old_burden_and_does_not_fail_the_run() {
    let world = World::new();
    fs::write(world.folder.join(".codeskimr.toml"), FORBID).unwrap();
    fs::write(world.folder.join(".codeskimr-baseline.toml"), HELD).unwrap();
    let answered = world.answered(&rules(true));
    assert!(!answered.failing);
    let answer: Value = serde_json::from_str(&answered.text).unwrap();
    assert_eq!(answer["old"], 2);
    assert_eq!(answer["new"], 0);
    let text = world.answered(&rules(false)).text;
    assert!(text.contains("in the baseline"), "{text}");
}

#[test]
fn a_project_without_rules_says_so_and_does_not_fail() {
    let world = World::new();
    let answered = world.answered(&rules(false));
    assert!(!answered.failing);
    assert!(
        answered.text.contains("no architecture rules"),
        "{}",
        answered.text
    );
}

#[test]
fn a_broken_rule_or_held_state_fails_the_command_with_its_code() {
    let world = World::new();
    let rules_file = world.folder.join(".codeskimr.toml");
    let held_file = world.folder.join(".codeskimr-baseline.toml");
    fs::write(
        &rules_file,
        "[[rules.forbid]]\nfrom = \"Demo\"\nto = \"Demo.Target\"\n",
    )
    .unwrap();
    let failure = world.run(&rules(true), "en").unwrap_err();
    assert_eq!(failure.code(), ErrorCode::ConfigInvalidValue);
    fs::write(&rules_file, FORBID).unwrap();
    fs::write(&held_file, "[[entries\n").unwrap();
    let failure = world.run(&rules(true), "en").unwrap_err();
    assert!(failure.json().contains(failure.code().id()));
}

#[test]
fn holding_the_state_from_the_command_line_makes_every_violation_an_old_burden() {
    let world = World::new();
    fs::write(world.folder.join(".codeskimr.toml"), FORBID).unwrap();
    assert!(world.answered(&rules(true)).failing);
    let held = world.answered(&hold_rules(true));
    assert!(!held.failing);
    let answer: Value = serde_json::from_str(&held.text).unwrap();
    assert_eq!(answer["entries"], 2);
    let file = fs::read_to_string(world.folder.join(".codeskimr-baseline.toml")).unwrap();
    assert!(file.contains(answer["held_on"].as_str().unwrap()), "{file}");
    assert!(!world.answered(&rules(true)).failing);
    let text = world.answered(&hold_rules(false)).text;
    assert!(text.contains("2 violations now count as known"), "{text}");
}

fn modules(json: bool) -> QueryAction {
    QueryAction::Modules(ModulesQuery {
        depth: None,
        limit: None,
        offset: None,
        from: None,
        to: None,
        target: target(json),
    })
}

#[test]
fn modules_answer_like_the_module_level_of_get_dependencies() {
    let world = World::new();
    let answer = world.json(&modules(true));
    assert_eq!(answer["level"], "module");
    assert_eq!(answer["schema"], 1);
    let names: Vec<&str> = answer["modules"]
        .as_array()
        .unwrap()
        .iter()
        .map(|module| module["name"].as_str().unwrap())
        .collect();
    // The fixture has one namespace: its classes are types, not modules.
    assert_eq!(names, ["Demo"]);
    assert_eq!(answer["total"], 1);
    assert_eq!(answer["cycles"], serde_json::json!([]));
    let text = world.answered(&modules(false)).text;
    assert!(text.contains("Demo"), "{text}");
    assert!(text.contains("stability"), "{text}");
}

#[test]
fn modules_with_two_modules_answer_the_places_of_that_dependency() {
    let world = World::new();
    let QueryAction::Modules(mut query) = modules(true) else {
        unreachable!("a modules query")
    };
    query.from = Some("Demo".to_owned());
    query.to = Some("Demo.Other".to_owned());
    let answer = world.json(&QueryAction::Modules(query));
    assert_eq!(answer["level"], "module");
    assert_eq!(answer["from"], "Demo");
    assert_eq!(answer["total"], 0);
    assert_eq!(answer["places"], serde_json::json!([]));
}

fn layers_suggest(json: bool, write: bool) -> QueryAction {
    QueryAction::LayersSuggest(LayersSuggestQuery {
        max_layers: None,
        write,
        confirmed: false,
        target: target(json),
    })
}

#[test]
fn layers_suggest_answers_the_proposal_and_writes_nothing_unasked() {
    let world = World::new();
    let answer = world.json(&layers_suggest(true, false));
    assert_eq!(answer["written"], false);
    assert!(answer["layers"].is_array());
    assert!(answer["toml"].is_string());
    let text = world.answered(&layers_suggest(false, false)).text;
    assert!(!text.is_empty(), "{text}");
    assert!(!world.folder.join(".codeskimr.toml").exists());
}

#[test]
fn path_finds_the_call_between_two_symbols_and_tells_it_in_both_languages() {
    let world = World::new();
    let path = QueryAction::Path(PathQuery {
        from: "Demo.Caller.Run".to_owned(),
        to: SYMBOL.to_owned(),
        depth: None,
        paths: None,
        include_tests: false,
        target: target(true),
    });
    let answer = world.json(&path);
    assert_eq!(answer["routes"][0]["length"], 1);
    assert_eq!(answer["routes"][0]["confidence"], "certain");
    let backwards = QueryAction::Path(PathQuery {
        from: SYMBOL.to_owned(),
        to: "Demo.Caller.Run".to_owned(),
        depth: None,
        paths: None,
        include_tests: false,
        target: target(false),
    });
    let english = world.run(&backwards, "en").unwrap();
    assert!(
        english.contains("No path found down to depth 8"),
        "{english}"
    );
    let german = world.run(&backwards, "de").unwrap();
    assert!(
        german.contains("Kein Weg gefunden bis zur Tiefe 8"),
        "{german}"
    );
    let found = QueryAction::Path(PathQuery {
        from: "Demo.Caller.Run".to_owned(),
        to: SYMBOL.to_owned(),
        depth: None,
        paths: None,
        include_tests: false,
        target: target(false),
    });
    let text = world.run(&found, "en").unwrap();
    assert!(text.contains("Demo.Caller.Run -> Demo.Target.Do"), "{text}");
}

#[test]
fn a_file_left_out_for_good_does_not_make_every_answer_stale() {
    let world = World::new();
    let left_out = world.folder.join("Binary.cs");
    fs::write(&left_out, [0xff_u8, 0x00, 0xfe, 0x00]).unwrap();
    world.session.scan_quick(ScanMode::Incremental).unwrap();
    assert_eq!(world.json(&context(true))["stale"], false);
    fs::write(&left_out, [0xff_u8, 0x00, 0xfd, 0x00]).unwrap();
    assert_eq!(world.json(&context(true))["stale"], true);
}
