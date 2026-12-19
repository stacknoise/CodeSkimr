//! Removing a main project with the choice what happens to its sub projects (ADR 0256).

use std::num::NonZeroU32;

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

/// Removes `id` from `store` with a `Remover` that holds nothing back.
fn remove_from(
    store: &SqliteStore,
    id: ProjectId,
    choice: Option<SubProjects>,
) -> Result<(), ErrorCode> {
    let places = locations(tempfile::tempdir().unwrap().path());
    Remover {
        projects: store,
        removal: store,
        groups: store,
        locks: &FreeLocks,
        running: &RunningScans::default(),
        locations: &places,
    }
    .remove(id, choice)
    .map(|_| ())
    .map_err(|error| error.code())
}

/// A fresh store that holds `group`, from which the main project is removed with `choice`.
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
    let outcome = remove_from(&store, main, choice);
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
    assert_eq!(remove_from(&store, subs[0], None), Ok(()));
}

/// Delegates to a store and fails from the `fail_at`-th deletion on (counted from 1).
struct Failing<'a> {
    store: &'a SqliteStore,
    fail_at: usize,
    seen: std::sync::atomic::AtomicUsize,
}

impl codeskimr_application::ports::ProjectRemoval for Failing<'_> {
    fn remove_project(
        &self,
        id: ProjectId,
    ) -> Result<(), codeskimr_application::error::CodedError> {
        let count = self.seen.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
        if count >= self.fail_at {
            return Err(codeskimr_application::error::CodedError::new(
                ErrorCode::DiskFull,
            ));
        }
        self.store.remove_project(id)
    }

    fn clone_users(
        &self,
        source: &ProjectSource,
    ) -> Result<usize, codeskimr_application::error::CodedError> {
        self.store.clone_users(source)
    }
}

fn remove_failing_at(fail_at: usize) -> (SqliteStore, ProjectId, Vec<ProjectId>, ErrorCode) {
    let store = SqliteStore::open_in_memory(NonZeroU32::new(3).unwrap()).unwrap();
    let (main, subs) = group(&store, &git());
    let places = locations(tempfile::tempdir().unwrap().path());
    let failing = Failing {
        store: &store,
        fail_at,
        seen: std::sync::atomic::AtomicUsize::new(0),
    };
    let error = Remover {
        projects: &store,
        removal: &failing,
        groups: &store,
        locks: &FreeLocks,
        running: &RunningScans::default(),
        locations: &places,
    }
    .remove(main, Some(SubProjects::Remove))
    .unwrap_err();
    (store, main, subs, error.code())
}

#[test]
fn a_failure_after_the_first_deletion_is_projects_not_all_removed_and_the_main_project_stays() {
    let (store, main, subs, code) = remove_failing_at(2);
    assert_eq!(code, ErrorCode::ProjectsNotAllRemoved);
    assert!(store.project_for_removal(subs[0]).is_err());
    assert!(store.project_for_removal(subs[1]).is_ok());
    assert!(store.project_for_removal(main).is_ok());
}

#[test]
fn a_failure_of_the_first_deletion_keeps_its_own_code() {
    let (_, _, _, code) = remove_failing_at(1);
    assert_eq!(code, ErrorCode::DiskFull);
}
