//! `find_reachable` against fake ports (ADR 0217).

#[cfg(test)]
mod common;

use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::Principal;
use codeskimr_mcp::ReachableArgs;
use common::tools;

#[cfg(test)]
fn args(symbol: &str) -> ReachableArgs {
    ReachableArgs {
        symbol: symbol.to_owned(),
        direction: None,
        depth: None,
        include_tests: None,
        project: None,
        limit: None,
        offset: None,
    }
}

#[test]
fn the_walk_lists_what_the_symbol_reaches_nearest_first() {
    let answer = tools()
        .find_reachable(&Principal::local_owner(), &args("7"))
        .unwrap();
    assert_eq!(answer["direction"], "outgoing");
    assert_eq!(answer["depth"], 8);
    assert_eq!(answer["cut"], false);
    let symbols = answer["symbols"].as_array().unwrap();
    assert_eq!(symbols.len(), 2);
    assert_eq!(symbols[0]["distance"], 1);
    assert_eq!(symbols[1]["distance"], 2);
    assert_eq!(symbols[1]["id"], 1);
}

#[test]
fn the_other_direction_lists_what_reaches_the_symbol() {
    let mut incoming = args("1");
    incoming.direction = Some("incoming".to_owned());
    let answer = tools()
        .find_reachable(&Principal::local_owner(), &incoming)
        .unwrap();
    assert_eq!(answer["direction"], "incoming");
    assert_eq!(answer["total"], 1);
    assert_eq!(answer["symbols"][0]["distance"], 1);
}

#[test]
fn a_symbol_without_calls_gives_an_empty_list() {
    let answer = tools()
        .find_reachable(&Principal::local_owner(), &args("1"))
        .unwrap();
    assert_eq!(answer["symbols"].as_array().unwrap().len(), 0);
}

#[test]
fn a_depth_of_zero_and_an_unknown_direction_are_refused() {
    let mut zero = args("7");
    zero.depth = Some(0);
    let error = tools()
        .find_reachable(&Principal::local_owner(), &zero)
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::ToolArgumentsInvalid);
    let mut sideways = args("7");
    sideways.direction = Some("sideways".to_owned());
    let error = tools()
        .find_reachable(&Principal::local_owner(), &sideways)
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::ToolArgumentsInvalid);
}
