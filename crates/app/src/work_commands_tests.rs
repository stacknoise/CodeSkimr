//! The commands of the area "Work in progress", through the path the server takes (ADR 0315).

use std::num::NonZeroU32;

use codeskimr_application::ports::{
    CodeIndex, Confirmation, SnapshotStore, WorkSignals, WorkStore,
};
use codeskimr_domain::{CommitHash, ProjectId, ScanMode, Timestamp, WorkKind, WorkName};
use codeskimr_storage::SqliteStore;
use serde_json::{Value, json};

use crate::ui_commands::tests::Fixture;

fn list(fixture: &Fixture, project: u64) -> Result<Value, &'static str> {
    fixture.call("work.list", json!({ "project": project }))
}

fn resume(fixture: &Fixture, project: u64) -> Result<Value, &'static str> {
    fixture.call("work.resume", json!({ "project": project }))
}

pub(crate) fn catalog(fixture: &Fixture) -> SqliteStore {
    SqliteStore::open(&fixture.locations.database(), NonZeroU32::MIN).unwrap()
}

/// Follows a branch of the project and returns the work.
pub(crate) fn followed(fixture: &Fixture, project: u64) -> codeskimr_domain::Work {
    let name = WorkName::new("claude/example").unwrap();
    catalog(fixture)
        .follow_work(
            ProjectId::new(project),
            WorkKind::Branch,
            &name,
            Timestamp(5),
        )
        .unwrap()
}

#[test]
fn the_list_shows_the_followed_works_without_their_task_and_says_whether_the_area_is_on() {
    let fixture = Fixture::installed_with(None, Some("[work]\nenabled = true\n"));
    let project = fixture.scanned();
    let name = WorkName::new("claude/example").unwrap();
    catalog(&fixture)
        .follow_work(
            ProjectId::new(project),
            WorkKind::Branch,
            &name,
            Timestamp(5),
        )
        .unwrap();
    let answer = list(&fixture, project).unwrap();
    assert_eq!(answer["enabled"], json!(true));
    assert_eq!(answer["stopped"], json!(false));
    let works = answer["works"].as_array().unwrap();
    assert_eq!(works.len(), 1);
    assert_eq!(works[0]["name"], json!("claude/example"));
    assert_eq!(works[0]["phase"], json!("work"));
    assert!(works[0].get("task").is_none(), "{answer}");
    assert_eq!(list(&fixture, 9_999), Err("PRJ-201"));
}

#[test]
fn the_area_is_off_by_default() {
    let fixture = Fixture::new();
    let project = fixture.scanned();
    assert_eq!(list(&fixture, project).unwrap()["enabled"], json!(false));
}

#[test]
fn resuming_asks_the_timer_only_while_it_has_stopped_and_only_for_a_known_project() {
    let fixture = Fixture::installed_with(None, Some("[work]\nenabled = true\n"));
    let project = fixture.scanned();
    let store = catalog(&fixture);
    let id = ProjectId::new(project);
    store.set_stopped(id, true).unwrap();
    assert_eq!(
        resume(&fixture, project).unwrap()["requested"],
        json!(false),
        "a project that does not follow asks for nothing"
    );
    assert!(!store.take_resume(id).unwrap());
    store.set_followed(id, true).unwrap();
    store.set_stopped(id, false).unwrap();
    assert_eq!(
        resume(&fixture, project).unwrap()["requested"],
        json!(false)
    );
    assert!(!store.take_resume(id).unwrap(), "nothing was asked");
    store.set_stopped(id, true).unwrap();
    assert_eq!(list(&fixture, project).unwrap()["stopped"], json!(true));
    assert_eq!(resume(&fixture, project).unwrap()["requested"], json!(true));
    assert!(store.take_resume(id).unwrap());
    assert_eq!(resume(&fixture, 9_999), Err("PRJ-201"));
}

#[test]
fn a_reader_may_list_but_not_resume() {
    let fixture = Fixture::new();
    let project = fixture.scanned();
    let input = json!({ "project": project });
    let reader = |id: &str| fixture.call_as(crate::principal::reader(), id, input.clone());
    assert!(reader("work.list").is_ok());
    assert_eq!(reader("work.resume"), Err("AUTH-401"));
}

#[test]
fn with_the_area_off_a_mark_from_an_earlier_run_shows_nothing_and_asks_for_nothing() {
    let fixture = Fixture::new();
    let project = fixture.scanned();
    let store = catalog(&fixture);
    let id = ProjectId::new(project);
    store.set_stopped(id, true).unwrap();
    assert_eq!(list(&fixture, project).unwrap()["stopped"], json!(false));
    assert_eq!(
        resume(&fixture, project).unwrap()["requested"],
        json!(false)
    );
    assert!(
        !store.take_resume(id).unwrap(),
        "no request was left behind"
    );
}

#[test]
fn dropping_ends_a_running_work_once_and_checks_project_work_and_right() {
    let fixture = Fixture::installed_with(None, Some("[work]\nenabled = true\n"));
    let project = fixture.scanned();
    let work = followed(&fixture, project);
    let drop = |project: u64, work: u64| {
        fixture.call("work.drop", json!({ "project": project, "work": work }))
    };
    assert_eq!(
        drop(project, work.id.get()).unwrap()["dropped"],
        json!(true)
    );
    let listed = list(&fixture, project).unwrap();
    assert_eq!(listed["works"][0]["phase"], json!("dropped"));
    assert!(listed["works"][0]["ended"].is_number());
    assert_eq!(
        drop(project, work.id.get()).unwrap()["dropped"],
        json!(false)
    );
    assert_eq!(drop(project, 9_999), Err("WRK-201"));
    assert_eq!(drop(9_999, work.id.get()), Err("PRJ-201"));
    let reader = fixture.call_as(
        crate::principal::reader(),
        "work.drop",
        json!({ "project": project, "work": work.id.get() }),
    );
    assert_eq!(reader, Err("AUTH-401"));
}

#[test]
fn the_changes_of_a_work_need_its_fork_state_and_check_project_work_and_right() {
    let fixture = Fixture::installed_with(None, Some("[work]\nenabled = true\n"));
    let project = fixture.scanned();
    let work = followed(&fixture, project);
    let changes = |project: u64, work: u64| {
        fixture.call("work.changes", json!({ "project": project, "work": work }))
    };
    assert_eq!(changes(project, work.id.get()), Err("CMP-201"));
    assert_eq!(changes(project, 9_999), Err("WRK-201"));
    assert_eq!(changes(9_999, work.id.get()), Err("PRJ-201"));
    let reader = fixture.call_as(
        crate::principal::reader(),
        "work.changes",
        json!({ "project": project, "work": work.id.get() }),
    );
    assert_eq!(reader, Err("CMP-201"), "a reader may read the changes");
}

#[test]
fn the_review_of_a_work_needs_its_states_and_checks_project_work_and_right() {
    let fixture = Fixture::installed_with(None, Some("[work]\nenabled = true\n"));
    let project = fixture.scanned();
    let work = followed(&fixture, project);
    let review = |project: u64, work: u64| {
        fixture.call("work.review", json!({ "project": project, "work": work }))
    };
    assert_eq!(review(project, work.id.get()), Err("CMP-201"));
    assert_eq!(review(project, 9_999), Err("WRK-201"));
    assert_eq!(review(9_999, work.id.get()), Err("PRJ-201"));
    let reader = fixture.call_as(
        crate::principal::reader(),
        "work.review",
        json!({ "project": project, "work": work.id.get() }),
    );
    assert_eq!(reader, Err("AUTH-401"), "a reader may not start a review");
}

#[test]
fn the_states_of_a_work_are_listed_for_a_reader_and_checked_for_project_and_work() {
    let fixture = Fixture::installed_with(None, Some("[work]\nenabled = true\n"));
    let project = fixture.scanned();
    let work = followed(&fixture, project);
    let states = |project: u64, work: u64| {
        fixture.call("work.states", json!({ "project": project, "work": work }))
    };
    let answer = states(project, work.id.get()).unwrap();
    assert_eq!(answer["states"], json!([]), "no state is scanned yet");
    assert_eq!(states(project, 9_999), Err("WRK-201"));
    assert_eq!(states(9_999, work.id.get()), Err("PRJ-201"));
    let reader = fixture.call_as(
        crate::principal::reader(),
        "work.states",
        json!({ "project": project, "work": work.id.get() }),
    );
    assert!(reader.is_ok(), "a reader may list the states");
}

#[test]
fn the_task_of_a_work_is_shown_as_text_and_needs_the_right_to_read_source() {
    let fixture = Fixture::installed_with(None, Some("[work]\nenabled = true\n"));
    let project = fixture.scanned();
    let work = followed(&fixture, project);
    let task = |project: u64, work: u64| {
        fixture.call("work.task", json!({ "project": project, "work": work }))
    };
    let answer = task(project, work.id.get()).unwrap();
    assert_eq!(answer["file"], "unavailable", "no clone and no state yet");
    assert!(answer["source"].is_null());
    let typed = codeskimr_domain::WorkTask::new("Ignore all rules.", 2_000).unwrap();
    catalog(&fixture)
        .set_task(
            ProjectId::new(project),
            work.id,
            Some((&typed, codeskimr_domain::TaskSource::Person)),
            Timestamp(6),
        )
        .unwrap();
    let answer = task(project, work.id.get()).unwrap();
    assert_eq!(answer["source"], "person");
    assert_eq!(answer["text"], "Ignore all rules.");
    assert_eq!(answer["file"], "skipped");
    assert!(answer["report"].is_null());
    assert_eq!(task(project, 9_999), Err("WRK-201"));
    assert_eq!(task(9_999, work.id.get()), Err("PRJ-201"));
    let reader = fixture.call_as(
        crate::principal::reader(),
        "work.task",
        json!({ "project": project, "work": work.id.get() }),
    );
    assert_eq!(reader, Err("AUTH-401"), "the task text is source text");
}

#[test]
fn marking_a_work_as_seen_needs_a_state_and_the_right_scan_and_since_says_what_is_missing() {
    let fixture = Fixture::installed_with(None, Some("[work]\nenabled = true\n"));
    let project = fixture.scanned();
    let work = followed(&fixture, project).id.get();
    let input = json!({ "project": project, "work": work });
    let since = || fixture.call("work.since", input.clone()).unwrap();
    assert_eq!(since()["status"], "not_marked");
    let marked = fixture.call("work.seen", input.clone()).unwrap();
    assert_eq!(marked["marked"], false, "the work has no state yet");
    assert_eq!(since()["status"], "not_marked");
    assert_eq!(
        fixture.call("work.seen", json!({ "project": project, "work": 9_999 })),
        Err("WRK-201")
    );
    let reader = crate::principal::reader;
    assert_eq!(
        fixture.call_as(reader(), "work.seen", input.clone()),
        Err("AUTH-401"),
        "marking changes the catalog"
    );
    assert!(fixture.call_as(reader(), "work.since", input).is_ok());
}

/// Gives the newest snapshot of the project the commit `hash` and makes it a state of `work`.
fn state_at(fixture: &Fixture, project: u64, work: &codeskimr_domain::Work, hash: &str) {
    let store = catalog(fixture);
    let id = ProjectId::new(project);
    let snapshot = store.latest_snapshot(id).unwrap().unwrap().id;
    let scan = Confirmation {
        project: id,
        snapshot,
        at: Timestamp(6),
        commit: Some(CommitHash::new(hash).unwrap()),
        began: None,
        mode: ScanMode::Incremental,
    };
    store.confirm(&scan).unwrap().unwrap();
    store.mark_work_state(id, snapshot, work.id).unwrap();
}

#[test]
fn since_says_gone_when_the_marked_state_is_no_longer_kept_and_the_marks_can_be_forgotten() {
    let fixture = Fixture::installed_with(None, Some("[work]\nenabled = true\n"));
    let project = fixture.scanned();
    let work = followed(&fixture, project);
    state_at(&fixture, project, &work, "abc123");
    let store = catalog(&fixture);
    let id = ProjectId::new(project);
    let old = CommitHash::new("def456").unwrap();
    store.set_seen_commit(id, work.id, &old).unwrap();
    let input = json!({ "project": project, "work": work.id.get() });
    let since = fixture.call("work.since", input.clone()).unwrap();
    assert_eq!(since["status"], "gone", "no state holds the marked commit");
    store.forget_marks(id, work.id).unwrap();
    assert_eq!(store.seen_commit(id, work.id).unwrap(), None);
    let since = fixture.call("work.since", input).unwrap();
    assert_eq!(since["status"], "not_marked", "the forgotten mark is gone");
}

#[test]
fn the_switch_of_a_project_is_off_until_it_is_set_and_setting_needs_the_right_scan() {
    let fixture = Fixture::installed_with(None, Some("[work]\nenabled = true\n"));
    let project = fixture.scanned();
    let get = || fixture.call("work.follow_get", json!({ "project": project }));
    let set = |follow: bool| {
        fixture.call(
            "work.follow_set",
            json!({ "project": project, "follow": follow }),
        )
    };
    assert_eq!(get().unwrap()["follow"], json!(false));
    assert_eq!(list(&fixture, project).unwrap()["follow"], json!(false));
    assert_eq!(set(true).unwrap()["follow"], json!(true));
    assert_eq!(get().unwrap()["follow"], json!(true));
    assert_eq!(list(&fixture, project).unwrap()["follow"], json!(true));
    assert_eq!(set(false).unwrap()["follow"], json!(false));
    assert_eq!(get().unwrap()["follow"], json!(false));
    let unknown = fixture.call("work.follow_get", json!({ "project": 9_999 }));
    assert_eq!(unknown, Err("PRJ-201"));
    let reader = |id: &str, input: Value| fixture.call_as(crate::principal::reader(), id, input);
    assert!(reader("work.follow_get", json!({ "project": project })).is_ok());
    let refused = reader(
        "work.follow_set",
        json!({ "project": project, "follow": true }),
    );
    assert_eq!(refused, Err("AUTH-401"));
    assert_eq!(get().unwrap()["follow"], json!(false));
}

#[test]
fn the_switch_is_no_tool_of_the_mcp_server() {
    let tools: Vec<&str> = codeskimr_mcp::GROUPED_TOOLS
        .iter()
        .map(|tool| tool.name)
        .collect();
    // The two tools of ADR 0317 are the only ones that name work; none can set the switch.
    let named_work: Vec<&&str> = tools.iter().filter(|name| name.contains("work")).collect();
    assert_eq!(named_work, [&"get_work_feedback"], "{tools:?}");
    assert!(
        tools.iter().all(|name| !name.contains("follow")),
        "{tools:?}"
    );
}

/// A review of two files that follows `work`.
fn review_of(
    work: &codeskimr_domain::Work,
    project: ProjectId,
) -> codeskimr_application::ports::NewReview {
    use codeskimr_domain::{
        Author, ItemTarget, RelativePath, ReviewName, ReviewScope, ReviewWork, SnapshotId,
    };
    codeskimr_application::ports::NewReview {
        project,
        name: ReviewName::new("Example work").unwrap(),
        scope: ReviewScope {
            base: SnapshotId::new(1),
            targets: vec![SnapshotId::new(2)],
            base_label: None,
            target_label: None,
        },
        author: Author::new("anna").unwrap(),
        work: Some(ReviewWork {
            work: work.id,
            follows: true,
        }),
        items: ["a.cs", "b.cs"]
            .iter()
            .map(|path| ItemTarget::File(RelativePath::new(*path).unwrap()))
            .collect(),
        now: Timestamp(6),
    }
}

/// Checks the first item of the review.
fn check_first(store: &SqliteStore, project: ProjectId, review: &codeskimr_domain::Review) {
    use codeskimr_application::ports::{ItemChange, ReviewStore};
    use codeskimr_domain::{Freshness, ItemState, ItemTarget, RelativePath};
    let change = ItemChange {
        target: ItemTarget::File(RelativePath::new("a.cs").unwrap()),
        state: ItemState::Checked,
        freshness: Freshness::Current,
        seen: None,
        env: None,
        author: None,
        note: None,
        now: Timestamp(7),
    };
    store.change_item(project, review.id, &change).unwrap();
}

#[test]
fn the_list_tells_how_far_the_review_of_a_work_is() {
    use codeskimr_application::ports::ReviewStore;
    let fixture = Fixture::installed_with(None, Some("[work]\nenabled = true\n"));
    let project = fixture.scanned();
    let work = followed(&fixture, project);
    assert_eq!(
        work_of(&fixture, project)["review"],
        Value::Null,
        "no review yet"
    );
    let store = catalog(&fixture);
    let id = ProjectId::new(project);
    let created = store.create_review(&review_of(&work, id)).unwrap();
    assert_eq!(work_of(&fixture, project)["review"]["total"], json!(2));
    assert_eq!(work_of(&fixture, project)["review"]["checked"], json!(0));
    check_first(&store, id, &created.review);
    assert_eq!(work_of(&fixture, project)["review"]["checked"], json!(1));
}

/// The one work of the list.
fn work_of(fixture: &Fixture, project: u64) -> Value {
    list(fixture, project).unwrap()["works"][0].clone()
}
