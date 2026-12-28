//! The hotspots and the change coupling from the Git history (ADR 0263, package 4), through the path
//! the server takes.

use serde_json::json;

use crate::ui_commands::tests::Fixture;

#[test]
fn the_hotspots_are_off_while_the_history_is_off() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    let answer = fixture
        .call("git_history.hotspots", json!({ "project": id }))
        .unwrap();
    assert_eq!(answer["enabled"], false);
    assert_eq!(answer["files"], json!([]));
    assert_eq!(answer["months"], 3);
}

#[test]
fn the_months_are_cut_to_the_limits_and_an_unknown_project_is_refused() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    let long = fixture
        .call(
            "git_history.hotspots",
            json!({ "project": id, "months": 9999 }),
        )
        .unwrap();
    assert_eq!(long["months"], 60);
    let unknown = fixture.call("git_history.hotspots", json!({ "project": 999 }));
    assert_eq!(unknown, Err("PRJ-201"));
}

#[test]
fn the_coupling_is_off_while_the_history_is_off_and_cuts_the_months() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    let answer = fixture
        .call(
            "git_history.coupling",
            json!({ "project": id, "months": 9999 }),
        )
        .unwrap();
    assert_eq!(
        (answer["enabled"].clone(), answer["months"].clone()),
        (json!(false), json!(60))
    );
    assert_eq!(answer["pairs"], json!([]));
    let unknown = fixture.call("git_history.coupling", json!({ "project": 999 }));
    assert_eq!(unknown, Err("PRJ-201"));
}

/// Switches the history of project `id` on and stores `count` commits that each changed both files,
/// made a day ago; the commits come in as the import stores them.
fn with_commits_of_two_files(fixture: &Fixture, id: u64, count: u8) {
    use codeskimr_application::ports::GitHistoryStore;
    use codeskimr_domain::{CommitHash, GitCommitRead, GitFileChange, ProjectId};

    let store = fixture.store_with_history(id);
    let project = ProjectId::new(id);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let commits: Vec<GitCommitRead> = (1..=count)
        .map(|number| GitCommitRead {
            hash: CommitHash::new(format!("{number:0>40}")).unwrap(),
            committed: i64::try_from(now).unwrap() - 86_400 + i64::from(number),
            author_email: "person@example.org".to_owned(),
            author_name: "Example Person".to_owned(),
            subject: format!("change {number}"),
            files: ["src/a.rs", "src/b.rs"]
                .map(|path| GitFileChange::path_only(path.to_owned()))
                .to_vec(),
        })
        .collect();
    store.import_git_commits(project, &commits).unwrap();
}

#[test]
fn stored_commits_that_changed_two_files_come_out_as_one_coupled_pair() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    with_commits_of_two_files(&fixture, id, 3);
    let answer = fixture
        .call(
            "git_history.coupling",
            json!({ "project": id, "min_shared": 1 }),
        )
        .unwrap();
    assert_eq!(answer["enabled"], true);
    assert_eq!(answer["pairs"].as_array().map(Vec::len), Some(1));
    let pair = &answer["pairs"][0];
    assert_eq!(
        (pair["a"].as_str(), pair["b"].as_str()),
        (Some("src/a.rs"), Some("src/b.rs"))
    );
    assert_eq!(
        (
            pair["shared"].clone(),
            pair["changes_a"].clone(),
            pair["coupling"].clone()
        ),
        (json!(3), json!(3), json!(100))
    );
    let hidden = u64::from(pair["hidden"].as_bool().unwrap());
    assert_eq!(
        answer["hidden"].as_u64(),
        Some(hidden),
        "the count follows the pair"
    );
}
