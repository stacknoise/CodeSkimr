//! A main project and its sub projects in the catalog (ADR 0256).
#![cfg(test)]

mod common;

use std::num::NonZeroU32;

use codeskimr_application::ports::{
    ProjectGroups, ProjectRemoval, ProjectRepository, SubProjectRequest,
};
use codeskimr_domain::{BranchName, FolderPath, GitUrl, ProjectName, ProjectSource, RelativePath};
use codeskimr_storage::SqliteStore;
use common::code_of;

fn store() -> SqliteStore {
    SqliteStore::open_in_memory(NonZeroU32::new(3).unwrap()).unwrap()
}

fn folder(path: &str) -> ProjectSource {
    ProjectSource::Folder(FolderPath::new(path).unwrap())
}

fn name(text: &str) -> ProjectName {
    ProjectName::new(text).unwrap()
}

fn sub(text: &str, at: &str) -> SubProjectRequest {
    SubProjectRequest {
        name: name(text),
        path: RelativePath::new(at).unwrap(),
        source: folder(&format!("/main/{at}")),
    }
}

#[test]
fn a_group_is_created_in_one_step_with_a_placement_for_each_sub_project() {
    let store = store();
    let group = store
        .add_group(
            name("main"),
            folder("/main"),
            &[sub("backend", "src/backend"), sub("web", "src/web")],
        )
        .unwrap();
    assert_eq!(group.subs.len(), 2);
    assert_eq!(store.placement(group.main.id).unwrap(), None);
    let placed = store.placement(group.subs[0].id).unwrap().unwrap();
    assert_eq!(placed.parent, Some(group.main.id));
    assert_eq!(placed.path.as_str(), "src/backend");
    let listed = store.sub_projects(group.main.id).unwrap();
    assert_eq!(
        listed.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
        group
            .subs
            .iter()
            .map(|project| project.id)
            .collect::<Vec<_>>()
    );
    // Every sub project is a full project with a file of its own.
    assert_eq!(store.project(group.subs[1].id).unwrap().name, name("web"));
}

#[test]
fn overlapping_folders_are_refused_and_nothing_stays_registered() {
    let store = store();
    let error = store
        .add_group(
            name("main"),
            folder("/main"),
            &[sub("a", "src"), sub("b", "src/web")],
        )
        .unwrap_err();
    assert_eq!(code_of(&error), "PRJ-108");
    // All or none: not even the main project was kept.
    assert!(store.project_by_source(&folder("/main")).unwrap().is_none());
}

#[test]
fn a_folder_that_is_added_later_is_blocked_by_the_folders_above_and_below_it() {
    let store = store();
    let group = store
        .add_group(
            name("main"),
            folder("/main"),
            &[sub("backend", "src/backend")],
        )
        .unwrap();
    for (label, at) in [
        ("same", "src/backend"),
        ("above", "src"),
        ("below", "src/backend/api"),
    ] {
        let error = store
            .add_sub_projects(group.main.id, &[sub(label, at)])
            .unwrap_err();
        assert_eq!(code_of(&error), "PRJ-108", "{at}");
    }
    let added = store
        .add_sub_projects(group.main.id, &[sub("web", "src/web")])
        .unwrap();
    assert_eq!(added.len(), 1);
    assert_eq!(store.sub_projects(group.main.id).unwrap().len(), 2);
}

#[test]
fn there_is_only_one_level() {
    let store = store();
    let group = store
        .add_group(name("main"), folder("/main"), &[sub("backend", "backend")])
        .unwrap();
    let inner = group.subs[0].id;
    // A sub project cannot get sub projects.
    let error = store
        .add_sub_projects(inner, &[sub("deeper", "api")])
        .unwrap_err();
    assert_eq!(code_of(&error), "PRJ-109");
}

#[test]
fn a_name_of_a_sub_project_is_unique_among_all_projects() {
    let store = store();
    store
        .register_project(name("web"), folder("/elsewhere"))
        .unwrap();
    let error = store
        .add_group(name("main"), folder("/main"), &[sub("web", "web")])
        .unwrap_err();
    assert_eq!(code_of(&error), "PRJ-111");
    let error = store
        .add_group(name("main"), folder("/main"), &[sub("main", "web")])
        .unwrap_err();
    assert_eq!(code_of(&error), "PRJ-111");
}

fn git() -> ProjectSource {
    ProjectSource::Git {
        url: GitUrl::new("https://example.org/r.git").unwrap(),
        branch: BranchName::new("main").unwrap(),
        credential: None,
    }
}

fn git_sub(text: &str, at: &str) -> SubProjectRequest {
    SubProjectRequest {
        name: name(text),
        path: RelativePath::new(at).unwrap(),
        source: git(),
    }
}

#[test]
fn sub_projects_of_a_git_source_share_its_source_and_keep_it_when_loaded_again() {
    let store = store();
    let group = store
        .add_group(
            name("main"),
            git(),
            &[git_sub("backend", "src/backend"), git_sub("web", "src/web")],
        )
        .unwrap();
    assert_eq!(group.subs.len(), 2);
    for project in &group.subs {
        assert_eq!(project.source, git());
        assert_eq!(store.project(project.id).unwrap().source, git());
    }
    let listed = store.sub_projects(group.main.id).unwrap();
    assert_eq!(listed.len(), 2);
    // The main project is found by its source, a sub project is not taken for it.
    assert_eq!(
        store
            .project_by_source(&git())
            .unwrap()
            .map(|found| found.id),
        Some(group.main.id)
    );
    store
        .add_sub_projects(group.main.id, &[git_sub("api", "src/api")])
        .unwrap();
    assert_eq!(store.sub_projects(group.main.id).unwrap().len(), 3);
}

#[test]
fn the_clone_of_a_git_source_is_used_until_its_last_project_is_removed() {
    use codeskimr_application::ports::ProjectRemoval;
    let store = store();
    let group = store
        .add_group(
            name("main"),
            git(),
            &[git_sub("backend", "src/backend"), git_sub("web", "src/web")],
        )
        .unwrap();
    assert_eq!(store.clone_users(&git()).unwrap(), 3);
    store.remove_project(group.subs[0].id).unwrap();
    assert_eq!(store.clone_users(&git()).unwrap(), 2);
    store.remove_project(group.subs[1].id).unwrap();
    assert_eq!(store.clone_users(&git()).unwrap(), 1);
    store.remove_project(group.main.id).unwrap();
    assert_eq!(store.clone_users(&git()).unwrap(), 0);
    assert_eq!(store.clone_users(&folder("/main")).unwrap(), 0);
}

#[test]
fn a_git_sub_project_must_have_the_source_of_its_main_project() {
    let store = store();
    let error = store
        .add_group(name("main"), git(), &[sub("a", "a")])
        .unwrap_err();
    assert_eq!(code_of(&error), "PRJ-110");
    let error = store
        .add_group(name("other"), folder("/main"), &[git_sub("b", "b")])
        .unwrap_err();
    assert_eq!(code_of(&error), "PRJ-110");
}

#[test]
fn a_source_that_is_registered_is_refused_for_a_sub_project() {
    let store = store();
    store
        .register_project(name("taken"), folder("/main/web"))
        .unwrap();
    let error = store
        .add_group(name("main"), folder("/main"), &[sub("web", "web")])
        .unwrap_err();
    assert_eq!(code_of(&error), "PRJ-301");
    assert!(store.project_by_source(&folder("/main")).unwrap().is_none());
}

#[test]
fn removing_a_main_project_lets_its_sub_projects_stand_alone() {
    let store = store();
    let group = store
        .add_group(name("main"), folder("/main"), &[sub("web", "web")])
        .unwrap();
    store.remove_project(group.main.id).unwrap();
    let alone = group.subs[0].id;
    assert_eq!(store.placement(alone).unwrap(), None);
    assert_eq!(store.project(alone).unwrap().name, name("web"));
}

#[test]
fn an_unknown_project_has_no_placement() {
    let store = store();
    let error = store
        .placement(codeskimr_domain::ProjectId::new(99))
        .unwrap_err();
    assert_eq!(code_of(&error), "PRJ-201");
}

#[test]
fn a_catalog_from_before_sub_projects_gets_its_columns_and_keeps_its_projects() {
    let temp = common::TempDb::new();
    let catalog = temp.0.clone();
    std::fs::create_dir_all(catalog.parent().unwrap()).unwrap();
    {
        let old = rusqlite::Connection::open(&catalog).unwrap();
        old.execute_batch(
            "CREATE TABLE projects ( \
                number INTEGER PRIMARY KEY AUTOINCREMENT, \
                kind TEXT NOT NULL, location TEXT NOT NULL, branch TEXT NOT NULL, \
                removing INTEGER NOT NULL DEFAULT 0, \
                UNIQUE (kind, location, branch)) STRICT; \
             INSERT INTO projects (kind, location, branch) VALUES ('folder', '/old', '');",
        )
        .unwrap();
    }
    let store = SqliteStore::open(&catalog, NonZeroU32::new(3).unwrap()).unwrap();
    let group = store
        .add_group(name("main"), folder("/main"), &[sub("web", "web")])
        .unwrap();
    assert_eq!(group.subs.len(), 1);
    // The project of the old catalog is no sub project.
    assert_eq!(
        store
            .placement(codeskimr_domain::ProjectId::new(1))
            .unwrap(),
        None
    );
}

#[test]
fn the_core_refuses_a_sub_path_that_is_not_tidy_or_does_not_match_the_source() {
    let store = store();
    for bad in ["../x", "/abs", "a//b", "./a"] {
        let mut request = sub("x", "ok");
        request.path = RelativePath::new(bad).unwrap();
        let error = store
            .add_group(name("main"), folder("/main"), &[request])
            .unwrap_err();
        assert_eq!(code_of(&error), "PRJ-107", "{bad}");
    }
    let mut elsewhere = sub("x", "ok");
    elsewhere.source = folder("/somewhere/else");
    let error = store
        .add_group(name("main"), folder("/main"), &[elsewhere])
        .unwrap_err();
    assert_eq!(code_of(&error), "PRJ-107");
    assert!(store.project_by_source(&folder("/main")).unwrap().is_none());
}

#[test]
fn folders_that_differ_only_in_case_overlap_and_a_name_has_no_slash() {
    let store = store();
    let error = store
        .add_group(
            name("main"),
            folder("/main"),
            &[sub("a", "Src/web"), sub("b", "src/WEB")],
        )
        .unwrap_err();
    assert_eq!(code_of(&error), "PRJ-108");
    let error = store
        .add_group(name("main"), folder("/main"), &[sub("a/b", "web")])
        .unwrap_err();
    assert_eq!(code_of(&error), "PRJ-102");
}

#[test]
fn a_registered_project_becomes_the_main_project_and_keeps_its_data() {
    let store = store();
    let known = store
        .register_project(name("old"), folder("/main"))
        .unwrap();
    let group = store
        .add_group(name("ignored"), folder("/main"), &[sub("web", "web")])
        .unwrap();
    assert_eq!(group.main.id, known.id);
    assert_eq!(group.main.name, name("old"));
}

#[test]
fn the_groups_list_every_main_project_with_its_sub_projects_in_order() {
    let store = store();
    assert_eq!(store.groups().unwrap(), Vec::new());
    let shop = store
        .add_group(
            name("shop"),
            folder("/main"),
            &[sub("backend", "src/backend"), sub("web", "src/web")],
        )
        .unwrap();
    let alone = store
        .add_group(
            name("orbit"),
            folder("/other"),
            &[SubProjectRequest {
                name: name("core"),
                path: RelativePath::new("core").unwrap(),
                source: folder("/other/core"),
            }],
        )
        .unwrap();
    store
        .add_sub_projects(shop.main.id, &[sub("mobile", "src/mobile")])
        .unwrap();
    let groups = store.groups().unwrap();
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0].0, shop.main.id);
    assert_eq!(
        groups[0]
            .1
            .iter()
            .map(|(_, path)| path.as_str())
            .collect::<Vec<_>>(),
        ["src/backend", "src/web", "src/mobile"]
    );
    assert_eq!(groups[1].0, alone.main.id);
    assert_eq!(groups[1].1.len(), 1);
}

#[test]
fn a_git_sub_project_that_stands_alone_keeps_its_folder_of_the_clone() {
    let store = store();
    let group = store
        .add_group(
            name("main"),
            git(),
            &[git_sub("backend", "src/backend"), git_sub("web", "src/web")],
        )
        .unwrap();
    store.remove_project(group.main.id).unwrap();
    let alone = store.placement(group.subs[0].id).unwrap().unwrap();
    assert_eq!(alone.parent, None);
    assert_eq!(alone.path.as_str(), "src/backend");
    // The clone is kept for them, and its sparse set is the folders of both.
    assert_eq!(store.clone_users(&git()).unwrap(), 2);
    let set = store.clone_paths(&git()).unwrap();
    assert_eq!(
        set.iter().map(RelativePath::as_str).collect::<Vec<_>>(),
        ["src/backend", "src/web"]
    );
    store.remove_project(group.subs[1].id).unwrap();
    assert_eq!(store.clone_paths(&git()).unwrap().len(), 1);
}
