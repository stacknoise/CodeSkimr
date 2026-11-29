//! The times of the steps of a write add up to the time of the write: the step `Facts` is stored with
//! the steps that run inside it, so the history reads only its own time.

use codeskimr_application::ports::StepTime;
use codeskimr_application::stage::PersistStep;

use crate::scan_log::own_facts;

fn step(step: PersistStep, duration_ms: u64) -> StepTime {
    StepTime { step, duration_ms }
}

fn duration_of(times: &[StepTime], wanted: PersistStep) -> u64 {
    times
        .iter()
        .find(|time| time.step == wanted)
        .map_or(0, |time| time.duration_ms)
}

#[test]
fn the_facts_keep_their_own_time_without_the_steps_inside_them() {
    let mut times = vec![
        step(PersistStep::Facts, 600),
        step(PersistStep::References, 40),
        step(PersistStep::ReferenceIndexes, 430),
        step(PersistStep::Fingerprints, 45),
        step(PersistStep::Commit, 80),
    ];
    own_facts(&mut times);
    assert_eq!(duration_of(&times, PersistStep::Facts), 85);
    assert_eq!(duration_of(&times, PersistStep::References), 40);
    let sum: u64 = times.iter().map(|time| time.duration_ms).sum();
    assert_eq!(sum, 680);
}

#[test]
fn a_write_without_nested_steps_keeps_the_time_of_the_facts() {
    let mut times = vec![step(PersistStep::Facts, 7)];
    own_facts(&mut times);
    assert_eq!(duration_of(&times, PersistStep::Facts), 7);
}
