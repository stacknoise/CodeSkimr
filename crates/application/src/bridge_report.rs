//! What the bridge rules of a project link, as a report for the doors (ADR 0126): every rule with
//! the number of its links, whether it was too wide, and a few links as a sample.

use codeskimr_codes::ErrorCode;
use codeskimr_domain::SnapshotId;
use serde::Serialize;

use crate::bridge_shapes::{LinkReport, linked_symbol, rule_report};
pub use crate::bridge_shapes::{LinkedSymbol, RuleReport};
use crate::bridges::{BridgeLink, BridgeView, RuleOutcome};
use crate::config::Bridges;
use crate::consts::BRIDGE_SAMPLE_LINKS;
use crate::error::CodedError;
use crate::ports::CodeIndex;

/// The rules of a project with their links in one snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BridgeReport {
    /// The most links one rule may make.
    pub max_links: u32,
    /// The rules, in the order of the project file.
    pub rules: Vec<RuleReport>,
}

fn sample(
    index: &dyn CodeIndex,
    snapshot: SnapshotId,
    links: &[BridgeLink],
) -> Result<Vec<LinkReport>, CodedError> {
    let mut found = Vec::new();
    for link in links.iter().take(BRIDGE_SAMPLE_LINKS) {
        if let (Some(from), Some(to)) = (
            linked_symbol(index, snapshot, link.from)?,
            linked_symbol(index, snapshot, link.to)?,
        ) {
            found.push(LinkReport { from, to });
        }
    }
    Ok(found)
}

/// The report of rules that no scan has linked yet: every rule with no link.
#[must_use]
pub fn rules_report(bridges: &Bridges) -> BridgeReport {
    BridgeReport {
        max_links: bridges.max_links,
        rules: bridges
            .rule
            .iter()
            .map(|rule| rule_report(rule, (0, None), (Vec::new(), Vec::new())))
            .collect(),
    }
}

/// The report of `view` in `snapshot`; the symbols of the sample are read from `index`.
///
/// # Errors
/// A coded failure of the `STO` group.
pub fn bridge_report(
    view: &BridgeView,
    index: &dyn CodeIndex,
    snapshot: SnapshotId,
) -> Result<BridgeReport, CodedError> {
    let mut rules = Vec::new();
    for (rule, outcome) in view.bridges.rule.iter().zip(view.outcomes.iter()) {
        let (counted, shown) = match outcome {
            RuleOutcome::Linked(links) => {
                ((links.len() as u64, None), sample(index, snapshot, links)?)
            }
            RuleOutcome::TooWide { links, .. } => {
                ((*links, outcome.code().map(ErrorCode::id)), Vec::new())
            }
        };
        rules.push(rule_report(rule, counted, (Vec::new(), shown)));
    }
    Ok(BridgeReport {
        max_links: view.bridges.max_links,
        rules,
    })
}
