//! The switches of the MCP tools of the app and of each project (ADR 0295).
#![cfg(test)]

#[cfg(test)]
mod common;

use std::num::NonZeroU32;

use codeskimr_application::ports::{ArchitectureSettings, McpToolSettings};
use codeskimr_domain::ProjectId;
use codeskimr_storage::SqliteStore;
use common::project;

fn two_projects() -> (SqliteStore, ProjectId, ProjectId) {
    let store = SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap();
    store.save_project(&project(1, "/work/a", &[])).unwrap();
    store.save_project(&project(2, "/work/b", &[])).unwrap();
    (store, ProjectId::new(1), ProjectId::new(2))
}

#[test]
fn nothing_is_switched_until_somebody_switches() {
    let (store, one, _) = two_projects();
    assert!(store.app_switches().unwrap().is_empty());
    assert!(store.project_switches(one).unwrap().is_empty());
}

#[test]
fn a_switch_of_the_app_is_kept_and_can_change() {
    let (store, one, _) = two_projects();
    store.set_app_switch("find_usages", false).unwrap();
    assert_eq!(
        store.app_switches().unwrap().get("find_usages"),
        Some(&false)
    );
    store.set_app_switch("find_usages", true).unwrap();
    assert_eq!(
        store.app_switches().unwrap().get("find_usages"),
        Some(&true)
    );
    assert!(store.project_switches(one).unwrap().is_empty());
}

#[test]
fn a_switch_of_a_project_belongs_to_that_project() {
    let (store, one, two) = two_projects();
    store
        .set_project_switch(one, "write_instruction", true)
        .unwrap();
    assert_eq!(
        store
            .project_switches(one)
            .unwrap()
            .get("write_instruction"),
        Some(&true)
    );
    assert!(store.project_switches(two).unwrap().is_empty());
    assert!(store.app_switches().unwrap().is_empty());
}

#[test]
fn resetting_takes_the_tool_switches_but_not_the_older_settings() {
    let (store, one, _) = two_projects();
    store.set_project_switch(one, "find_usages", false).unwrap();
    store
        .set_architecture_write(one, codeskimr_domain::ArchitectureWrite::Full)
        .unwrap();
    store.reset_project_switches(one).unwrap();
    assert!(store.project_switches(one).unwrap().is_empty());
    assert_eq!(
        store.architecture_write(one).unwrap(),
        codeskimr_domain::ArchitectureWrite::Full
    );
}
