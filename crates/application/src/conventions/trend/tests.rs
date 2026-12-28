use std::sync::Mutex;

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Position, ProjectId, QualifiedName, RelativePath, Span};

use super::*;
use crate::conventions::{Detail, Finding, Location, RuleSeverities};
use crate::drift::tests::{project, snapshot};

fn finding(code: ErrorCode) -> Finding {
    let at = Position { line: 0, column: 0 };
    Finding {
        code,
        location: Location {
            path: RelativePath::new("a.rs").unwrap(),
            span: Span::new(at, at).unwrap(),
            symbol: QualifiedName::new("a.f").unwrap(),
        },
        detail: Detail::Over { value: 2, limit: 1 },
    }
}

fn report(new: &[ErrorCode], held: usize) -> CheckReport {
    CheckReport {
        files_checked: 1,
        findings: new.iter().copied().map(finding).collect(),
        known: vec![finding(ErrorCode::FunctionTooLong); held],
        baseline_entries: held,
        unchecked: Vec::new(),
        unmatched: Vec::new(),
        not_checked: Vec::new(),
        not_checked_languages: Vec::new(),
        severities: RuleSeverities::new(&[ErrorCode::TooManyParameters.id().to_owned()], &[]),
    }
}

#[test]
fn new_and_held_findings_are_counted_apart_and_the_new_ones_by_severity() {
    let figures = ConventionFigures::of(&report(
        &[
            ErrorCode::FunctionTooLong,
            ErrorCode::FunctionTooLong,
            ErrorCode::TooManyParameters,
        ],
        4,
    ));
    assert_eq!(
        (figures.new, figures.held, figures.errors, figures.warnings),
        (3, 4, 2, 1)
    );
}

#[test]
fn a_clean_check_is_a_zero() {
    let figures = ConventionFigures::of(&report(&[], 0));
    assert_eq!((figures.new, figures.held), (0, 0));
}

struct Source(Option<ConventionFigures>);

impl ConventionSource for Source {
    fn figures(
        &self,
        _: &Project,
        _: &CancelToken,
    ) -> Result<Option<ConventionFigures>, CodedError> {
        Ok(self.0.clone())
    }
}

#[derive(Default)]
struct Store(Mutex<Vec<ConventionFigures>>);

impl ConventionStore for Store {
    fn record_conventions(
        &self,
        _: SnapshotId,
        figures: &ConventionFigures,
    ) -> Result<(), CodedError> {
        self.0.lock().unwrap().push(figures.clone());
        Ok(())
    }

    fn has_figures(&self, _: SnapshotId) -> Result<bool, CodedError> {
        Ok(!self.0.lock().unwrap().is_empty())
    }
}

fn run(found: Option<ConventionFigures>, unchanged: bool) -> usize {
    run_with(&Arc::new(Store::default()), found, unchanged)
}

fn run_with(store: &Arc<Store>, found: Option<ConventionFigures>, unchanged: bool) -> usize {
    ConventionStep::new(Arc::new(Source(found)), store.clone())
        .run(&project(), &snapshot(), unchanged, &CancelToken::new())
        .unwrap();
    store.0.lock().unwrap().len()
}

#[test]
fn a_scan_that_changed_something_stores_the_figures_and_one_that_did_not_keeps_the_copy() {
    let figures = ConventionFigures::of(&report(&[], 1));
    assert_eq!(run(Some(figures.clone()), false), 1);
    let store = Arc::new(Store::default());
    run_with(&store, Some(figures.clone()), false);
    assert_eq!(run_with(&store, Some(figures), true), 1);
}

#[test]
fn a_scan_that_changed_nothing_checks_again_if_no_check_stored_figures_yet() {
    let figures = ConventionFigures::of(&report(&[], 1));
    assert_eq!(run(Some(figures), true), 1);
}

#[test]
fn a_project_that_is_not_checked_stores_nothing() {
    assert_eq!(run(None, false), 0);
}

/// A store of check data that counts the calls of the sweep.
#[derive(Default)]
struct Swept(Mutex<Vec<String>>);

impl CheckDataStore for Swept {
    fn load_check_data(
        &self,
        _: ProjectId,
        _: &str,
        _: &[crate::conventions::HashedFile],
    ) -> Result<
        std::collections::HashMap<RelativePath, crate::conventions::FileCheckData>,
        CodedError,
    > {
        Ok(std::collections::HashMap::new())
    }

    fn save_check_data(
        &self,
        _: ProjectId,
        _: &str,
        _: &[crate::conventions::DataRow],
    ) -> Result<(), CodedError> {
        Ok(())
    }

    fn sweep_check_data(&self, _: ProjectId, key: &str) -> Result<u64, CodedError> {
        self.0.lock().unwrap().push(key.to_owned());
        Ok(0)
    }
}

#[test]
fn the_step_deletes_the_unused_check_data_after_the_check_and_not_when_nothing_changed() {
    let swept = Arc::new(Swept::default());
    let store = Arc::new(Store::default());
    let figures = ConventionFigures::of(&report(&[], 0));
    let step = ConventionStep::new(Arc::new(Source(Some(figures))), store)
        .with_sweep(swept.clone(), "key one".to_owned());
    step.run(&project(), &snapshot(), false, &CancelToken::new())
        .unwrap();
    step.run(&project(), &snapshot(), true, &CancelToken::new())
        .unwrap();
    assert_eq!(*swept.0.lock().unwrap(), ["key one"]);
}
