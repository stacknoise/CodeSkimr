//! Changing the credential of a project that exists (ADR 0267).
#![cfg(test)]

mod common;

use std::num::NonZeroU32;

use codeskimr_application::ports::{ProjectGroups, ProjectRepository, SubProjectRequest};
use codeskimr_domain::{
    BranchName, CredentialId, FolderPath, GitUrl, ProjectName, ProjectSource, RelativePath,
};
use codeskimr_storage::SqliteStore;
use common::code_of;

const ADDRESS: &str = "https://example.com/org/repo.git";
const BRANCH: &str = "main";
const WORK: &str = "work";
const OTHER: &str = "other";

fn store() -> SqliteStore {
    SqliteStore::open_in_memory(NonZeroU32::new(3).unwrap()).unwrap()
}

fn name(text: &str) -> ProjectName {
    ProjectName::new(text).unwrap()
}

fn git(credential: Option<&str>) -> ProjectSource {
    ProjectSource::Git {
        url: GitUrl::new(ADDRESS).unwrap(),
        branch: BranchName::new(BRANCH).unwrap(),
        credential: credential.map(|id| CredentialId::new(id).unwrap()),
    }
}

fn credential_of(store: &SqliteStore, id: codeskimr_domain::ProjectId) -> Option<String> {
    match store.project(id).unwrap().source {
        ProjectSource::Git { credential, .. } => credential.map(|id| id.to_string()),
        ProjectSource::Folder(_) => None,
    }
}

fn sub(text: &str, at: &str) -> SubProjectRequest {
    SubProjectRequest {
        name: name(text),
        path: RelativePath::new(at).unwrap(),
        source: git(None),
    }
}

#[test]
fn a_git_project_gets_another_credential_and_keeps_the_rest() {
    let store = store();
    let project = store.register_project(name("repo"), git(None)).unwrap();
    assert_eq!(credential_of(&store, project.id), None);
    store
        .set_credential(project.id, Some(&CredentialId::new(WORK).unwrap()))
        .unwrap();
    assert_eq!(credential_of(&store, project.id), Some(WORK.to_owned()));
    store
        .set_credential(project.id, Some(&CredentialId::new(OTHER).unwrap()))
        .unwrap();
    assert_eq!(credential_of(&store, project.id), Some(OTHER.to_owned()));
    store.set_credential(project.id, None).unwrap();
    assert_eq!(credential_of(&store, project.id), None);
    let kept = store.project(project.id).unwrap();
    assert_eq!(kept.name, name("repo"));
    // The identity of the source does not hold the credential: the project is still found.
    assert_eq!(
        store
            .project_by_source(&git(Some(OTHER)))
            .unwrap()
            .map(|found| found.id),
        Some(project.id)
    );
}

#[test]
fn the_sub_projects_follow_their_main_project_and_cannot_change_alone() {
    let store = store();
    let group = store
        .add_group(name("main"), git(None), &[sub("a", "a"), sub("b", "b")])
        .unwrap();
    store
        .set_credential(group.main.id, Some(&CredentialId::new(WORK).unwrap()))
        .unwrap();
    for project in group.subs.iter().chain([&group.main]) {
        assert_eq!(credential_of(&store, project.id), Some(WORK.to_owned()));
    }
    let error = store.set_credential(group.subs[0].id, None).unwrap_err();
    assert_eq!(code_of(&error), "PRJ-110");
    assert_eq!(
        credential_of(&store, group.subs[0].id),
        Some(WORK.to_owned())
    );
}

#[test]
fn a_folder_project_has_no_login_and_an_unknown_project_is_not_found() {
    let store = store();
    let project = store
        .register_project(
            name("folder"),
            ProjectSource::Folder(FolderPath::new("/work/code").unwrap()),
        )
        .unwrap();
    let error = store
        .set_credential(project.id, Some(&CredentialId::new(WORK).unwrap()))
        .unwrap_err();
    assert_eq!(code_of(&error), "PRJ-101");
    let error = store
        .set_credential(codeskimr_domain::ProjectId::new(4_242_424), None)
        .unwrap_err();
    assert_eq!(code_of(&error), "PRJ-201");
}
