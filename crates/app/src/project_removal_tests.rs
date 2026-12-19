//! Removing a main project with the choice what happens to its sub projects (ADR 0256).

use std::num::NonZeroU32;
use std::sync::Arc;

use codeskimr_application::ports::{ProjectGroups, ProjectRepository, SubProjectRequest};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{
    BranchName, FolderPath, GitUrl, ProjectId, ProjectName, ProjectSource, RelativePath,
};
use codeskimr_storage::SqliteStore;

use crate::project_removal::{Remover, SubProjects};
use crate::project_roots::tests::locations;
use crate::running::RunningScans;
use crate::scan_lock::FreeLocks;

fn sub(label: &str, source: &ProjectSource) -> SubProjectRequest {
    let path = format!("src/{label}");
    let own = match source {
        ProjectSource::Folder(main) => {
            ProjectSource::Folder(FolderPath::new(format!("{}/{path}", main.as_str())).unwrap())
        }
        git @ ProjectSource::Git { .. } => git.clone(),
    };
    SubProjectRequest {
        name: ProjectName::new(label).unwrap(),
        path: RelativePath::new(path).unwrap(),
        source: own,
    }
}

/// A main project of the Git source with two sub projects; returns the numbers of the sub projects.
fn group(store: &SqliteStore, source: &ProjectSource) -> (ProjectId, Vec<ProjectId>) {
    let made = store
        .add_group(
            ProjectName::new("shop").unwrap(),
            source.clone(),
            &[sub("api", source), sub("web", source)],
        )
        .unwrap();
    (made.main.id, made.subs.iter().map(|p| p.id).collect())
}

fn git() -> ProjectSource {
    ProjectSource::Git {
        url: GitUrl::new("https://example.org/shop.git").unwrap(),
        branch: BranchName::new("main").unwrap(),
        credential: None,
    }
}

/// Runs `remove` of a `Remover` on a fresh store that holds `group`.
fn removed(
    choice: Option<SubProjects>,
    source: &ProjectSource,
) -> (
    SqliteStore,
    ProjectId,
    Vec<ProjectId>,
    Result<(), ErrorCode>,
) {
    let store = SqliteStore::open_in_memory(NonZeroU32::new(3).unwrap()).unwrap();
    let (main, subs) = group(&store, source);
    let root = tempfile::tempdir().unwrap();
    let places = locations(root.path());
    let running = RunningScans::default();
    let locks = Arc::new(FreeLocks);
    let outcome = Remover {
        projects: &store,
        removal: &store,
        groups: &store,
        locks: &*locks,
        running: &running,
        locations: &places,
    }
    .remove(main, choice)
    .map(|_| ())
    .map_err(|error| error.code());
    (store, main, subs, outcome)
}

fn folder() -> ProjectSource {
    ProjectSource::Folder(FolderPath::new("/main").unwrap())
}

#[test]
fn a_main_project_with_sub_projects_is_not_removed_without_a_choice() {
    let (store, main, subs, outcome) = removed(None, &git());
    assert_eq!(outcome, Err(ErrorCode::SubProjectsChoiceMissing));
    for id in subs.iter().chain([&main]) {
        assert!(store.project(*id).is_ok());
    }
}

#[test]
fn remove_all_takes_the_sub_projects_with_the_main_project() {
    let (store, main, subs, outcome) = removed(Some(SubProjects::Remove), &git());
    assert_eq!(outcome, Ok(()));
    for id in subs.iter().chain([&main]) {
        assert!(store.project(*id).is_err());
    }
}

#[test]
fn keep_leaves_the_sub_projects_without_a_main_project() {
    let (store, main, subs, outcome) = removed(Some(SubProjects::Keep), &git());
    assert_eq!(outcome, Ok(()));
    assert!(store.project(main).is_err());
    for id in &subs {
        assert!(store.project(*id).is_ok());
    }
    // A Git sub project keeps its folder of the clone, a folder project needs none.
    assert!(store.placement(subs[0]).unwrap().is_some());
    let (store, _, subs, _) = removed(Some(SubProjects::Keep), &folder());
    assert!(store.placement(subs[0]).unwrap().is_none());
}

#[test]
fn a_project_without_sub_projects_needs_no_choice() {
    let store = SqliteStore::open_in_memory(NonZeroU32::new(3).unwrap()).unwrap();
    let (_, subs) = group(&store, &git());
    let places = locations(tempfile::tempdir().unwrap().path());
    let running = RunningScans::default();
    let locks = Arc::new(FreeLocks);
    let outcome = Remover {
        projects: &store,
        removal: &store,
        groups: &store,
        locks: &*locks,
        running: &running,
        locations: &places,
    }
    .remove(subs[0], None);
    assert!(outcome.is_ok());
}
