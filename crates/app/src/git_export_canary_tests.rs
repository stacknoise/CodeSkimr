//! The canary suite S-02 for the HTML export (ADR 0263, point 12 b and j): the page of a project
//! whose stored Git history holds a canary name, a canary address and a canary token shows none of
//! them and not the subject of the commit, with and without the setting "names in exports".

use std::num::NonZeroU32;

use codeskimr_application::ports::GitHistoryStore;
use codeskimr_domain::ProjectId;
use codeskimr_storage::SqliteStore;
use serde_json::json;

use crate::git_canary_tests::{HIDDEN, commit_canaries, names_kept};
use crate::git_history_reader::read_all;
use crate::ui_commands::tests::Fixture;

/// An export page with the place for the data, as the build makes it.
const PAGE: &str = "<html><script id=\"codeskimr-data\" type=\"application/json\">__CODESKIMR_EXPORT_DATA__</script></html>";

fn assert_export_is_clean(names_in_exports: bool) {
    let fixture = Fixture::installed(Some(PAGE));
    let project = fixture.scanned();
    let folder = fixture.root.path().join("app");
    commit_canaries(&folder);
    let id = ProjectId::new(project);
    let store = SqliteStore::open(&fixture.locations.database(), NonZeroU32::MIN).unwrap();
    store
        .store_git_settings(id, &names_kept(names_in_exports))
        .unwrap();
    store.import_git_commits(id, &read_all(&folder)).unwrap();
    assert!(
        !store
            .git_file_commits(id, "Calculator.cs", 1)
            .unwrap()
            .is_empty(),
        "the commit is stored, so the canaries have a place to leak from"
    );
    let out = fixture
        .call("export.html", json!({ "project": project }))
        .unwrap();
    let html = out["html"].as_str().unwrap();
    assert!(html.contains("Calculator"), "an empty page proves nothing");
    for hidden in HIDDEN {
        assert!(!html.contains(hidden), "{hidden} is in the page");
    }
}

#[test]
fn the_export_shows_no_git_history_without_names_in_the_exports() {
    assert_export_is_clean(false);
}

#[test]
fn the_export_shows_no_git_history_with_names_in_the_exports() {
    assert_export_is_clean(true);
}
