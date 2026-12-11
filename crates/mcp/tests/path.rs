//! `find_path` against fake ports (ADR 0217).

#[cfg(test)]
mod common;

use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::Principal;
use codeskimr_mcp::PathArgs;
use common::tools;

#[cfg(test)]
fn path(from: &str, to: &str) -> PathArgs {
    PathArgs {
        from: from.to_owned(),
        to: to.to_owned(),
        depth: None,
        paths: None,
        include_tests: None,
        project: None,
    }
}

#[test]
fn a_path_lists_its_steps_and_is_as_certain_as_the_weakest_one() {
    let answer = tools()
        .find_path(&Principal::local_owner(), &path("7", "1"))
        .unwrap();
    let route = &answer["routes"][0];
    assert_eq!(route["length"], 2);
    assert_eq!(route["confidence"], "probable");
    assert_eq!(route["presumed_steps"], 1);
    assert_eq!(
        route["steps"][0]["callee"]["qualified_name"],
        "App.Domain.Invoice"
    );
    assert_eq!(route["steps"][0]["line"], 12);
    assert_eq!(route["steps"][1]["confidence"], "certain");
    assert_eq!(answer["depth"], 8);
    assert_eq!(answer["cut"], false);
}

#[test]
fn no_path_is_an_empty_list_and_a_depth_of_zero_is_refused() {
    let none = tools()
        .find_path(&Principal::local_owner(), &path("1", "7"))
        .unwrap();
    assert_eq!(none["routes"].as_array().unwrap().len(), 0);
    let mut zero = path("7", "1");
    zero.depth = Some(0);
    let error = tools()
        .find_path(&Principal::local_owner(), &zero)
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::ToolArgumentsInvalid);
}
