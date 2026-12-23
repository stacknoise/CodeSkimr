//! `find_patterns` against fake ports (ADR 0152).

#[cfg(test)]
mod common;

use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{Permission, PermissionSet, Principal};
use codeskimr_mcp::PatternsArgs;
use common::tools;

#[cfg(test)]
fn args() -> PatternsArgs {
    PatternsArgs {
        project: None,
        pattern: None,
        certainty: None,
        sort: None,
        descending: None,
        limit: Some(3),
        offset: None,
    }
}

#[test]
fn the_places_come_with_role_certainty_and_path() {
    let answer = tools()
        .find_patterns(&Principal::local_owner(), &args())
        .unwrap();
    assert_eq!(answer["snapshot"]["id"], 10);
    assert_eq!(answer["total"], 4);
    assert_eq!(answer["places"][0]["pattern"], "observer");
    assert_eq!(answer["places"][0]["certainty"], "probable");
    assert_eq!(answer["places"][0]["experimental"], true);
    assert_eq!(answer["places"][0]["path"], "src/bus.ts");
    assert!(
        answer["places"]
            .as_array()
            .unwrap()
            .iter()
            .any(|place| place["role"] == "holder" && place["qualified_name"] == "EventBus")
    );
    assert_eq!(answer["notice"]["code"], "MCP-501");
    assert_eq!(answer["truncated"], false);
}

#[test]
fn a_filter_narrows_the_list() {
    let none = PatternsArgs {
        pattern: Some("decorator".to_owned()),
        ..args()
    };
    let answer = tools()
        .find_patterns(&Principal::local_owner(), &none)
        .unwrap();
    assert_eq!(answer["total"], 0);
    let probable = PatternsArgs {
        certainty: Some("probable".to_owned()),
        pattern: Some("observer".to_owned()),
        ..args()
    };
    let answer = tools()
        .find_patterns(&Principal::local_owner(), &probable)
        .unwrap();
    assert_eq!(answer["total"], 4);
    assert_eq!(answer["places"][0]["certainty"], "probable");
}

#[test]
fn an_unknown_pattern_or_certainty_is_refused() {
    for wrong in [
        PatternsArgs {
            pattern: Some("visitor".to_owned()),
            ..args()
        },
        PatternsArgs {
            certainty: Some("sure".to_owned()),
            ..args()
        },
    ] {
        let failure = tools()
            .find_patterns(&Principal::local_owner(), &wrong)
            .unwrap_err();
        assert_eq!(failure.code(), ErrorCode::ToolArgumentsInvalid);
    }
}

#[test]
fn a_principal_without_the_read_right_is_refused() {
    let nobody = Principal::limited(PermissionSet::none().with(Permission::Scan));
    let failure = tools().find_patterns(&nobody, &args()).unwrap_err();
    assert_eq!(failure.code(), ErrorCode::PermissionDenied);
}

#[test]
fn the_places_follow_the_sort_and_an_unknown_column_is_refused() {
    let roles = |descending: bool| {
        let sorted = PatternsArgs {
            sort: Some("role".to_owned()),
            descending: Some(descending),
            limit: Some(10),
            ..args()
        };
        let answer = tools()
            .find_patterns(&Principal::local_owner(), &sorted)
            .unwrap();
        answer["places"]
            .as_array()
            .unwrap()
            .iter()
            .map(|place| place["role"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    let (up, down) = (roles(false), roles(true));
    let (mut ascending, mut descending) = (up.clone(), down.clone());
    ascending.sort();
    descending.sort();
    descending.reverse();
    let unknown = PatternsArgs {
        sort: Some("nonsense".to_owned()),
        ..args()
    };
    let refused = tools().find_patterns(&Principal::local_owner(), &unknown);
    assert_eq!(
        (
            up == ascending,
            down == descending,
            up.len() > 1,
            refused.is_err()
        ),
        (true, true, true, true)
    );
}
