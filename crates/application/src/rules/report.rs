//! The answer that the screen, the command and the tool give: every rule with its violations,
//! judged against the held state (ADR 0104).

use codeskimr_domain::{Layer, SnapshotId};

use super::baseline::{Baseline, BaselineEntry};
use super::evaluate::{Coverage, RuleCoverage, evaluate, evaluate_covered};
use super::model::Outcome;
use crate::config::Rules;
use crate::error::CodedError;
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
    Ok(judged(outcomes, baseline, Covered::default()))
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
