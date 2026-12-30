//! Tests of the gate in front of the polls (ADR 0315; tests only).

use codeskimr_domain::ProjectId;

use super::PollGate;

#[test]
fn a_project_is_polled_by_one_call_at_a_time_and_is_free_after_the_pass() {
    let gate = PollGate::new(4);
    let pass = gate.enter(ProjectId::new(1));
    assert!(pass.is_some());
    assert!(gate.enter(ProjectId::new(1)).is_none());
    drop(pass);
    assert!(gate.enter(ProjectId::new(1)).is_some());
}

#[test]
fn the_machine_limit_holds_back_further_projects() {
    let gate = PollGate::new(2);
    let first = gate.enter(ProjectId::new(1));
    let second = gate.enter(ProjectId::new(2));
    assert!(first.is_some() && second.is_some());
    assert!(gate.enter(ProjectId::new(3)).is_none());
    drop(first);
    assert!(gate.enter(ProjectId::new(3)).is_some());
}

#[test]
fn a_gate_with_no_room_lets_nobody_in() {
    assert!(PollGate::new(0).enter(ProjectId::new(1)).is_none());
}
