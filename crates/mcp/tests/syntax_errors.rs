//! `find_syntax_errors` against fake ports.

#[cfg(test)]
mod common;

use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{Permission, PermissionSet, Principal};
use codeskimr_mcp::SyntaxErrorsArgs;
use common::tools;

#[cfg(test)]
fn args() -> SyntaxErrorsArgs {
    SyntaxErrorsArgs {
        project: None,
        limit: None,
        offset: None,
    }
}

#[test]
fn the_files_come_with_language_lines_and_their_first_symbol() {
    let answer = tools()
        .find_syntax_errors(&Principal::local_owner(), &args())
        .unwrap();
    assert_eq!(answer["total"], 2);
    assert_eq!(answer["files"][0]["path"], "src/Broken.cs");
    assert_eq!(answer["files"][0]["language"], "csharp");
    assert_eq!(answer["files"][0]["loc"], 12);
    assert_eq!(
        answer["files"][0]["symbol"]["qualified_name"],
        "Demo.Broken"
    );
    assert!(answer["files"][1]["symbol"].is_null());
    assert_eq!(answer["snapshot"]["id"], 10);
    assert!(answer["notice"].is_null());
}

#[test]
fn a_limit_cuts_the_list_and_says_so_without_losing_the_total() {
    let wanted = SyntaxErrorsArgs {
        limit: Some(1),
        ..args()
    };
    let answer = tools()
        .find_syntax_errors(&Principal::local_owner(), &wanted)
        .unwrap();
    assert_eq!(answer["total"], 2);
    assert_eq!(answer["files"].as_array().unwrap().len(), 1);
    assert_eq!(
        answer["notice"]["code"],
        ErrorCode::ResponseLimitExceeded.id()
    );
}

#[test]
fn reading_needs_the_read_right_and_an_unknown_project_is_refused() {
    let nobody = Principal::limited(PermissionSet::none());
    let error = tools().find_syntax_errors(&nobody, &args()).unwrap_err();
    assert_eq!(error.code(), ErrorCode::PermissionDenied);
    let reader = Principal::limited(PermissionSet::none().with(Permission::Read));
    assert!(tools().find_syntax_errors(&reader, &args()).is_ok());
    let unknown = SyntaxErrorsArgs {
        project: Some(9999),
        ..args()
    };
    let error = tools()
        .find_syntax_errors(&Principal::local_owner(), &unknown)
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::ProjectNotRegistered);
}
