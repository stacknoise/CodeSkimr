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
