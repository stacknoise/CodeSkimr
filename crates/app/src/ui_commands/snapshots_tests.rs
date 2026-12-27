//! The list of the kept snapshots (ADR 0155), through the path the server takes.

use serde_json::{Value, json};

use super::scans_tests::{rescan_twice, rescan_with_new_file};
use super::tests::Fixture;

fn snapshots(fixture: &Fixture, project: u64) -> Vec<Value> {
    fixture
        .call("snapshots.list", json!({ "project": project }))
        .unwrap()["snapshots"]
        .as_array()
        .unwrap()
        .clone()
}

#[test]
fn a_scanned_project_lists_its_snapshot_with_its_languages_and_steps() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    let rows = snapshots(&fixture, id);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["mode"], "full");
    assert_eq!(rows[0]["confirmed"], 0);
    assert_eq!(rows[0]["last_confirmed"], Value::Null);
    assert_eq!(rows[0]["scans"], json!([rows[0]["scan"]]));
    assert!(rows[0]["files"].as_u64().unwrap() > 0, "{}", rows[0]);
    assert!(rows[0]["symbols"].as_u64().unwrap() > 0, "{}", rows[0]);
    assert_ne!(rows[0]["languages"].as_array().unwrap().len(), 0);
    assert_ne!(rows[0]["steps"].as_array().unwrap().len(), 0);
}

#[test]
fn scans_that_find_nothing_confirm_the_snapshot_and_do_not_add_one() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    rescan_twice(&fixture, id);
    let rows = snapshots(&fixture, id);
    assert_eq!(rows.len(), 1, "no new snapshot");
    assert_eq!(rows[0]["confirmed"], 2);
    assert!(rows[0]["last_confirmed"].is_i64());
    assert_eq!(rows[0]["scans"].as_array().unwrap().len(), 3);
}

#[test]
fn a_changed_file_adds_a_snapshot_that_counts_it_newest_first() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    rescan_with_new_file(&fixture, id);
    let rows = snapshots(&fixture, id);
    assert_eq!(rows.len(), 2);
    assert!(rows[0]["snapshot"].as_u64() > rows[1]["snapshot"].as_u64());
    assert_eq!(rows[0]["mode"], "incremental");
    assert_eq!(rows[0]["files_changed"], 1);
    assert_eq!(rows[1]["files_changed"], Value::Null, "the first one");
}

#[test]
fn a_project_without_a_scan_has_no_snapshot_and_an_unknown_one_is_refused() {
    let fixture = Fixture::installed(None);
    assert_eq!(
        fixture.call("snapshots.list", json!({ "project": 999 })),
        Err("PRJ-201")
    );
}

#[test]
fn a_base_no_scan_read_is_not_found_and_an_unknown_project_is_refused() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    for (kind, name) in [("tag", "v9.9"), ("branch", "gone"), ("commit", "0123456")] {
        assert_eq!(
            fixture.call(
                "snapshots.resolve_base",
                json!({ "project": id, "kind": kind, "name": name })
            ),
            Err("CMP-403"),
            "{kind}"
        );
    }
    assert_eq!(
        fixture.call(
            "snapshots.resolve_base",
            json!({ "project": 999, "kind": "tag", "name": "v1" })
        ),
        Err("PRJ-201")
    );
}

#[test]
fn the_git_history_is_off_until_the_owner_switches_it_on_and_nothing_stored_shows_names() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    let shown = fixture
        .call("git_history.get", json!({ "project": id }))
        .unwrap();
    assert_eq!(shown["enabled"], false);
    assert_eq!(shown["depth_months"], 12);
    assert_eq!(shown["display"], "name");
    assert_eq!(shown["names_in_exports"], false);
    assert_eq!(
        (shown["commits"].as_u64(), shown["authors"].as_u64()),
        (Some(0), Some(0))
    );
    assert_eq!(
        fixture.call("git_history.get", json!({ "project": 999 })),
        Err("PRJ-201")
    );
}

#[test]
fn changing_or_deleting_the_git_history_is_for_the_screen_only() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    let set = json!({
        "project": id, "enabled": true, "depth_months": 12,
        "display": "name", "names_in_exports": true, "confirm_names": true,
    });
    assert_eq!(fixture.call("git_history.set", set), Err("API-402"));
    assert_eq!(
        fixture.call("git_history.clear", json!({ "project": id })),
        Err("API-402")
    );
    let shown = fixture
        .call("git_history.get", json!({ "project": id }))
        .unwrap();
    assert_eq!(shown["names_in_exports"], false, "nothing was changed");
}

#[test]
fn the_commits_of_a_file_are_empty_while_the_history_is_off_and_a_bad_path_is_refused() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    let found = fixture
        .call(
            "git_history.file",
            json!({ "project": id, "path": "src/a.rs" }),
        )
        .unwrap();
    assert_eq!(found["enabled"], false);
    assert_eq!(found["commits"].as_array().map(Vec::len), Some(0));
    for path in ["", "a\nb"] {
        assert_eq!(
            fixture.call("git_history.file", json!({ "project": id, "path": path })),
            Err("PRJ-117"),
            "{path:?}"
        );
    }
    assert_eq!(
        fixture.call("git_history.file", json!({ "project": 999, "path": "a" })),
        Err("PRJ-201")
    );
}

/// Switches the Git history of project `id` on and stores one commit of `src/a.rs` by a named
/// author.
fn with_one_commit(fixture: &Fixture, id: u64) {
    let change = codeskimr_domain::GitFileChange::path_only("src/a.rs".to_owned());
    with_commit_of(fixture, id, change);
}

/// Switches the Git history of project `id` on and stores one commit, "fix #5" by a named author,
/// that made `change`.
fn with_commit_of(fixture: &Fixture, id: u64, change: codeskimr_domain::GitFileChange) {
    use codeskimr_application::ports::GitHistoryStore;
    use codeskimr_domain::{CommitHash, GitCommitRead, GitHistorySettings, ProjectId};

    let store = codeskimr_storage::SqliteStore::open(
        &fixture.locations.database(),
        std::num::NonZeroU32::MIN,
    )
    .unwrap();
    let project = ProjectId::new(id);
    let settings = GitHistorySettings {
        enabled: true,
        ..GitHistorySettings::default()
    };
    store.store_git_settings(project, &settings).unwrap();
    let commit = GitCommitRead {
        hash: CommitHash::new("c".repeat(40)).unwrap(),
        committed: 7,
        author_email: "canary@example.org".to_owned(),
        author_name: "Canary Person".to_owned(),
        subject: "fix #5".to_owned(),
        files: vec![change],
    };
    store.import_git_commits(project, &[commit]).unwrap();
}

#[test]
fn an_agent_gets_the_pseudonym_of_the_author_and_never_the_name() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    with_one_commit(&fixture, id);
    let input = json!({ "project": id, "path": "src/a.rs" });
    let found = fixture.call("git_history.file", input).unwrap();
    let text = found.to_string();
    assert!(
        !text.contains("Canary") && !text.contains("canary@"),
        "{text}"
    );
    assert!(
        found["commits"][0]["author"]
            .as_str()
            .unwrap()
            .starts_with("P-")
    );
    assert_eq!(found["commits"][0]["tickets"][0], "#5");
}

#[test]
fn the_tickets_of_commits_reach_an_agent_without_the_name() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    with_one_commit(&fixture, id);
    let listed = fixture
        .call("git_history.tickets", json!({ "project": id }))
        .unwrap();
    assert_eq!(listed["tickets"][0]["ticket"], "#5");
    assert_eq!(listed["tickets"][0]["commits"], 1);
    assert_eq!(
        listed["without_ticket"], 0,
        "the only commit names a ticket"
    );
    assert_eq!(listed["tickets"][0]["title"], "fix #5");
    assert_eq!(listed["tickets"][0]["files"], 1);
    assert_eq!(listed["tickets"][0]["authors"], 1, "the number, not who");
    assert!(
        !listed.to_string().contains("Canary"),
        "no name in the list of tickets"
    );
    let input = json!({ "project": id, "ticket": "#5" });
    let shown = fixture.call("git_history.ticket", input).unwrap();
    let text = shown.to_string();
    assert!(
        !text.contains("Canary") && !text.contains("canary@"),
        "{text}"
    );
    assert_eq!(shown["commits"][0]["files"][0]["path"], "src/a.rs");
    let bad = json!({ "project": id, "ticket": "a b" });
    assert_eq!(fixture.call("git_history.ticket", bad), Err("PRJ-118"));
}

#[test]
fn a_project_that_shows_no_author_does_not_count_the_people_of_a_ticket_either() {
    use codeskimr_application::ports::GitHistoryStore;
    use codeskimr_domain::{AuthorDisplay, GitHistorySettings, ProjectId};

    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    with_one_commit(&fixture, id);
    let store = codeskimr_storage::SqliteStore::open(
        &fixture.locations.database(),
        std::num::NonZeroU32::MIN,
    )
    .unwrap();
    let off = GitHistorySettings {
        enabled: true,
        display: AuthorDisplay::Off,
        ..GitHistorySettings::default()
    };
    store.store_git_settings(ProjectId::new(id), &off).unwrap();
    let listed = fixture
        .call("git_history.tickets", json!({ "project": id }))
        .unwrap();
    assert_eq!(listed["tickets"][0]["authors"], serde_json::Value::Null);
    assert_eq!(listed["tickets"][0]["files"], 1, "files are not people");
}

#[test]
fn the_lines_of_a_symbol_leave_out_a_commit_without_known_lines() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    with_one_commit(&fixture, id);
    let input = json!({ "project": id, "path": "src/a.rs", "first_line": 1, "last_line": 9 });
    let found = fixture.call("git_history.file", input).unwrap();
    assert_eq!(found["approximate"], true);
    assert_eq!(found["commits"].as_array().map(Vec::len), Some(0));
}

#[test]
fn the_history_of_symbols_is_empty_while_off_and_holds_no_author_while_on() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    let symbols = json!([{ "id": 4, "first_line": 1, "last_line": 9 }]);
    let input = json!({ "project": id, "path": "src/a.rs", "symbols": symbols });
    let off = fixture.call("git_history.symbols", input.clone()).unwrap();
    assert_eq!(off["enabled"], false);
    assert_eq!(off["symbols"].as_array().map(Vec::len), Some(0));
    with_one_commit(&fixture, id);
    let on = fixture.call("git_history.symbols", input).unwrap();
    assert_eq!(on["enabled"], true);
    assert_eq!(on["symbols"][0]["id"], 4);
    assert_eq!(
        on["symbols"][0]["last"],
        serde_json::Value::Null,
        "lines unknown"
    );
    assert_eq!(
        on["symbols"][0]["months"].as_array().map(Vec::len),
        Some(12)
    );
    let text = on.to_string();
    assert!(!text.contains("Canary") && !text.contains("canary@") && !text.contains("P-"));
    let bad = json!({ "project": id, "path": "", "symbols": [] });
    assert_eq!(fixture.call("git_history.symbols", bad), Err("PRJ-117"));
    let unknown = json!({ "project": 999, "path": "a", "symbols": [] });
    assert_eq!(fixture.call("git_history.symbols", unknown), Err("PRJ-201"));
}

#[test]
fn the_symbols_of_a_ticket_are_the_ones_whose_lines_its_commits_changed() {
    use codeskimr_domain::{ChangedLines, GitFileChange};

    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    let input = json!({ "project": id, "ticket": "#5" });
    let off = fixture
        .call("git_history.ticket_symbols", input.clone())
        .unwrap();
    assert_eq!(off["enabled"], false);
    let line_of_add = ChangedLines::new(5, 5).unwrap();
    let change = GitFileChange {
        path: "Calculator.cs".to_owned(),
        added: 1,
        removed: 1,
        ranges: vec![line_of_add],
    };
    with_commit_of(&fixture, id, change);
    let on = fixture.call("git_history.ticket_symbols", input).unwrap();
    assert_eq!(on["enabled"], true);
    assert_eq!(on["scanned"], true);
    let names = symbol_names(&on);
    assert_eq!(
        names,
        ["Demo.Calculator.Add"],
        "the type is not listed again"
    );
    assert_eq!(on["symbols"][0]["commits"], 1);
    assert_eq!(on["symbols"][0]["path"], "Calculator.cs");
    let text = on.to_string();
    assert!(!text.contains("Canary") && !text.contains("canary@") && !text.contains("P-"));
}

#[test]
fn the_symbols_of_a_bad_ticket_or_an_unknown_project_are_refused() {
    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    let bad = json!({ "project": id, "ticket": "a b" });
    assert_eq!(
        fixture.call("git_history.ticket_symbols", bad),
        Err("PRJ-118")
    );
    let unknown = json!({ "project": 999, "ticket": "#5" });
    assert_eq!(
        fixture.call("git_history.ticket_symbols", unknown),
        Err("PRJ-201")
    );
}

#[test]
fn the_symbols_of_a_ticket_leave_out_every_container_of_a_touched_member() {
    use codeskimr_domain::{ChangedLines, GitFileChange};

    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    let change = GitFileChange {
        path: "Calculator.cs".to_owned(),
        added: 9,
        removed: 0,
        ranges: vec![ChangedLines::new(1, 9).unwrap()],
    };
    with_commit_of(&fixture, id, change);
    let on = fixture
        .call(
            "git_history.ticket_symbols",
            json!({ "project": id, "ticket": "#5" }),
        )
        .unwrap();
    let names = symbol_names(&on);
    assert_eq!(names, ["Demo.Calculator.Add"]);
    assert_eq!(on["more"], false);
}

#[test]
fn a_project_without_a_scan_has_no_symbols_of_a_ticket_and_says_so() {
    use codeskimr_domain::{ChangedLines, GitFileChange};

    let fixture = Fixture::installed(None);
    let id = 7;
    fixture.registered(id);
    let change = GitFileChange {
        path: "Calculator.cs".to_owned(),
        added: 1,
        removed: 0,
        ranges: vec![ChangedLines::new(5, 5).unwrap()],
    };
    with_commit_of(&fixture, id, change);
    let on = fixture
        .call(
            "git_history.ticket_symbols",
            json!({ "project": id, "ticket": "#5" }),
        )
        .unwrap();
    assert_eq!(on["enabled"], true);
    assert_eq!(on["scanned"], false);
    assert_eq!(on["symbols"].as_array().map(Vec::len), Some(0));
}

#[test]
fn the_list_of_tickets_counts_the_symbols_like_the_list_of_one_ticket() {
    use codeskimr_domain::{ChangedLines, GitFileChange};

    let fixture = Fixture::installed(None);
    let id = fixture.scanned();
    let change = GitFileChange {
        path: "Calculator.cs".to_owned(),
        added: 1,
        removed: 1,
        ranges: vec![ChangedLines::new(5, 5).unwrap()],
    };
    with_commit_of(&fixture, id, change);
    let list = fixture
        .call("git_history.tickets", json!({ "project": id }))
        .unwrap();
    let one = fixture
        .call(
            "git_history.ticket_symbols",
            json!({ "project": id, "ticket": "#5" }),
        )
        .unwrap();
    assert_eq!(list["tickets"][0]["ticket"], "#5");
    assert_eq!(list["tickets"][0]["symbols"], symbol_names(&one).len());
}

#[test]
fn a_ticket_of_a_project_without_a_scan_has_no_symbol_count() {
    use codeskimr_domain::{ChangedLines, GitFileChange};

    let fixture = Fixture::installed(None);
    let id = 7;
    fixture.registered(id);
    let change = GitFileChange {
        path: "Calculator.cs".to_owned(),
        added: 1,
        removed: 0,
        ranges: vec![ChangedLines::new(5, 5).unwrap()],
    };
    with_commit_of(&fixture, id, change);
    let list = fixture
        .call("git_history.tickets", json!({ "project": id }))
        .unwrap();
    assert_eq!(list["tickets"][0]["symbols"], serde_json::Value::Null);
}

/// The names of the symbols in an answer of `git_history.ticket_symbols`.
fn symbol_names(answer: &serde_json::Value) -> Vec<&str> {
    answer["symbols"]
        .as_array()
        .unwrap()
        .iter()
        .map(|symbol| symbol["name"].as_str().unwrap())
        .collect()
}

/// The commands of the releases through the path the server takes (ADR 0290).
mod releases {

    use serde_json::{Value, json};

    use super::super::scans_tests::rescan_with_new_file;
    use super::super::stats_tests::project;
    use super::super::tests::Fixture;
    use crate::principal;

    const NAME: &str = "v2.3.0";

    /// The ids of the kept snapshots of project `id`, newest first.
    fn snapshot_ids(fixture: &Fixture, id: u64) -> Vec<u64> {
        let list = fixture
            .call("snapshots.list", json!({ "project": id }))
            .unwrap();
        list["snapshots"]
            .as_array()
            .unwrap()
            .iter()
            .map(|snapshot| snapshot["snapshot"].as_u64().unwrap())
            .collect()
    }

    /// A project with two snapshots, the older one named `NAME`: its id and the two snapshot ids.
    fn named_project(fixture: &Fixture) -> (u64, Vec<u64>) {
        let id = project(fixture);
        rescan_with_new_file(fixture, id);
        let snapshots = snapshot_ids(fixture, id);
        fixture
            .call(
                "releases.name",
                json!({ "project": id, "snapshot": snapshots[1], "name": NAME, "note": "Winter" }),
            )
            .unwrap();
        (id, snapshots)
    }

    fn releases(fixture: &Fixture, id: u64) -> Vec<Value> {
        fixture
            .call("releases.list", json!({ "project": id }))
            .unwrap()["releases"]
            .as_array()
            .unwrap()
            .clone()
    }

    #[test]
    fn a_named_snapshot_is_a_release_that_the_list_shows_with_its_note() {
        let fixture = Fixture::installed(None);
        let (id, snapshots) = named_project(&fixture);
        let list = releases(&fixture, id);
        assert_eq!(list.len(), 1, "{list:?}");
        assert_eq!(list[0]["name"], json!(NAME));
        assert_eq!(list[0]["note"], json!("Winter"));
        assert_eq!(list[0]["snapshot"], json!(snapshots[1]));
    }

    #[test]
    fn a_release_is_not_deleted_as_a_snapshot_and_only_with_its_typed_name() {
        let fixture = Fixture::installed(None);
        let (id, snapshots) = named_project(&fixture);
        let as_snapshot = fixture.call(
            "snapshots.delete",
            json!({ "project": id, "snapshots": [snapshots[1]] }),
        );
        assert_eq!(as_snapshot, Err("PRJ-132"));
        let wrong = fixture.call(
            "releases.delete",
            json!({ "project": id, "snapshot": snapshots[1], "typed": "v9" }),
        );
        assert_eq!(wrong, Err("PRJ-133"));
        assert_eq!(snapshot_ids(&fixture, id), snapshots);

        fixture
            .call(
                "releases.delete",
                json!({ "project": id, "snapshot": snapshots[1], "typed": NAME }),
            )
            .unwrap();
        assert_eq!(snapshot_ids(&fixture, id), vec![snapshots[0]]);
        assert_eq!(releases(&fixture, id).len(), 0);
    }

    #[test]
    fn taking_the_name_off_makes_it_a_snapshot_that_deletes_like_one() {
        let fixture = Fixture::installed(None);
        let (id, snapshots) = named_project(&fixture);
        fixture
            .call(
                "releases.clear",
                json!({ "project": id, "snapshot": snapshots[1] }),
            )
            .unwrap();
        assert_eq!(releases(&fixture, id).len(), 0);
        let deleted = fixture
            .call(
                "snapshots.delete",
                json!({ "project": id, "snapshots": [snapshots[1]] }),
            )
            .unwrap();
        assert_eq!(deleted["deleted"], json!(1));
    }

    #[test]
    fn a_bad_name_and_a_taken_name_are_refused_with_their_codes() {
        let fixture = Fixture::installed(None);
        let (id, snapshots) = named_project(&fixture);
        for (name, code) in [("", "PRJ-130"), (NAME, "PRJ-131")] {
            let refused = fixture.call(
                "releases.name",
                json!({ "project": id, "snapshot": snapshots[0], "name": name }),
            );
            assert_eq!(refused, Err(code));
        }
    }

    #[test]
    fn only_a_caller_who_may_manage_names_and_deletes_releases() {
        let fixture = Fixture::installed(None);
        let (id, snapshots) = named_project(&fixture);
        for (command, extra) in [
            ("releases.name", json!({ "name": "v9" })),
            ("releases.clear", json!({})),
            ("releases.delete", json!({ "typed": NAME })),
        ] {
            let mut input = json!({ "project": id, "snapshot": snapshots[1] });
            input
                .as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            let refused = fixture.call_as(principal::reader(), command, input);
            assert_eq!(refused, Err("AUTH-401"), "{command}");
        }
        let list = fixture.call_as(
            principal::reader(),
            "releases.list",
            json!({ "project": id }),
        );
        assert!(list.is_ok(), "a reader lists the releases");
    }
}
