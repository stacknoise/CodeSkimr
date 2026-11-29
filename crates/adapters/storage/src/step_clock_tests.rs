//! The times kept for the steps of a write add up to the time of the write: the step `Facts` holds
//! the steps that run inside it, so it keeps only its own time.

use codeskimr_application::stage::PersistStep;

use crate::snapshots::StepClock;

fn duration_of(times: &[codeskimr_application::ports::StepTime], step: PersistStep) -> u64 {
    times
        .iter()
        .find(|time| time.step == step)
        .map_or(0, |time| time.duration_ms)
}

#[test]
fn the_facts_keep_their_own_time_without_the_steps_inside_them() {
    let report = |_: PersistStep| {};
    let clock = StepClock::new(&report);
    clock.keep(PersistStep::References, 40);
    clock.keep(PersistStep::ReferenceIndexes, 430);
    clock.keep(PersistStep::Fingerprints, 45);
    clock.keep(PersistStep::Facts, 600);
    clock.keep(PersistStep::Commit, 80);
    let times = clock.times();
    assert_eq!(duration_of(&times, PersistStep::Facts), 85);
    assert_eq!(duration_of(&times, PersistStep::References), 40);
    let sum: u64 = times.iter().map(|time| time.duration_ms).sum();
    assert_eq!(sum, 680);
}

#[test]
fn a_write_without_nested_steps_keeps_the_time_of_the_facts() {
    let report = |_: PersistStep| {};
    let clock = StepClock::new(&report);
    clock.keep(PersistStep::Facts, 7);
    assert_eq!(duration_of(&clock.times(), PersistStep::Facts), 7);
}
