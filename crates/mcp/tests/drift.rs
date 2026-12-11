//! `get_drift` against fake ports (ADR 0219).

#[cfg(test)]
mod common;

use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{PermissionSet, Principal};
use codeskimr_mcp::{DriftArgs, DriftGroup};
use common::tools;

#[cfg(test)]
fn args(group: Option<DriftGroup>) -> DriftArgs {
    DriftArgs {
        project: None,
        window_days: None,
        group,
    }
}

#[test]
fn the_series_the_markers_and_the_table_come_in_one_answer() {
    let answer = tools()
        .get_drift(&Principal::local_owner(), &args(None))
        .unwrap();
    assert_eq!(answer["schema"], 1);
    assert_eq!(answer["grouping"], "scan");
    assert_eq!(answer["scans"], 2);
    let series = answer["series"].as_array().unwrap();
    assert_eq!(series[0]["figure"], "layer_violations_new");
    assert_eq!(series[0]["points"][1]["value"], 3);
    assert_eq!(answer["markers"][0]["kind"], "program_version");
    assert_eq!(answer["markers"][0]["program_version"], "1.1.0");
    assert_eq!(answer["rows"].as_array().unwrap().len(), 4);
}

#[test]
fn the_group_is_taken() {
    let answer = tools()
        .get_drift(&Principal::local_owner(), &args(Some(DriftGroup::Week)))
        .unwrap();
    assert_eq!(answer["grouping"], "week");
}

#[test]
fn a_caller_who_may_not_read_is_refused() {
    let error = tools()
        .get_drift(&Principal::limited(PermissionSet::none()), &args(None))
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::PermissionDenied);
}

#[test]
fn an_unregistered_project_is_refused() {
    let wanted = DriftArgs {
        project: Some(999),
        ..args(None)
    };
    assert!(
        tools()
            .get_drift(&Principal::local_owner(), &wanted)
            .is_err()
    );
}
