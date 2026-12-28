//! The canary suite S-02 for the console (ADR 0263, point 12 b and j): a project whose stored Git
//! history holds a canary name, a canary address and a canary token is asked through the console
//! commands that read the scan. No answer, in text or in JSON, in any language, shows a canary or
//! the subject of the commit: the history is shown by the screens alone.

use std::num::NonZeroU32;

use codeskimr_application::ports::GitHistoryStore;
use codeskimr_cli::{
    ContextQuery, ModulesQuery, QueryAction, QueryTarget, SymbolsQuery, TestsQuery, UnusedQuery,
    UsagesQuery,
};
use codeskimr_domain::ProjectId;
use codeskimr_storage::SqliteStore;

use crate::git_canary_tests::{HIDDEN, TOKEN, commit_canaries, git, names_kept};
use crate::git_history_reader::read_all;
use crate::query_cli_tests::World;

const PROJECT: ProjectId = ProjectId::new(1);
const SYMBOL: &str = "Demo.Target.Do";
const LANGUAGES: [&str; 2] = ["en", "de"];

fn target(json: bool) -> QueryTarget {
    QueryTarget {
        project: None,
        json,
    }
}

/// Every console command that reads the newest snapshot, in the form of `json`.
fn actions(json: bool) -> Vec<QueryAction> {
    let mut all = lookups(json);
    all.extend(listings(json));
    all
}

/// The commands that ask about one symbol.
fn lookups(json: bool) -> Vec<QueryAction> {
    vec![
        QueryAction::Symbols(SymbolsQuery {
            query: "Do".to_owned(),
            kind: None,
            limit: None,
            offset: None,
            target: target(json),
        }),
        QueryAction::Context(ContextQuery {
            symbol: SYMBOL.to_owned(),
            budget: None,
            target: target(json),
        }),
        QueryAction::Usages(UsagesQuery {
            symbol: SYMBOL.to_owned(),
            direction: None,
            depth: None,
            include_tests: false,
            limit: None,
            offset: None,
            target: target(json),
        }),
    ]
}

/// The commands that list many symbols or modules.
fn listings(json: bool) -> Vec<QueryAction> {
    vec![
        QueryAction::Unused(UnusedQuery {
            kind: None,
            language: None,
            assessment: None,
            reason: None,
            include_tests: false,
            limit: None,
            offset: None,
            target: target(json),
        }),
        QueryAction::Tests(TestsQuery {
            symbol: None,
            filter: Some("all".to_owned()),
            visibility: None,
            language: None,
            only_checked: false,
            sort: None,
            descending: false,
            limit: None,
            offset: None,
            target: target(json),
        }),
        QueryAction::Modules(ModulesQuery {
            depth: None,
            limit: None,
            offset: None,
            from: None,
            to: None,
            target: target(json),
        }),
    ]
}

/// The project of the world with its commits stored under the display Name.
pub(crate) fn with_history(names_in_exports: bool) -> World {
    let world = World::new();
    commit_canaries(&world.folder);
    let store = SqliteStore::open(&world.database(), NonZeroU32::MIN).unwrap();
    store
        .store_git_settings(PROJECT, &names_kept(names_in_exports))
        .unwrap();
    store
        .import_git_commits(PROJECT, &read_all(&world.folder))
        .unwrap();
    assert!(
        !store
            .git_file_commits(PROJECT, "Target.cs", 1)
            .unwrap()
            .is_empty(),
        "the commit is stored, so the canaries have a place to leak from"
    );
    world
}

fn assert_console_is_clean(names_in_exports: bool) {
    let world = with_history(names_in_exports);
    for json in [false, true] {
        for action in actions(json) {
            for language in LANGUAGES {
                let answer = world.run(&action, language).unwrap();
                assert!(!answer.is_empty(), "an empty answer proves nothing");
                for hidden in HIDDEN {
                    assert!(!answer.contains(hidden), "{hidden} in {answer}");
                }
            }
        }
    }
}

#[test]
fn no_console_answer_shows_the_git_history_without_names_in_the_exports() {
    assert_console_is_clean(false);
}

#[test]
fn no_console_answer_shows_the_git_history_with_names_in_the_exports() {
    assert_console_is_clean(true);
}

/// Runs one list action and checks that the branch shows up masked and no canary is in it.
fn assert_list_is_masked(world: &World, action: &QueryAction, language: &str) {
    let answer = world.run(action, language).unwrap();
    if matches!(action, QueryAction::Snapshots(_)) {
        assert!(
            answer.contains("fix-"),
            "the branch is listed, masked: {answer}"
        );
    }
    for secret in [TOKEN, "ghp_CANARY"] {
        assert!(
            !answer.contains(secret),
            "a canary reached the console answer"
        );
    }
}

/// The console lists of the snapshots and the scans of a project whose branch and tag carry a
/// canary token (ADR 0263, issue #2108): the names are stored with the snapshot and shown in the
/// lists, masked.
#[test]
fn a_token_in_the_branch_or_the_tag_reaches_no_answer_of_the_snapshot_lists() {
    let world = with_history(false);
    git(
        &world.folder,
        &["checkout", "-q", "-b", &format!("fix-{TOKEN}")],
    );
    git(&world.folder, &["tag", &format!("v1-{TOKEN}")]);
    std::fs::write(
        world.folder.join("Extra.cs"),
        "namespace Demo;\n\npublic class Extra\n{\n}\n",
    )
    .unwrap();
    world
        .session
        .scan_quick(codeskimr_domain::ScanMode::Full)
        .unwrap();
    for json in [false, true] {
        for action in [
            QueryAction::Snapshots(codeskimr_cli::SnapshotsQuery {
                target: target(json),
            }),
            QueryAction::Scans(codeskimr_cli::ScansQuery {
                target: target(json),
            }),
        ] {
            for language in LANGUAGES {
                assert_list_is_masked(&world, &action, language);
            }
        }
    }
}
