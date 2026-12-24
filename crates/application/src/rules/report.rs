//! The answer that the screen, the command and the tool give: every rule with its violations,
//! judged against the held state (ADR 0104).

use std::collections::BTreeSet;

use codeskimr_domain::{Layer, RootLookup, SnapshotId};

use super::baseline::{Baseline, BaselineEntry};
use super::evaluate::{Coverage, RuleCoverage, evaluate, evaluate_covered};
use super::model::Outcome;
use crate::config::Rules;
use crate::error::CodedError;
use crate::name_migration::NameMigration;
use crate::ports::ReferencePlaces;

/// What the rules of a project say about the newest scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RulesReport {
    /// The day the state was held, `None` if it never was.
    pub held_on: Option<String>,
    /// Every rule, with its violations marked old or new.
    pub outcomes: Vec<Outcome>,
    /// Held violations that are gone.
    pub resolved: Vec<BaselineEntry>,
    /// The rules over the references they left out as uncertain: what would break if the
    /// resolver were sure (ADR 0140). Never held, never part of the exit code.
    pub possible: Vec<Outcome>,
    /// How much the rules looked at and how much they left out; `None` if the answer was made
    /// without the second pass (`report`).
    pub coverage: Option<Coverage>,
    /// The same for each rule (ADR 0184); empty without the second pass.
    pub by_rule: Vec<RuleCoverage>,
}

impl RulesReport {
    /// How many violations are old burdens.
    #[must_use]
    pub fn old_burdens(&self) -> usize {
        self.outcomes
            .iter()
            .map(|outcome| outcome.violations.len() - outcome.new_violations())
            .sum()
    }

    /// How many violations are not held: the number that fails the CI.
    #[must_use]
    pub fn new_violations(&self) -> usize {
        self.outcomes.iter().map(Outcome::new_violations).sum()
    }

    /// Keeps only the violations that have a place in one of the `files`, so that the totals follow
    /// the cut. The held violations that are gone (`resolved`) have no places and stay as they are.
    pub fn retain_files(&mut self, files: &BTreeSet<String>) {
        for outcome in &mut self.outcomes {
            outcome.violations.retain(|violation| {
                violation
                    .places
                    .iter()
                    .any(|place| files.contains(place.path.as_str()))
            });
        }
    }
}

/// The report of [`report`], cut to the violations in `files` if there are any, together with the
/// lookup of the root symbols that the layers need.
///
/// # Errors
/// A coded failure of the `STO` group.
pub fn report_cut(
    (rules, layers, baseline): (&Rules, &[Layer], Option<&Baseline>),
    references: &dyn ReferencePlaces,
    snapshot: SnapshotId,
    files: Option<&BTreeSet<String>>,
) -> Result<(RulesReport, RootLookup), CodedError> {
    let mut answer = report(rules, layers, baseline, references, snapshot)?;
    if let Some(files) = files {
        answer.retain_files(files);
    }
    Ok((answer, root_of(layers, references, snapshot)?))
}

/// The lookup of the root symbols, read only if a layer lists `(root)` (ADR 0201).
///
/// # Errors
/// A coded failure of the `STO` group.
pub fn root_of(
    layers: &[Layer],
    references: &dyn ReferencePlaces,
    snapshot: SnapshotId,
) -> Result<RootLookup, CodedError> {
    if layers.iter().any(Layer::lists_root) {
        Ok(references.namespaces(snapshot)?.root_lookup())
    } else {
        Ok(RootLookup::default())
    }
}

/// Evaluates the `layers` and `rules` over `snapshot` and judges the result against `baseline`, if
/// there is one. It looks at the certain references only: `possible` is empty and `coverage` is
/// `None`, so the answer costs one pass (the screen Rules).
///
/// # Errors
/// A coded failure of the `STO` group.
pub fn report(
    rules: &Rules,
    layers: &[Layer],
    baseline: Option<&Baseline>,
    references: &dyn ReferencePlaces,
    snapshot: SnapshotId,
) -> Result<RulesReport, CodedError> {
    let outcomes = evaluate(rules, layers, references, snapshot)?;
    let carried = carried_over(baseline, references, snapshot)?;
    Ok(judged(
        outcomes,
        carried.as_ref().or(baseline),
        Covered::default(),
    ))
}

/// `report` and the coverage: a second pass over the references the resolver is not sure about
/// (ADR 0140), for the command and the tool.
///
/// # Errors
/// A coded failure of the `STO` group.
pub fn report_covered(
    rules: &Rules,
    layers: &[Layer],
    baseline: Option<&Baseline>,
    references: &dyn ReferencePlaces,
    snapshot: SnapshotId,
) -> Result<RulesReport, CodedError> {
    let evaluated = evaluate_covered(rules, layers, references, snapshot)?;
    let carried = carried_over(baseline, references, snapshot)?;
    let baseline = carried.as_ref().or(baseline);
    let covered = Covered {
        possible: evaluated.possible,
        coverage: Some(evaluated.coverage),
        by_rule: evaluated.by_rule,
    };
    Ok(judged(evaluated.outcomes, baseline, covered))
}

/// What the second pass adds to an answer.
#[derive(Default)]
struct Covered {
    possible: Vec<Outcome>,
    coverage: Option<Coverage>,
    by_rule: Vec<RuleCoverage>,
}

fn judged(outcomes: Vec<Outcome>, baseline: Option<&Baseline>, covered: Covered) -> RulesReport {
    let Covered {
        possible,
        coverage,
        by_rule,
    } = covered;
    match baseline {
        Some(held) => {
            let judged = held.judge(outcomes);
            RulesReport {
                held_on: Some(held.held_on.clone()),
                outcomes: judged.outcomes,
                resolved: judged.resolved,
                possible,
                coverage,
                by_rule,
            }
        }
        None => RulesReport {
            held_on: None,
            outcomes,
            resolved: Vec::new(),
            possible,
            coverage,
            by_rule,
        },
    }
}

/// The held state with its names carried over to the packages of the snapshot (ADR 0287), if the
/// snapshot names symbols after packages and there is a held state.
fn carried_over(
    baseline: Option<&Baseline>,
    references: &dyn ReferencePlaces,
    snapshot: SnapshotId,
) -> Result<Option<Baseline>, CodedError> {
    let Some(held) = baseline else {
        return Ok(None);
    };
    let rules = references.naming_rules(snapshot)?;
    Ok(rules
        .as_deref()
        .and_then(NameMigration::for_rules)
        .map(|names| held.migrated(&names)))
}
