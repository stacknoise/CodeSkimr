//! `retention.get`, `retention.set` and `retention.set_recent` through the path the server takes
//! (ADR 0133, ADR 0155).

use serde_json::json;

use super::stats_tests::project;
use super::tests::Fixture;
use crate::principal;

/// The answer of `retention.get` for project `id`.
fn got(fixture: &Fixture, id: u64) -> serde_json::Value {
    fixture
        .call("retention.get", json!({ "project": id }))
        .unwrap()
}

#[test]
fn a_project_keeps_the_default_until_it_chooses_a_number_and_goes_back_to_it() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    let first = got(&fixture, id);
    assert_eq!(first["own"], json!(false), "{first}");
    assert_eq!(first["count"], first["default"], "{first}");
    assert!(first["kept"].as_u64().unwrap() >= 1, "{first}");
    let chosen = fixture
        .call("retention.set", json!({ "project": id, "count": 2 }))
        .unwrap();
    assert_eq!(
        (chosen["count"].clone(), chosen["own"].clone()),
        (json!(2), json!(true))
    );
    let scans = fixture
        .call("scans.list", json!({ "project": id }))
        .unwrap();
    assert_eq!(scans["keep"], json!(2), "{scans}");
    let back = fixture
        .call("retention.set", json!({ "project": id, "count": null }))
        .unwrap();
    assert_eq!(back["own"], json!(false), "{back}");
}

#[test]
fn zero_and_a_number_above_the_limit_are_refused_and_nothing_is_stored() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    for count in [0, 1000] {
        let refused = fixture.call("retention.set", json!({ "project": id, "count": count }));
        assert_eq!(refused, Err("PRJ-104"), "{count}");
    }
    let unknown = fixture.call("retention.set", json!({ "project": 9999, "count": 2 }));
    assert_eq!(unknown, Err("PRJ-201"));
    let stored = fixture
        .call("retention.get", json!({ "project": id }))
        .unwrap();
    assert_eq!(stored["own"], json!(false), "{stored}");
}

#[test]
fn only_a_caller_who_may_manage_sets_the_number() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    let refused = fixture.call_as(
        principal::reader(),
        "retention.set",
        json!({ "project": id, "count": 2 }),
    );
    assert_eq!(refused, Err("AUTH-401"));
}

#[test]
fn a_project_lists_the_default_of_last_scans_until_it_chooses_a_number() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    let first = got(&fixture, id);
    assert_eq!(first["recent_own"], json!(false), "{first}");
    assert_eq!(first["recent"], first["recent_default"], "{first}");
    let chosen = fixture
        .call("retention.set_recent", json!({ "project": id, "count": 3 }))
        .unwrap();
    assert_eq!(
        (chosen["recent"].clone(), chosen["recent_own"].clone()),
        (json!(3), json!(true))
    );
    assert_eq!(
        chosen["count"], first["count"],
        "the snapshots are not touched"
    );
    let scans = fixture
        .call("scans.list", json!({ "project": id }))
        .unwrap();
    assert_eq!(scans["recent"], json!(3), "{scans}");
    let back = fixture
        .call(
            "retention.set_recent",
            json!({ "project": id, "count": null }),
        )
        .unwrap();
    assert_eq!(back["recent_own"], json!(false), "{back}");
}

#[test]
fn zero_and_a_number_above_the_limit_of_last_scans_are_refused() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    for count in [0, 1000] {
        let refused = fixture.call(
            "retention.set_recent",
            json!({ "project": id, "count": count }),
        );
        assert_eq!(refused, Err("PRJ-105"), "{count}");
    }
    let unknown = fixture.call(
        "retention.set_recent",
        json!({ "project": 9999, "count": 2 }),
    );
    assert_eq!(unknown, Err("PRJ-201"));
    let stored = fixture
        .call("retention.get", json!({ "project": id }))
        .unwrap();
    assert_eq!(stored["recent_own"], json!(false), "{stored}");
}

#[test]
fn only_a_caller_who_may_manage_sets_the_number_of_last_scans() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    let refused = fixture.call_as(
        principal::reader(),
        "retention.set_recent",
        json!({ "project": id, "count": 2 }),
    );
    assert_eq!(refused, Err("AUTH-401"));
}
