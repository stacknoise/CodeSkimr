//! `settings.list_preview` through the path the server takes: the files of the newest scan that
//! the entries of a draft list match.

use serde_json::json;

use super::stats_tests::project;
use super::tests::Fixture;
use crate::consts::{UI_LIST_MAX_ENTRIES, UI_LIST_MAX_ENTRY_CHARS};

#[test]
fn folder_names_and_globs_show_the_files_they_match() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    let folders = fixture
        .call(
            "settings.list_preview",
            json!({ "project": id, "key": "conventions.test_folders", "entries": ["tests", "none"] }),
        )
        .unwrap();
    assert_eq!(folders["entries"][0]["count"], 1, "{folders}");
    assert_eq!(folders["entries"][0]["samples"][0], "tests/ShopChecks.cs");
    assert_eq!(folders["entries"][1]["count"], 0);
    assert!(folders["files"].as_u64().unwrap() >= 2, "{folders}");
    let globs = fixture
        .call(
            "settings.list_preview",
            json!({ "project": id, "key": "conventions.test_patterns", "entries": ["**/*Checks.cs", "[bad"] }),
        )
        .unwrap();
    assert_eq!(globs["entries"][0]["count"], 1, "{globs}");
    assert_eq!(globs["entries"][1]["valid"], false);
}

#[test]
fn a_key_without_a_preview_and_an_unknown_project_are_refused() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    assert_eq!(
        fixture.call(
            "settings.list_preview",
            json!({ "project": id, "key": "scan.max_workers", "entries": [] })
        ),
        Err("API-101")
    );
    assert_eq!(
        fixture.call(
            "settings.list_preview",
            json!({ "project": 9999, "key": "conventions.test_folders", "entries": [] })
        ),
        Err("PRJ-201")
    );
}

#[test]
fn too_many_or_too_long_entries_are_refused_like_saving_a_list() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    let preview = |entries: Vec<String>| {
        fixture.call(
            "settings.list_preview",
            json!({ "project": id, "key": "conventions.test_patterns", "entries": entries }),
        )
    };
    let many: Vec<String> = (0..=UI_LIST_MAX_ENTRIES)
        .map(|n| format!("a{n}/*"))
        .collect();
    assert_eq!(preview(many), Err("API-101"));
    assert_eq!(
        preview(vec!["x".repeat(UI_LIST_MAX_ENTRY_CHARS + 1)]),
        Err("API-101")
    );
    let fits: Vec<String> = (0..UI_LIST_MAX_ENTRIES)
        .map(|n| format!("a{n}/*"))
        .collect();
    assert!(preview(fits).is_ok());
}
