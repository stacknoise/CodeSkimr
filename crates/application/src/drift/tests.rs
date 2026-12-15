use std::sync::Mutex;

use codeskimr_domain::{
    FolderPath, ProjectId, ProjectName, ProjectSource, QualifiedName, ScanMode, SnapshotStats,
    Timestamp,
};

use super::*;
use crate::rules::Violation;

fn violation(old: bool) -> Violation {
    Violation {
        from: QualifiedName::new("a.X").unwrap(),
        to: QualifiedName::new("b.Y").unwrap(),
        places: Vec::new(),
        old,
        ring: None,
    }
}

fn outcome(kind: RuleKind, olds: &[bool]) -> Outcome {
    Outcome {
        id: "rule".to_owned(),
        kind,
        violations: olds.iter().map(|old| violation(*old)).collect(),
    }
}

fn report(outcomes: Vec<Outcome>) -> RulesReport {
    RulesReport {
        held_on: None,
        outcomes,
        resolved: Vec::new(),
        possible: Vec::new(),
        coverage: None,
        by_rule: Vec::new(),
    }
}

pub(crate) fn project() -> Project {
    Project {
        id: ProjectId::new(1),
        name: ProjectName::new("app").unwrap(),
        source: ProjectSource::Folder(FolderPath::new("/work").unwrap()),
        layers: Vec::new(),
    }
}

pub(crate) fn snapshot() -> Snapshot {
    let stats = SnapshotStats::default();
    let mut made = Snapshot {
        id: SnapshotId::new(3),
        project: project().id,
        commit: None,
        created: Timestamp(0),
        mode: ScanMode::Incremental,
        stats,
    };
    made.created = Timestamp(made.id.get().cast_signed());
    made
}

#[test]
fn layer_violations_are_counted_apart_for_new_and_old() {
    let figures = DriftFigures::of(
        &report(vec![outcome(RuleKind::Layers, &[false, true, true])]),
        "d".to_owned(),
    );
    assert_eq!(figures.layer_violations_new, Some(1));
    assert_eq!(figures.layer_violations_old, Some(2));
}

#[test]
fn a_rule_that_is_not_there_is_a_gap_and_never_a_zero() {
    let figures = DriftFigures::of(&report(Vec::new()), "d".to_owned());
    assert_eq!(figures.layer_violations_new, None);
    assert_eq!(figures.layer_violations_old, None);
    assert_eq!(figures.module_cycles, None);
}

#[test]
fn a_rule_without_a_violation_is_a_zero() {
    let figures = DriftFigures::of(
        &report(vec![outcome(RuleKind::Cycles, &[])]),
        "d".to_owned(),
    );
    assert_eq!(figures.module_cycles, Some(0));
}

#[test]
fn rings_are_counted_as_cycles_and_other_rules_stay_out() {
    let figures = DriftFigures::of(
        &report(vec![
            outcome(RuleKind::Cycles, &[false, false]),
            outcome(RuleKind::Forbid, &[false]),
        ]),
        "d".to_owned(),
    );
    assert_eq!(figures.module_cycles, Some(2));
    assert_eq!(figures.layer_violations_new, None);
}

struct Source(&'static str, Mutex<u32>);

impl DriftSource for Source {
    fn digest(&self, _: &Project) -> Result<String, CodedError> {
        Ok(self.0.to_owned())
    }

    fn figures(&self, _: &Project, _: SnapshotId) -> Result<DriftFigures, CodedError> {
        *self.1.lock().unwrap() += 1;
        Ok(DriftFigures {
            module_cycles: Some(1),
            rules_digest: Some(self.0.to_owned()),
            ..DriftFigures::default()
        })
    }
}

#[derive(Default)]
struct Store(Mutex<Option<DriftFigures>>, Option<String>);

impl DriftStore for Store {
    fn stored_digest(&self, _: SnapshotId) -> Result<Option<String>, CodedError> {
        Ok(self.1.clone())
    }

    fn record_drift(&self, _: SnapshotId, figures: &DriftFigures) -> Result<(), CodedError> {
        *self.0.lock().unwrap() = Some(figures.clone());
        Ok(())
    }
}

fn run(held: Option<&str>, now: &'static str, unchanged: bool) -> (DriftRun, u32) {
    let source = Arc::new(Source(now, Mutex::new(0)));
    let store = Arc::new(Store(Mutex::default(), held.map(str::to_owned)));
    let step = DriftStep::new(source.clone(), store);
    let done = step.run(&project(), &snapshot(), unchanged).unwrap();
    let counted = *source.1.lock().unwrap();
    (done, counted)
}

#[test]
fn a_scan_that_changed_something_counts() {
    assert_eq!(run(Some("a"), "a", false), (DriftRun::Recorded, 1));
}

#[test]
fn a_scan_that_found_nothing_changed_keeps_the_copied_figures_while_the_rules_stand() {
    assert_eq!(run(Some("a"), "a", true), (DriftRun::Kept, 0));
}

#[test]
fn a_scan_that_found_nothing_changed_counts_again_when_the_rules_changed() {
    assert_eq!(run(Some("a"), "b", true), (DriftRun::Recorded, 1));
    assert_eq!(run(None, "b", true), (DriftRun::Recorded, 1));
}
