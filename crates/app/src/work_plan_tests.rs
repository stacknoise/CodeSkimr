//! The plan of a work, from the tool of the agent to the decision of the person (ADR 0317).

use std::sync::Arc;

use codeskimr_application::config::Config;
use codeskimr_application::ports::{PlanState, WorkPlans, WorkSignals, WorkStore};
use codeskimr_application::work_plan::WorkPlanDesk;
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{ProjectId, WorkId, WorkPhase};
use serde_json::{Value, json};

use crate::ui_commands::tests::Fixture;
use crate::work_commands_tests::{catalog, followed};
use crate::work_plan_desk::plan_desk;

const BRANCH: &str = "claude/example";

/// A fixture with a followed branch, the desk over its catalog and the ids.
fn world() -> (Fixture, Arc<WorkPlanDesk>, ProjectId, WorkId) {
    let fixture = Fixture::installed_with(None, Some("[work]\nenabled = true\n"));
    let project = fixture.scanned();
    let work = followed(&fixture, project);
    let store = Arc::new(catalog(&fixture));
    store.set_followed(ProjectId::new(project), true).unwrap();
    let desk = plan_desk(&store, &Config::defaults().unwrap());
    (fixture, desk, ProjectId::new(project), work.id)
}

fn code<T>(result: Result<T, codeskimr_application::error::CodedError>) -> ErrorCode {
    result.map(|_| ()).unwrap_err().code()
}

fn plan(fixture: &Fixture, project: ProjectId, work: WorkId) -> Result<Value, &'static str> {
    fixture.call(
        "work.plan",
        json!({ "project": project.get(), "work": work.get() }),
    )
}

fn decide(
    fixture: &Fixture,
    (project, work): (ProjectId, WorkId),
    (version, decision): (u32, &str),
) -> Result<Value, &'static str> {
    fixture.call(
        "work.plan_decide",
        json!({
            "project": project.get(), "work": work.get(),
            "version": version, "decision": decision, "comment": "looks fine",
        }),
    )
}

#[test]
fn an_agent_hands_in_a_plan_and_the_person_approves_the_version_they_saw() {
    let (fixture, desk, project, work) = world();
    assert_eq!(plan(&fixture, project, work).unwrap()["plan"], Value::Null);
    let receipt = desk
        .submit(project, (Some(BRANCH), "  Step one\u{7}\nStep two "))
        .unwrap();
    assert_eq!((receipt.version, receipt.state), (1, PlanState::Waiting));
    let shown = plan(&fixture, project, work).unwrap();
    assert_eq!(shown["plan"]["text"], json!("Step one\nStep two"));
    assert_eq!(shown["plan"]["state"], json!("waiting"));
    let phase = catalog(&fixture).work(project, work).unwrap().phase;
    assert_eq!(
        phase,
        WorkPhase::Plan,
        "handing in a plan moves the work to the plan"
    );
    let approved = decide(&fixture, (project, work), (1, "approved")).unwrap();
    assert_eq!(approved["plan"]["state"], json!("approved"));
    assert_eq!(approved["plan"]["comment"], json!("looks fine"));
    let phase = catalog(&fixture).work(project, work).unwrap().phase;
    assert_eq!(phase, WorkPhase::Work, "an approval lets the agent work");
}

#[test]
fn a_decision_for_another_version_is_refused_and_a_new_plan_voids_an_approval() {
    let (fixture, desk, project, work) = world();
    desk.submit(project, (Some(BRANCH), "first")).unwrap();
    decide(&fixture, (project, work), (1, "approved")).unwrap();
    desk.submit(project, (None, "second")).unwrap();
    let kept = plan(&fixture, project, work).unwrap();
    assert_eq!(kept["plan"]["state"], json!("changed_after_approval"));
    assert_eq!(
        decide(&fixture, (project, work), (1, "approved")),
        Err("WRK-303"),
        "the person saw version one, the plan is version two"
    );
    assert_eq!(
        decide(&fixture, (project, work), (2, "maybe")),
        Err("API-101")
    );
    let feedback = desk.feedback(project, None).unwrap();
    assert_eq!(
        feedback.plan.unwrap().state,
        PlanState::WaitingAfterApproval
    );
}

#[test]
fn only_the_right_to_annotate_decides_and_a_plan_can_be_read_with_the_right_to_read() {
    let (fixture, desk, project, work) = world();
    desk.submit(project, (Some(BRANCH), "plan")).unwrap();
    let reader = crate::principal::reader;
    let input = json!({ "project": project.get(), "work": work.get(), "version": 1, "decision": "approved" });
    assert_eq!(
        fixture.call_as(reader(), "work.plan_decide", input),
        Err("AUTH-401")
    );
    let read = json!({ "project": project.get(), "work": work.get() });
    assert!(fixture.call_as(reader(), "work.plan", read).is_ok());
    assert_eq!(
        decide(&fixture, (project, WorkId::new(9_999)), (1, "approved")),
        Err("WRK-201")
    );
}

#[test]
fn the_desk_refuses_bad_plans_and_unknown_branches() {
    let (_fixture, desk, project, _work) = world();
    assert_eq!(
        code(desk.submit(project, (Some(BRANCH), " \u{200b} "))),
        ErrorCode::WorkPlanInvalid
    );
    let long = "x".repeat(4_001);
    assert_eq!(
        code(desk.submit(project, (Some(BRANCH), &long))),
        ErrorCode::WorkPlanInvalid
    );
    let branch = "b".repeat(201);
    assert_eq!(
        code(desk.submit(project, (Some(&branch), "plan"))),
        ErrorCode::WorkPlanInvalid
    );
    assert_eq!(
        code(desk.submit(project, (Some("claude/other"), "plan"))),
        ErrorCode::WorkForBranchNotFound
    );
    assert_eq!(
        code(desk.submit(project, (None, "plan"))),
        ErrorCode::WorkForBranchNotFound,
        "no work waits in the plan yet"
    );
}

#[test]
fn the_desk_refuses_too_many_plans_and_unfollowed_projects() {
    let (fixture, desk, project, work) = world();
    for _ in 0..6 {
        desk.submit(project, (Some(BRANCH), "plan")).unwrap();
    }
    assert_eq!(
        code(desk.submit(project, (Some(BRANCH), "plan"))),
        ErrorCode::WorkPlanWritesOverLimit
    );
    let store = catalog(&fixture);
    store.set_followed(project, false).unwrap();
    assert_eq!(
        code(desk.submit(project, (Some(BRANCH), "plan"))),
        ErrorCode::WorkNotFollowed
    );
    assert_eq!(
        code(desk.feedback(project, None)),
        ErrorCode::WorkNotFollowed
    );
    assert_eq!(store.plan(project, work).unwrap().unwrap().version, 6);
}

#[test]
fn the_debug_output_of_a_plan_and_of_the_answers_holds_no_text() {
    let (fixture, desk, project, work) = world();
    desk.submit(project, (Some(BRANCH), "secret plan words"))
        .unwrap();
    decide(&fixture, (project, work), (1, "approved")).unwrap();
    let kept = catalog(&fixture).plan(project, work).unwrap().unwrap();
    let feedback = desk.feedback(project, None).unwrap();
    for shown in [format!("{kept:?}"), format!("{feedback:?}")] {
        assert!(!shown.contains("secret"), "{shown}");
    }
}
