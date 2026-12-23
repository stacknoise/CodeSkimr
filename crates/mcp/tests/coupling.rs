//! `find_change_coupling` against fake ports (ADR 0220).

#[cfg(test)]
mod common;

use codeskimr_domain::Principal;
use codeskimr_mcp::CouplingArgs;
use common::tools;

#[cfg(test)]
fn args() -> CouplingArgs {
    CouplingArgs {
        project: None,
        window: None,
        min_shared: None,
        only_hidden: None,
        limit: None,
        offset: None,
    }
}

#[test]
fn files_that_change_in_the_same_scans_form_a_pair() {
    let answer = tools()
        .find_change_coupling(&Principal::local_owner(), &args())
        .unwrap();
    assert_eq!(answer["snapshot"]["id"], 10);
    assert_eq!(answer["total"], 1);
    assert_eq!(answer["pairs"][0]["a"], "src/Invoice.cs");
    assert_eq!(answer["pairs"][0]["b"], "src/Order.cs");
    assert_eq!(answer["pairs"][0]["shared"], 6);
    assert_eq!(answer["pairs"][0]["coupling"], 100);
    assert_eq!(answer["pairs"][0]["hidden"], true);
}

#[test]
fn the_scan_with_forty_changed_files_is_skipped_and_counted() {
    let answer = tools()
        .find_change_coupling(&Principal::local_owner(), &args())
        .unwrap();
    assert_eq!(answer["scans"], 6);
    assert_eq!(answer["skipped"], 1);
}

#[test]
fn a_higher_minimum_leaves_the_pair_out() {
    let strict = CouplingArgs {
        min_shared: Some(7),
        ..args()
    };
    let answer = tools()
        .find_change_coupling(&Principal::local_owner(), &strict)
        .unwrap();
    assert_eq!(answer["total"], 0);
    assert_eq!(answer["pairs"].as_array().unwrap().len(), 0);
}
