//! `impact_of_diff` against fake ports.

#[cfg(test)]
mod common;

use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{PermissionSet, Principal};
use codeskimr_mcp::DiffArgs;
use std::sync::{Arc, Mutex, PoisonError};

use codeskimr_application::compare::{
    ComparisonRequest, MetricComparison, MetricsRequest, ScanComparison, ScanDiffs,
};
use codeskimr_application::error::CodedError;
use codeskimr_domain::SnapshotId;
use common::{FakeDiffs, tools, tools_verifying};

#[cfg(test)]
fn args(base: Option<u64>, target: Option<u64>) -> DiffArgs {
    DiffArgs {
        project: None,
        base,
        since: None,
        target,
        more_targets: Vec::new(),
        in_between: None,
        metrics: None,
        metrics_level: None,
        include_tests: None,
        name: None,
        cause: None,
        kind: None,
        public_only: None,
        only_open: None,
        limit: None,
        offset: None,
    }
}

#[test]
fn the_answer_names_both_scans_and_the_limit_of_what_it_sees() {
    let answer = tools()
        .impact_of_diff(&Principal::local_owner(), &args(None, None))
        .unwrap();
    assert_eq!(answer["schema"], 1);
    assert_eq!(answer["base"]["snapshot"], 1);
    assert_eq!(answer["target"]["snapshot"], 2);
    assert_eq!(answer["direct_usages_only"], true);
    assert!(
        answer["note"]
            .as_str()
            .unwrap()
            .contains("Only direct usages are known"),
        "the answer says what the comparison does not see"
    );
}

#[test]
fn the_checklist_lists_the_usages_that_were_not_touched() {
    let answer = tools()
        .impact_of_diff(&Principal::local_owner(), &args(Some(5), Some(6)))
        .unwrap();
    assert_eq!(answer["base"]["snapshot"], 5);
    assert_eq!(answer["target"]["snapshot"], 6);
    let impact = &answer["impact"]["items"][0];
    assert_eq!(impact["cause"], "removed");
    assert_eq!(impact["symbol"]["qualified_name"], "Shop.Checkout.Cart.Pay");
    assert_eq!(impact["usages"]["total"], 2);
    assert_eq!(impact["usages"]["is_cut"], true);
    assert_eq!(impact["usages"]["items"][0]["status"], "not_touched");
    assert_eq!(impact["usages"]["items"][0]["confidence"], "certain");
    assert_eq!(impact["usages"]["items"][0]["verified"], false);
    assert_eq!(impact["usages"]["items"][0]["line"], 11);
    assert_eq!(impact["not_touched"], 1);
}

#[test]
fn the_summary_counts_the_checklist() {
    let answer = tools()
        .impact_of_diff(&Principal::local_owner(), &args(Some(5), Some(6)))
        .unwrap();
    assert_eq!(answer["summary"]["changed_symbols"], 1);
    assert_eq!(answer["summary"]["public_symbols"], 1);
    assert_eq!(answer["summary"]["usages_not_touched"], 1);
    assert_eq!(answer["is_cut"], true);
}

/// Remembers the further targets of the metric request it is asked for.
#[derive(Default)]
struct Recorder(Mutex<Vec<SnapshotId>>, Mutex<bool>);

impl ScanDiffs for Recorder {
    fn compare(&self, request: &ComparisonRequest) -> Result<ScanComparison, CodedError> {
        *self.1.lock().unwrap_or_else(PoisonError::into_inner) = request.only_in_between;
        FakeDiffs.compare(request)
    }

    fn compare_metrics(&self, request: &MetricsRequest) -> Result<MetricComparison, CodedError> {
        let mut seen = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        seen.clone_from(&request.more_targets);
        drop(seen);
        FakeDiffs.compare_metrics(request)
    }
}

#[test]
fn the_metric_changes_take_the_further_targets_too() {
    let recorder = Arc::new(Recorder::default());
    let tools = tools_verifying(recorder.clone(), Arc::default(), Arc::default());
    let asked = DiffArgs {
        metrics: Some(true),
        more_targets: vec![7],
        ..args(Some(5), Some(6))
    };
    let _ = tools.impact_of_diff(&Principal::local_owner(), &asked);
    let seen = recorder.0.lock().unwrap_or_else(PoisonError::into_inner);
    assert_eq!(*seen, vec![SnapshotId::new(7)]);
}

#[test]
fn the_filter_in_between_reaches_the_comparison() {
    let recorder = Arc::new(Recorder::default());
    let tools = tools_verifying(recorder.clone(), Arc::default(), Arc::default());
    let asked = DiffArgs {
        in_between: Some(true),
        more_targets: vec![7],
        ..args(Some(5), Some(6))
    };
    tools
        .impact_of_diff(&Principal::local_owner(), &asked)
        .unwrap();
    assert!(*recorder.1.lock().unwrap_or_else(PoisonError::into_inner));
}

#[test]
fn a_base_that_is_not_older_is_refused_with_its_code() {
    let failure = tools()
        .impact_of_diff(&Principal::local_owner(), &args(Some(3), Some(3)))
        .unwrap_err();
    assert_eq!(failure.code(), ErrorCode::ComparisonOrderInvalid);
}

#[test]
fn without_the_right_to_read_nothing_is_answered() {
    let nobody = Principal::limited(PermissionSet::none());
    let failure = tools()
        .impact_of_diff(&nobody, &args(None, None))
        .unwrap_err();
    assert_eq!(failure.code(), ErrorCode::PermissionDenied);
}

#[test]
fn the_metric_changes_come_only_when_they_are_asked_for() {
    let plain = tools()
        .impact_of_diff(&Principal::local_owner(), &args(None, None))
        .unwrap();
    assert!(plain.get("metrics").is_none());
    let asked = DiffArgs {
        metrics: Some(true),
        ..args(Some(5), Some(6))
    };
    let answer = tools()
        .impact_of_diff(&Principal::local_owner(), &asked)
        .unwrap();
    let metrics = &answer["metrics"];
    assert_eq!(metrics["level"], "member");
    assert_eq!(metrics["target"]["snapshot"], 6);
    assert_eq!(
        metrics["worse"]["items"][0]["name"],
        "Shop.Checkout.Cart.Pay"
    );
    assert_eq!(metrics["worse"]["items"][0]["moves"][0]["metric"], "cc");
    assert_eq!(metrics["worse"]["items"][0]["crosses"], true);
    assert_eq!(metrics["better"]["total"], 0);
}

#[test]
fn an_unknown_level_of_the_metric_changes_is_refused() {
    let asked = DiffArgs {
        metrics: Some(true),
        metrics_level: Some("galaxy".to_owned()),
        ..args(None, None)
    };
    let error = tools()
        .impact_of_diff(&Principal::local_owner(), &asked)
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::RequestInvalid);
}

#[test]
fn a_filter_keeps_the_symbols_it_names_and_counts_only_those() {
    let kept = DiffArgs {
        name: Some("cart.PAY".to_owned()),
        cause: Some("removed".to_owned()),
        ..args(Some(5), Some(6))
    };
    let answer = tools()
        .impact_of_diff(&Principal::local_owner(), &kept)
        .unwrap();
    assert_eq!(answer["impact"]["total"], 1);
    let none = DiffArgs {
        name: Some("no such symbol".to_owned()),
        ..args(Some(5), Some(6))
    };
    let answer = tools()
        .impact_of_diff(&Principal::local_owner(), &none)
        .unwrap();
    assert_eq!(answer["impact"]["total"], 0);
}

#[test]
fn an_unknown_cause_or_kind_is_refused() {
    for asked in [
        DiffArgs {
            cause: Some("vanished".to_owned()),
            ..args(None, None)
        },
        DiffArgs {
            kind: Some("galaxy".to_owned()),
            ..args(None, None)
        },
    ] {
        let error = tools()
            .impact_of_diff(&Principal::local_owner(), &asked)
            .unwrap_err();
        assert_eq!(error.code(), ErrorCode::RequestInvalid);
    }
}

#[test]
fn a_cut_answer_carries_the_notice_and_the_limit_is_held_to_the_maximum() {
    let cut = tools()
        .impact_of_diff(&Principal::local_owner(), &args(Some(5), Some(6)))
        .unwrap();
    assert_eq!(cut["notice"]["code"], "MCP-501");
    let wide = DiffArgs {
        limit: Some(1_000_000),
        ..args(Some(5), Some(6))
    };
    let held = tools()
        .impact_of_diff(&Principal::local_owner(), &wide)
        .unwrap();
    // The limits of the test server hold a call to three entries.
    assert_eq!(held["notice"]["params"]["limit"], "3");
}

#[cfg(test)]
fn since(text: &str, base: Option<u64>) -> DiffArgs {
    DiffArgs {
        since: Some(text.to_owned()),
        ..args(base, None)
    }
}

#[test]
fn since_a_branch_compares_the_scan_of_that_branch_with_the_newest() {
    let answer = tools()
        .impact_of_diff(&Principal::local_owner(), &since("branch:main", None))
        .unwrap();
    assert_eq!(answer["base"]["snapshot"], 1);
    assert_eq!(answer["target"]["snapshot"], 2);
}

#[test]
fn since_a_release_compares_the_snapshot_with_that_name_with_the_newest() {
    let answer = tools()
        .impact_of_diff(&Principal::local_owner(), &since("release:v1.0.0", None))
        .unwrap();
    assert_eq!(answer["base"]["snapshot"], 1);
    assert_eq!(answer["target"]["snapshot"], 2);
}

#[test]
fn since_a_state_that_no_scan_read_is_not_found_and_never_another_comparison() {
    let failure = tools()
        .impact_of_diff(&Principal::local_owner(), &since("branch:feature", None))
        .unwrap_err();
    assert_eq!(failure.code(), ErrorCode::BaseNotFound);
}

#[test]
fn since_needs_a_kind_and_does_not_go_with_base() {
    for asked in [since("main", None), since("branch:main", Some(1))] {
        let failure = tools()
            .impact_of_diff(&Principal::local_owner(), &asked)
            .unwrap_err();
        assert_eq!(failure.code(), ErrorCode::ToolArgumentsInvalid);
    }
}

#[test]
fn since_a_commit_start_that_is_too_short_is_not_found() {
    let failure = tools()
        .impact_of_diff(&Principal::local_owner(), &since("commit:3f", None))
        .unwrap_err();
    assert_eq!(failure.code(), ErrorCode::BaseNotFound);
}
