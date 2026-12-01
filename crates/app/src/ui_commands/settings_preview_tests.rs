//! `settings.list_preview` through the path the server takes: the files of the newest scan that
//! the entries of a draft list match.

use serde_json::json;

use super::stats_tests::project;
use super::tests::Fixture;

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
