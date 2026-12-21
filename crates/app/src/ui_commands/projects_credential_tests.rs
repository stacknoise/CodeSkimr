//! `projects.set_credential`: the login of a project that exists.

use codeskimr_domain::ProjectId;
use serde_json::{Value, json};

use super::tests::Fixture;
use crate::principal;

const GIT_PROJECT: u64 = 7;

fn row(fixture: &Fixture, id: u64) -> Value {
    let list = fixture.call("projects.list", Value::Null).unwrap();
    list.as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == id)
        .unwrap()
        .clone()
}

fn set(fixture: &Fixture, id: u64, credential: &Value) -> Result<Value, &'static str> {
    fixture.call(
        "projects.set_credential",
        json!({ "project": id, "credential": credential }),
    )
}

#[test]
fn a_git_project_takes_a_credential_and_the_list_names_it() {
    let fixture = Fixture::installed(None);
    fixture.registered_git(GIT_PROJECT);
    assert_eq!(row(&fixture, GIT_PROJECT)["credential"], Value::Null);
    let done = set(&fixture, GIT_PROJECT, &json!(" work ")).unwrap();
    assert_eq!(done["credential"], "work");
    assert_eq!(row(&fixture, GIT_PROJECT)["credential"], "work");
    // Another one replaces it, an empty name and null take it away again.
    set(&fixture, GIT_PROJECT, &json!("other")).unwrap();
    assert_eq!(row(&fixture, GIT_PROJECT)["credential"], "other");
    set(&fixture, GIT_PROJECT, &json!("")).unwrap();
    assert_eq!(row(&fixture, GIT_PROJECT)["credential"], Value::Null);
    set(&fixture, GIT_PROJECT, &json!("work")).unwrap();
    set(&fixture, GIT_PROJECT, &Value::Null).unwrap();
    assert_eq!(row(&fixture, GIT_PROJECT)["credential"], Value::Null);
}

#[test]
fn the_installation_token_is_never_a_login_of_a_project() {
    let fixture = Fixture::installed(None);
    fixture.registered_git(GIT_PROJECT);
    for name in [
        crate::consts::TOKEN_CREDENTIAL_ID,
        "Installation-Token",
        "work.refresh",
    ] {
        assert_eq!(set(&fixture, GIT_PROJECT, &json!(name)), Err("API-101"));
    }
    assert_eq!(row(&fixture, GIT_PROJECT)["credential"], Value::Null);
}

#[test]
fn a_folder_project_and_an_unknown_project_are_refused() {
    let fixture = Fixture::installed(None);
    let folder = fixture.scanned();
    assert_eq!(set(&fixture, folder, &json!("work")), Err("PRJ-101"));
    assert_eq!(
        set(&fixture, ProjectId::new(4_242).get(), &json!("work")),
        Err("PRJ-201")
    );
}

#[test]
fn a_caller_without_the_right_to_register_projects_is_refused() {
    let fixture = Fixture::installed(None);
    fixture.registered_git(GIT_PROJECT);
    let refused = fixture.call_as(
        principal::reader(),
        "projects.set_credential",
        json!({ "project": GIT_PROJECT, "credential": "work" }),
    );
    assert_eq!(refused, Err("AUTH-401"));
    assert_eq!(row(&fixture, GIT_PROJECT)["credential"], Value::Null);
}

#[test]
fn a_project_whose_scan_runs_keeps_its_login() {
    use codeskimr_application::ports::ScanLocks;
    let fixture = Fixture::installed(None);
    fixture.registered_git(GIT_PROJECT);
    let held = crate::scan_lock::FileScanLocks::new(&fixture.locations)
        .try_lock(ProjectId::new(GIT_PROJECT))
        .unwrap();
    assert_eq!(set(&fixture, GIT_PROJECT, &json!("work")), Err("PRJ-302"));
    assert_eq!(row(&fixture, GIT_PROJECT)["credential"], Value::Null);
    drop(held);
    assert!(set(&fixture, GIT_PROJECT, &json!("work")).is_ok());
}
