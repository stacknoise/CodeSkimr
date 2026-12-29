//! `trace_to_code` against fake ports (ADR 0311).

#[cfg(test)]
mod common;

use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{Permission, PermissionSet, Principal};
use codeskimr_mcp::TraceArgs;
use common::tools;

#[cfg(test)]
const TRACE: &str = "System.Exception: boom\n   at System.Linq.Enumerable.First[T](IEnumerable`1 source)\n   at Demo.Nowhere.Missing()\n";

#[cfg(test)]
fn args(text: &str) -> TraceArgs {
    TraceArgs {
        text: text.to_owned(),
        language: None,
        project: None,
    }
}

#[test]
fn the_frames_come_with_their_status_and_the_snapshot() {
    let answer = tools()
        .trace_to_code(&Principal::local_owner(), &args(TRACE))
        .unwrap();
    assert_eq!(answer["snapshot"]["id"], 10);
    assert_eq!(answer["language"], "csharp");
    assert_eq!(answer["cut"], false);
    let frames = answer["frames"].as_array().unwrap();
    assert_eq!(frames.len(), 2);
    assert_eq!(frames[0]["status"], "outside");
    assert_eq!(frames[1]["status"], "not_found");
    assert_eq!(frames[1]["name"], "Demo.Nowhere.Missing");
}

#[test]
fn a_language_can_be_named_and_a_wrong_one_is_refused() {
    let named = TraceArgs {
        language: Some("csharp".to_owned()),
        ..args(TRACE)
    };
    assert!(
        tools()
            .trace_to_code(&Principal::local_owner(), &named)
            .is_ok()
    );
    let wrong = TraceArgs {
        language: Some("cobol".to_owned()),
        ..args(TRACE)
    };
    let error = tools()
        .trace_to_code(&Principal::local_owner(), &wrong)
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::ToolArgumentsInvalid);
}

#[test]
fn a_text_without_a_stack_trace_is_refused_without_echoing_it() {
    let error = tools()
        .trace_to_code(&Principal::local_owner(), &args("CanaryText only"))
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::StackTraceLanguageUnknown);
    assert!(!format!("{error:?} {error}").contains("CanaryText"));
}

#[test]
fn reading_needs_the_read_right_and_an_unknown_project_is_refused() {
    let nobody = Principal::limited(PermissionSet::none());
    let error = tools().trace_to_code(&nobody, &args(TRACE)).unwrap_err();
    assert_eq!(error.code(), ErrorCode::PermissionDenied);
    let reader = Principal::limited(PermissionSet::none().with(Permission::Read));
    assert!(tools().trace_to_code(&reader, &args(TRACE)).is_ok());
    let unknown = TraceArgs {
        project: Some(9999),
        ..args(TRACE)
    };
    let error = tools()
        .trace_to_code(&Principal::local_owner(), &unknown)
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::ProjectNotRegistered);
}

#[test]
fn debug_output_of_the_arguments_holds_nothing_of_the_text() {
    let printed = format!("{:?}", args("CanaryText at Secret.Name()"));
    assert!(!printed.contains("Canary"));
    assert!(!printed.contains("Secret"));
}
