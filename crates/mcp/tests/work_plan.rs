//! `submit_plan` and `get_work_feedback` (ADR 0317) over a desk in memory: the plan goes in, the
//! answer of the person comes back as data in a frame, the rights and the switch of the project
//! are checked, and the text of an agent is never part of a `Debug` print.

#[cfg(test)]
mod common;

use codeskimr_application::work_plan_doubles::EXAMPLE_BRANCH;
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{Permission, PermissionSet, Principal};
use codeskimr_mcp::{McpError, SubmitPlanArgs, WorkFeedbackArgs};
use common::tools_following;
use serde_json::Value;

const SECRET: &str = "step one: touch the secret-ledger";

#[cfg(test)]
fn submit(plan: &str, branch: Option<&str>) -> SubmitPlanArgs {
    SubmitPlanArgs {
        plan: plan.to_owned(),
        branch: branch.map(str::to_owned),
        project: None,
    }
}

#[cfg(test)]
fn feedback(branch: Option<&str>) -> WorkFeedbackArgs {
    WorkFeedbackArgs {
        branch: branch.map(str::to_owned),
        project: None,
    }
}

#[cfg(test)]
fn code_of(result: Result<Value, McpError>) -> ErrorCode {
    result.unwrap_err().code()
}

#[cfg(test)]
fn owner() -> Principal {
    Principal::local_owner()
}

#[test]
fn a_plan_is_handed_in_and_read_back_with_its_version_and_state() {
    let tools = tools_following(true);
    let receipt = tools
        .submit_plan(&owner(), &submit(SECRET, Some(EXAMPLE_BRANCH)))
        .unwrap();
    assert_eq!(receipt["version"], 1);
    assert_eq!(receipt["state"], "waiting");
    let answer = tools.get_work_feedback(&owner(), &feedback(None)).unwrap();
    assert_eq!(answer["branch"], EXAMPLE_BRANCH);
    assert_eq!(answer["plan"]["text"], SECRET);
    assert_eq!(answer["plan"]["state"], "waiting");
    assert!(answer["frame"].as_str().unwrap().starts_with("DATA"));
    assert_eq!(answer["objections"], 0);
}

#[test]
fn a_new_plan_raises_the_version() {
    let tools = tools_following(true);
    tools
        .submit_plan(&owner(), &submit("one", Some(EXAMPLE_BRANCH)))
        .unwrap();
    let second = tools.submit_plan(&owner(), &submit("two", None)).unwrap();
    assert_eq!(second["version"], 2);
}

#[test]
fn a_project_that_does_not_follow_its_branches_refuses_both_tools() {
    let tools = tools_following(false);
    assert_eq!(
        code_of(tools.submit_plan(&owner(), &submit("plan", None))),
        ErrorCode::WorkNotFollowed
    );
    assert_eq!(
        code_of(tools.get_work_feedback(&owner(), &feedback(None))),
        ErrorCode::WorkNotFollowed
    );
}

#[test]
fn empty_plans_and_unknown_branches_are_refused_without_naming_the_text() {
    let tools = tools_following(true);
    let empty = tools.submit_plan(&owner(), &submit("  \u{7} ", None));
    assert_eq!(code_of(empty), ErrorCode::WorkPlanInvalid);
    let unknown = tools.submit_plan(&owner(), &submit(SECRET, Some("other/branch")));
    let shown = format!("{:?}", unknown.as_ref().unwrap_err());
    assert!(!shown.contains("secret-ledger") && !shown.contains("other/branch"));
    assert_eq!(code_of(unknown), ErrorCode::WorkForBranchNotFound);
}

#[test]
fn a_caller_without_the_right_to_annotate_is_refused() {
    let tools = tools_following(true);
    let reader = Principal::limited(PermissionSet::none().with(Permission::Read));
    assert_eq!(
        code_of(tools.submit_plan(&reader, &submit("plan", None))),
        ErrorCode::PermissionDenied
    );
    assert_eq!(
        code_of(tools.get_work_feedback(&reader, &feedback(None))),
        ErrorCode::PermissionDenied
    );
}

#[test]
fn the_debug_print_of_the_arguments_holds_no_text() {
    let shown = format!("{:?}", submit(SECRET, Some(EXAMPLE_BRANCH)));
    assert!(!shown.contains("secret-ledger") && !shown.contains(EXAMPLE_BRANCH));
    assert!(shown.contains("plan_chars"));
    let shown = format!("{:?}", feedback(Some(EXAMPLE_BRANCH)));
    assert!(!shown.contains(EXAMPLE_BRANCH));
}

