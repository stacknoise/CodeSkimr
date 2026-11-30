//! The answer that the screen, the command and the tool give: every rule with its violations,
//! judged against the held state (ADR 0104).

use codeskimr_domain::{Layer, SnapshotId};

use super::baseline::{Baseline, BaselineEntry};
use super::evaluate::{Coverage, evaluate_covered};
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
    /// How much the rules looked at and how much they left out.
    pub coverage: Coverage,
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
/// there is one.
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
    let evaluated = evaluate_covered(rules, layers, references, snapshot)?;
    let (possible, coverage) = (evaluated.possible, evaluated.coverage);
    Ok(match baseline {
        Some(held) => {
            let judged = held.judge(evaluated.outcomes);
            RulesReport {
                held_on: Some(held.held_on.clone()),
                outcomes: judged.outcomes,
                resolved: judged.resolved,
                possible,
                coverage,
            }
        }
        None => RulesReport {
            held_on: None,
            outcomes: evaluated.outcomes,
            resolved: Vec::new(),
            possible,
            coverage,
        },
    })
}
