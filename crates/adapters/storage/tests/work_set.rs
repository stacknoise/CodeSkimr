//! The works of a project through the catalog of all projects (ADR 0315).
#![cfg(test)]

mod common;

use std::num::NonZeroU32;

use codeskimr_application::ports::{ProjectGroups, WorkStore};
use codeskimr_domain::{FolderPath, ProjectName, ProjectSource, Timestamp, WorkKind, WorkName};
use codeskimr_storage::SqliteStore;

#[test]
fn the_catalog_follows_a_work_in_the_file_of_the_project() {
    let store = SqliteStore::open_in_memory(NonZeroU32::new(3).unwrap()).unwrap();
    let source = ProjectSource::Folder(FolderPath::new("/work/app").unwrap());
    let group = store
        .add_group(ProjectName::new("app").unwrap(), source, &[])
        .unwrap();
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
