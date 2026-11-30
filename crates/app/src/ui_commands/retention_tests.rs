//! `retention.get` and `retention.set` through the path the server takes (ADR 0133).

use serde_json::json;

use super::stats_tests::project;
use super::tests::Fixture;
use crate::principal;

#[test]
fn a_project_keeps_the_default_until_it_chooses_a_number_and_goes_back_to_it() {
    let fixture = Fixture::installed(None);
    let id = project(&fixture);
    let first = fixture
        .call("retention.get", json!({ "project": id }))
        .unwrap();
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
