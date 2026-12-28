//! The main author of a file (ADR 0263, package 3d), through the path the server takes: a real
//! repository in the folder of the project, blamed by the command.

use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};

use crate::ui_commands::tests::Fixture;

const FILE: &str = "Calculator.cs";
/// The length of a full commit hash in the answer.
const STAND_HASH_LENGTH: usize = 40;

fn git(dir: &Path, author: &str, args: &[&str]) {
    let email = format!("{author}@example.org");
    let status = Command::new("git")
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", author)
        .env("GIT_AUTHOR_EMAIL", &email)
        .env("GIT_COMMITTER_NAME", author)
        .env("GIT_COMMITTER_EMAIL", &email)
        .args(args)
        .status()
        .unwrap();
    assert!(status.success());
}

/// The fixture with its folder under Git (one commit by `grace`), the project scanned and its
/// history switched on.
fn with_history() -> (Fixture, u64) {
    let fixture = Fixture::installed(None);
    let root = fixture.root.path().join("app");
    git(&root, "grace", &["init", "-q", "-b", "main"]);
    git(&root, "grace", &["add", FILE]);
    git(&root, "grace", &["commit", "-q", "-m", "first"]);
    let id = fixture.scanned();
    let store = codeskimr_storage::SqliteStore::open(
        &fixture.locations.database(),
        std::num::NonZeroU32::MIN,
    )
    .unwrap();
    let settings = codeskimr_domain::GitHistorySettings {
        enabled: true,
        ..codeskimr_domain::GitHistorySettings::default()
    };
    codeskimr_application::ports::GitHistoryStore::store_git_settings(
        &store,
        codeskimr_domain::ProjectId::new(id),
        &settings,
    )
    .unwrap();
    (fixture, id)
}

fn blame(fixture: &Fixture, id: u64) -> Value {
    let symbols = json!([{ "id": 7, "first_line": 1, "last_line": 2 }]);
    fixture
        .call(
            "git_history.blame",
            json!({ "project": id, "path": FILE, "symbols": symbols }),
        )
        .unwrap()
}

#[test]
fn the_blame_is_off_while_the_history_is_off() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    let answer = blame(&fixture, id);
    assert_eq!(answer["enabled"], false);
    assert_eq!(answer["state"], "off");
    assert_eq!(answer["stand"], serde_json::Value::Null);
    assert_eq!(answer["symbols"], json!([]));
}

#[test]
fn the_main_author_of_a_file_and_a_symbol_is_the_pseudonym_for_an_agent() {
    let (fixture, id) = with_history();
    let answer = blame(&fixture, id);
    assert_eq!(answer["state"], "ready");
    assert_eq!(answer["file"]["share"], 100);
    assert_eq!(answer["symbols"][0]["id"], 7);
    assert_eq!(answer["symbols"][0]["share"], 100);
    let author = answer["file"]["author"].as_str().unwrap();
    assert!(author.starts_with("P-"), "{author}");
    assert!(!answer.to_string().contains("grace"), "{answer}");
}

#[test]
fn a_new_commit_moves_the_head_and_the_blame_follows() {
    let (fixture, id) = with_history();
    let before = blame(&fixture, id);
    let folder = fixture.root.path().join("app");
    let path = folder.join(FILE);
    let text = std::fs::read_to_string(&path).unwrap();
    let doubled = format!("{text}{text}");
    std::fs::write(&path, doubled).unwrap();
    git(&folder, "bob", &["commit", "-q", "-a", "-m", "more"]);
    let after = blame(&fixture, id);
    assert_eq!(after["state"], "ready");
    assert!(
        after["lines"].as_u64() > before["lines"].as_u64(),
        "{after}"
    );
    assert!(after["file"]["share"].as_u64() < Some(100), "{after}");
    let (stand, moved) = (before["stand"].as_str().unwrap(), after["stand"].as_str());
    assert_eq!(stand.len(), STAND_HASH_LENGTH);
    assert_ne!(Some(stand), moved, "the stand follows the head");
}

#[test]
fn a_file_that_is_not_in_the_head_or_a_bad_path_has_no_value_or_is_refused() {
    let (fixture, id) = with_history();
    let none = json!([]);
    let missing = fixture
        .call(
            "git_history.blame",
            json!({ "project": id, "path": "nope.cs", "symbols": none }),
        )
        .unwrap();
    assert_eq!(missing["state"], "unavailable");
    assert_eq!(missing["file"], Value::Null);
    let bad = json!({ "project": id, "path": "a\nb", "symbols": none });
    assert_eq!(fixture.call("git_history.blame", bad), Err("PRJ-117"));
    let unknown = json!({ "project": 999, "path": FILE, "symbols": none });
    assert_eq!(fixture.call("git_history.blame", unknown), Err("PRJ-201"));
}
