//! Tests of the plan of the polls (ADR 0315; tests only).

use std::time::Duration;

use codeskimr_codes::ErrorCode;

use super::{PollPlan, may_poll};

fn seconds(plan: &PollPlan) -> u64 {
    plan.delay().as_secs()
}

#[test]
fn each_failure_doubles_the_wait_up_to_one_hour_and_a_success_resets_it() {
    let mut plan = PollPlan::new(60);
    assert_eq!(seconds(&plan), 60);
    plan.failed(ErrorCode::GitFetchFailed);
    assert_eq!(seconds(&plan), 120);
    plan.failed(ErrorCode::GitFetchFailed);
    assert_eq!(seconds(&plan), 240);
    for _ in 0..40 {
        plan.failed(ErrorCode::WorkFetchOverLimit);
    }
    assert_eq!(plan.delay(), Duration::from_secs(3600));
    plan.succeeded();
    assert_eq!(seconds(&plan), 60);
}

#[test]
fn a_refused_login_stops_the_polling_until_the_person_acts() {
    let mut plan = PollPlan::new(60);
    plan.failed(ErrorCode::GitAuthRequired);
    assert!(plan.is_stopped());
    assert!(!may_poll(true, &plan));
    plan.succeeded();
    assert!(
        plan.is_stopped(),
        "a success of another call does not undo the stop"
    );
    plan.resume();
    assert!(may_poll(true, &plan));
    assert_eq!(seconds(&plan), 60);
}

#[test]
fn nothing_is_polled_while_the_area_is_off() {
    let plan = PollPlan::new(60);
    assert!(!may_poll(false, &plan));
    assert!(may_poll(true, &plan));
}

#[test]
fn an_interval_over_the_ceiling_is_kept_and_never_shortened() {
    let mut plan = PollPlan::new(100_000);
    assert_eq!(plan.delay(), Duration::from_secs(100_000));
    plan.failed(ErrorCode::GitFetchFailed);
    assert_eq!(plan.delay(), Duration::from_secs(100_000));
}

#[test]
fn an_interval_under_the_minimum_is_raised_and_many_failures_end_quickly() {
    let mut plan = PollPlan::new(0);
    assert!(plan.delay() >= Duration::from_secs(15));
    for _ in 0..100_000 {
        plan.failed(ErrorCode::GitFetchFailed);
    }
    assert_eq!(plan.delay(), Duration::from_secs(3600));
}

#[test]
fn a_missing_secret_stops_the_polling_too() {
    let mut plan = PollPlan::new(60);
    plan.failed(ErrorCode::CredentialNotFound);
    assert!(plan.is_stopped());
}
