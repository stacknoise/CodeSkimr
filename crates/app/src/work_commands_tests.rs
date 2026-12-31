//! The commands of the area "Work in progress", through the path the server takes (ADR 0315).

use std::num::NonZeroU32;

use codeskimr_application::ports::{WorkSignals, WorkStore};
use codeskimr_domain::{ProjectId, Timestamp, WorkKind, WorkName};
use codeskimr_storage::SqliteStore;
use serde_json::{Value, json};

use crate::ui_commands::tests::Fixture;

fn list(fixture: &Fixture, project: u64) -> Result<Value, &'static str> {
    fixture.call("work.list", json!({ "project": project }))
}

fn resume(fixture: &Fixture, project: u64) -> Result<Value, &'static str> {
    fixture.call("work.resume", json!({ "project": project }))
}

fn catalog(fixture: &Fixture) -> SqliteStore {
    SqliteStore::open(&fixture.locations.database(), NonZeroU32::MIN).unwrap()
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
