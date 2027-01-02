//! The works of a project through the catalog of all projects (ADR 0315).
#![cfg(test)]

mod common;

use std::num::NonZeroU32;

use codeskimr_application::ports::{ProjectGroups, WorkSignals, WorkStore};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{
    CommitHash, FolderPath, ProjectId, ProjectName, ProjectSource, Timestamp, WorkId, WorkKind,
    WorkName,
};
use codeskimr_storage::SqliteStore;

/// Adds a folder project named `app` and returns its group.
fn app_group(store: &SqliteStore) -> codeskimr_application::ports::ProjectGroup {
    let source = ProjectSource::Folder(FolderPath::new("/work/app").unwrap());
    store
        .add_group(ProjectName::new("app").unwrap(), source, &[])
        .unwrap()
}

#[test]
fn the_catalog_follows_a_work_in_the_file_of_the_project() {
    let store = SqliteStore::open_in_memory(NonZeroU32::new(3).unwrap()).unwrap();
    let group = app_group(&store);
    let project = group.main.id;
    let name = WorkName::new("claude/example").unwrap();
    let first = store
        .follow_work(project, WorkKind::Branch, &name, Timestamp(1))
        .unwrap();
    let again = store
        .follow_work(project, WorkKind::Branch, &name, Timestamp(2))
        .unwrap();
    assert_eq!(first.id, again.id);
    assert_eq!(store.works(project).unwrap().len(), 1);
    assert_eq!(store.work(project, first.id).unwrap().name, name);
}

#[test]
fn works_of_two_projects_stay_apart_and_an_unknown_project_is_refused() {
    let store = SqliteStore::open_in_memory(NonZeroU32::new(3).unwrap()).unwrap();
    let mut ids = Vec::new();
    for (name, path) in [("one", "/work/one"), ("two", "/work/two")] {
        let source = ProjectSource::Folder(FolderPath::new(path).unwrap());
        let group = store
            .add_group(ProjectName::new(name).unwrap(), source, &[])
            .unwrap();
        ids.push(group.main.id);
    }
    let branch = WorkName::new("claude/same-name").unwrap();
    store
        .follow_work(ids[0], WorkKind::Branch, &branch, Timestamp(1))
        .unwrap();
    assert_eq!(store.works(ids[0]).unwrap().len(), 1);
    assert_eq!(store.works(ids[1]).unwrap().len(), 0);
    let unknown = store.works(ProjectId::new(9_999)).unwrap_err();
    assert_eq!(unknown.code(), ErrorCode::ProjectNotFound);
}

#[test]
fn the_signals_between_the_timer_and_the_commands_are_kept_per_project() {
    let store = SqliteStore::open_in_memory(NonZeroU32::new(3).unwrap()).unwrap();
    let group = app_group(&store);
    let (project, other) = (group.main.id, ProjectId::new(9_999));
    assert!(!store.is_stopped(project).unwrap());
    store.set_stopped(project, true).unwrap();
    assert!(store.is_stopped(project).unwrap());
    assert!(!store.take_resume(project).unwrap(), "nobody asked yet");
    store.request_resume(project).unwrap();
    assert!(
        !store.take_resume(other).unwrap(),
        "another project is not asked"
    );
    assert!(store.take_resume(project).unwrap());
    assert!(
        !store.take_resume(project).unwrap(),
        "taking uses the request up"
    );
}

#[test]
fn the_state_a_person_has_seen_is_kept_per_work_and_project() {
    let store = SqliteStore::open_in_memory(NonZeroU32::new(3).unwrap()).unwrap();
    let group = app_group(&store);
    let project = group.main.id;
    let (one, two) = (WorkId::new(1), WorkId::new(2));
    assert_eq!(store.seen_commit(project, one).unwrap(), None);
    let commit = CommitHash::new("abc123").unwrap();
    store.set_seen_commit(project, one, &commit).unwrap();
    assert_eq!(
        store.seen_commit(project, one).unwrap(),
        Some(commit.clone())
    );
    assert_eq!(store.seen_commit(project, two).unwrap(), None, "per work");
    assert_eq!(store.seen_commit(ProjectId::new(9_999), one).unwrap(), None);
    let newer = CommitHash::new("def456").unwrap();
    store.set_seen_commit(project, one, &newer).unwrap();
    assert_eq!(store.seen_commit(project, one).unwrap(), Some(newer));
}

#[test]
fn forgetting_the_marks_of_a_work_removes_only_its_own() {
    let store = SqliteStore::open_in_memory(NonZeroU32::new(3).unwrap()).unwrap();
    let project = app_group(&store).main.id;
    let (one, two) = (WorkId::new(1), WorkId::new(2));
    let commit = CommitHash::new("abc123").unwrap();
    store.set_seen_commit(project, one, &commit).unwrap();
    store.set_seen_commit(project, two, &commit).unwrap();
    store.forget_marks(project, one).unwrap();
    assert_eq!(store.seen_commit(project, one).unwrap(), None);
    assert_eq!(store.seen_commit(project, two).unwrap(), Some(commit));
    store.forget_marks(project, one).unwrap();
}

/// A store with one project and the id of a work in it.
fn with_work() -> (SqliteStore, ProjectId, WorkId) {
    let store = SqliteStore::open_in_memory(NonZeroU32::new(3).unwrap()).unwrap();
    let project = app_group(&store).main.id;
    let name = WorkName::new("claude/example").unwrap();
    let work = store
        .follow_work(project, WorkKind::Branch, &name, Timestamp(1))
        .unwrap();
    (store, project, work.id)
}

#[test]
fn a_plan_counts_its_versions_and_an_approval_does_not_hold_for_a_newer_plan() {
    use codeskimr_application::ports::{PlanDecision, PlanState, WorkPlans};
    let (store, project, work) = with_work();
    assert_eq!(store.plan(project, work).unwrap(), None);
    let first = store
        .put_plan(project, work, "first idea", Timestamp(10))
        .unwrap();
    assert_eq!((first.version, first.state), (1, PlanState::Waiting));
    let approve = PlanDecision {
        version: 1,
        state: PlanState::Approved,
        comment: Some("go"),
    };
    let decided = store.decide_plan(project, work, approve).unwrap();
    assert_eq!(decided.state, PlanState::Approved);
    assert_eq!(decided.comment.as_deref(), Some("go"));
    let second = store
        .put_plan(project, work, "second idea", Timestamp(20))
        .unwrap();
    assert_eq!(second.version, 2);
    assert_eq!(second.state, PlanState::WaitingAfterApproval);
    assert_eq!(second.comment, None, "the comment belonged to the old plan");
    assert_eq!(second.written, Timestamp(20));
    let third = store
        .put_plan(project, work, "third idea", Timestamp(30))
        .unwrap();
    assert_eq!(
        third.state,
        PlanState::WaitingAfterApproval,
        "still no decision"
    );
}

#[test]
fn a_decision_for_another_version_or_without_a_plan_is_refused() {
    use codeskimr_application::ports::{PlanDecision, PlanState, WorkPlans};
    let (store, project, work) = with_work();
    let decision = |version| PlanDecision {
        version,
        state: PlanState::Approved,
        comment: None,
    };
    let none = store.decide_plan(project, work, decision(1)).unwrap_err();
    assert_eq!(none.code(), ErrorCode::WorkPlanNotFound);
    store.put_plan(project, work, "plan", Timestamp(1)).unwrap();
    store
        .put_plan(project, work, "plan 2", Timestamp(2))
        .unwrap();
    let stale = store.decide_plan(project, work, decision(1)).unwrap_err();
    assert_eq!(stale.code(), ErrorCode::WorkPlanChanged);
    let kept = store.plan(project, work).unwrap().unwrap();
    assert_eq!(
        kept.state,
        PlanState::Waiting,
        "a refused decision changes nothing"
    );
    assert_eq!(kept.text, "plan 2");
}

#[test]
fn plan_writes_are_counted_per_work_and_hour() {
    use codeskimr_application::ports::WorkPlans;
    let (store, project, work) = with_work();
    let other = WorkId::new(work.get() + 1);
    let at = |seconds| (Timestamp(seconds), 2);
    store.count_plan_write(project, work, at(100)).unwrap();
    store.count_plan_write(project, work, at(200)).unwrap();
    let third = store.count_plan_write(project, work, at(300)).unwrap_err();
    assert_eq!(third.code(), ErrorCode::WorkPlanWritesOverLimit);
    store.count_plan_write(project, other, at(300)).unwrap();
    store.count_plan_write(project, work, at(3_700)).unwrap();
}

#[test]
fn a_decision_made_while_another_process_hands_in_plans_never_lands_on_an_unseen_version() {
    use codeskimr_application::ports::{PlanDecision, PlanState, WorkPlans};
    const ROUNDS: u32 = 150;
    let temp = common::TempDb::new();
    let path = temp.0.with_file_name("catalog.db");
    let retention = NonZeroU32::new(3).unwrap();
    let agent = SqliteStore::open(&path, retention).unwrap();
    let project = app_group(&agent).main.id;
    let name = WorkName::new("claude/example").unwrap();
    let work = agent
        .follow_work(project, WorkKind::Branch, &name, Timestamp(1))
        .unwrap()
        .id;
    agent.put_plan(project, work, "plan", Timestamp(1)).unwrap();
    let person = SqliteStore::open(&path, retention).unwrap();
    let writer = std::thread::spawn(move || {
        for round in 0..ROUNDS {
            agent
                .put_plan(project, work, "plan", Timestamp(i64::from(round)))
                .unwrap();
        }
    });
    for _ in 0..ROUNDS {
        let shown = person.plan(project, work).unwrap().unwrap().version;
        let decision = PlanDecision {
            version: shown,
            state: PlanState::Approved,
            comment: None,
        };
        match person.decide_plan(project, work, decision) {
            Ok(decided) => assert_eq!(decided.version, shown, "decided on an unseen version"),
            Err(refused) => assert_eq!(refused.code(), ErrorCode::WorkPlanChanged),
        }
    }
    writer.join().unwrap();
}
