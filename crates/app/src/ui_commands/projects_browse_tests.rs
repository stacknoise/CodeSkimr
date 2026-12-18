//! `projects.browse`: the folders of a source with their counts, markers and blocked folders.

use std::fs;

use serde_json::{Value, json};

use super::tests::Fixture;

/// A folder with two programs, `src/backend` (C#, with a `.csproj`) and `src/web` (Python), and
/// a `docs` folder without code.
fn with_two_programs(fixture: &Fixture) -> String {
    let shop = fixture.root.path().join("shop");
    fs::create_dir_all(shop.join("src/backend")).unwrap();
    fs::create_dir_all(shop.join("src/web")).unwrap();
    fs::create_dir_all(shop.join("docs")).unwrap();
    fs::write(shop.join("src/backend/Shop.csproj"), "<Project/>").unwrap();
    fs::write(shop.join("src/backend/Cart.cs"), "namespace Shop;\n").unwrap();
    fs::write(shop.join("src/web/job.py"), "def run():\n    return 1\n").unwrap();
    fs::write(shop.join("docs/notes.txt"), "text").unwrap();
    shop.to_string_lossy().into_owned()
}

fn folder<'a>(answer: &'a Value, path: &str) -> &'a Value {
    answer["folders"]
        .as_array()
        .unwrap()
        .iter()
        .find(|folder| folder["path"] == path)
        .unwrap()
}

#[test]
fn the_answer_counts_each_folder_and_suggests_those_with_a_marker() {
    let fixture = Fixture::installed(None);
    let source = with_two_programs(&fixture);
    let answer = fixture
        .call("projects.browse", json!({ "source": source }))
        .unwrap();
    assert_eq!(answer["supported"], true);
    let backend = folder(&answer, "src/backend");
    assert_eq!(backend["files"], 1);
    assert_eq!(backend["lines"], 1);
    assert_eq!(backend["languages"][0]["language"], "csharp");
    assert_eq!(backend["markers"], json!(["Shop.csproj"]));
    assert_eq!(backend["suggested"], true);
    assert_eq!(folder(&answer, "src/web")["suggested"], false);
    assert_eq!(folder(&answer, "")["files"], 2);
    assert!(
        answer["folders"]
            .as_array()
            .unwrap()
            .iter()
            .all(|f| f["path"] != "docs")
    );
}

#[test]
fn nothing_is_blocked_for_a_new_main_project() {
    let fixture = Fixture::installed(None);
    let source = with_two_programs(&fixture);
    let answer = fixture
        .call("projects.browse", json!({ "source": source }))
        .unwrap();
    assert!(
        answer["folders"]
            .as_array()
            .unwrap()
            .iter()
            .all(|f| f["blocked"].is_null())
    );
}

#[test]
fn a_taken_folder_blocks_the_folders_above_and_below_it() {
    let fixture = Fixture::installed(None);
    let source = with_two_programs(&fixture);
    fs::create_dir_all(fixture.root.path().join("shop/src/backend/api")).unwrap();
    fs::write(fixture.root.path().join("shop/src/backend/api/Api.cs"), "x").unwrap();
    let answer = fixture
        .call(
            "projects.browse",
            json!({ "source": source, "taken": ["src/backend"] }),
        )
        .unwrap();
    let blocked = |path: &str| folder(&answer, path)["blocked"].clone();
    assert_eq!(
        blocked("src/backend"),
        json!({ "reason": "same", "by": "src/backend" })
    );
    assert_eq!(
        blocked("src/backend/api"),
        json!({ "reason": "inside", "by": "src/backend" })
    );
    assert_eq!(
        blocked("src"),
        json!({ "reason": "contains", "by": "src/backend" })
    );
    assert!(blocked("src/web").is_null());
    assert!(blocked("").is_null());
}

#[test]
fn a_taken_path_that_leaves_the_source_is_refused() {
    let fixture = Fixture::installed(None);
    let source = with_two_programs(&fixture);
    let failed = fixture.call(
        "projects.browse",
        json!({ "source": source, "taken": ["../elsewhere"] }),
    );
    assert!(failed.is_err());
}

#[test]
fn a_git_address_cannot_be_browsed_yet() {
    let fixture = Fixture::installed(None);
    let answer = fixture
        .call(
            "projects.browse",
            json!({ "source": "https://example.com/team/shop.git" }),
        )
        .unwrap();
    assert_eq!(answer["supported"], false);
    assert_eq!(answer["folders"], json!([]));
}

#[test]
fn text_that_is_no_source_is_refused() {
    let fixture = Fixture::installed(None);
    assert!(
        fixture
            .call("projects.browse", json!({ "source": "no such folder" }))
            .is_err()
    );
}
