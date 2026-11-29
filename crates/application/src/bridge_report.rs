//! What the bridge rules of a project link, as a report for the doors (ADR 0126): every rule with
//! the number of its links, whether it was too wide, and a few links as a sample.

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{SnapshotId, SymbolId};
use serde::Serialize;

use crate::bridges::{BridgeLink, BridgeView, RuleOutcome};
use crate::config::{BridgeKind, BridgeRule, BridgeSide, Bridges};
use crate::consts::BRIDGE_SAMPLE_LINKS;
use crate::error::CodedError;
use crate::ports::{CodeIndex, SymbolKey};

/// A symbol at one end of a link.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LinkedSymbol {
    /// The symbol.
    pub id: u64,
    /// Its qualified name.
    pub qualified_name: String,
    /// Its kind.
    pub kind: &'static str,
    /// The relative path of its file.
    pub path: String,
}

/// One link: the consumer `from` uses the provider `to`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LinkReport {
    /// The consumer.
    pub from: LinkedSymbol,
    /// The provider.
    pub to: LinkedSymbol,
}

/// One rule with what it linked in the snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RuleReport {
    /// Name of the rule.
    pub name: String,
    /// What the contract is made of.
    pub kind: BridgeKind,
    /// The contract in words.
    pub contract: String,
    /// Why the rule exists, if it says.
    pub reason: Option<String>,
    /// The symbols that offer the contract.
    pub provider: BridgeSide,
    /// The symbols that use it.
    pub consumer: BridgeSide,
    /// How many links the rule made; for a rule that was too wide, how many it would have made.
    pub links: u64,
    /// The code `CFG-107` for a rule that was too wide and so linked nothing.
    pub code: Option<&'static str>,
    /// The first links, at most `BRIDGE_SAMPLE_LINKS`.
    pub sample: Vec<LinkReport>,
}

/// The rules of a project with their links in one snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BridgeReport {
    /// The most links one rule may make.
    pub max_links: u32,
    /// The rules, in the order of the project file.
    pub rules: Vec<RuleReport>,
}

fn symbol(
    index: &dyn CodeIndex,
    snapshot: SnapshotId,
    id: SymbolId,
) -> Result<Option<LinkedSymbol>, CodedError> {
    Ok(index
        .symbol(snapshot, &SymbolKey::Id(id))?
        .map(|found| LinkedSymbol {
            id: found.symbol.id.get(),
            qualified_name: found.symbol.qualified_name.as_str().to_owned(),
            kind: found.symbol.kind.label(),
            path: found.path.as_str().to_owned(),
        }))
}

fn sample(
    index: &dyn CodeIndex,
    snapshot: SnapshotId,
    links: &[BridgeLink],
) -> Result<Vec<LinkReport>, CodedError> {
    let mut found = Vec::new();
    for link in links.iter().take(BRIDGE_SAMPLE_LINKS) {
        if let (Some(from), Some(to)) = (
            symbol(index, snapshot, link.from)?,
            symbol(index, snapshot, link.to)?,
        ) {
            found.push(LinkReport { from, to });
        }
    }
    Ok(found)
}

fn rule_report(
    rule: &BridgeRule,
    (links, code, sample): (u64, Option<&'static str>, Vec<LinkReport>),
) -> RuleReport {
    RuleReport {
        name: rule.name.clone(),
        kind: rule.kind,
        contract: rule.contract.clone(),
        reason: rule.reason.clone(),
        provider: rule.provider.clone(),
        consumer: rule.consumer.clone(),
        links,
        code,
        sample,
    }
}

/// The report of rules that no scan has linked yet: every rule with no link.
#[must_use]
pub fn rules_report(bridges: &Bridges) -> BridgeReport {
    BridgeReport {
        max_links: bridges.max_links,
        rules: bridges
            .rule
            .iter()
            .map(|rule| rule_report(rule, (0, None, Vec::new())))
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
        let counted = match outcome {
            RuleOutcome::Linked(links) => {
                (links.len() as u64, None, sample(index, snapshot, links)?)
            }
            RuleOutcome::TooWide { links, .. } => {
                (*links, outcome.code().map(ErrorCode::id), Vec::new())
            }
        };
        rules.push(rule_report(rule, counted));
    }
    Ok(BridgeReport {
        max_links: view.bridges.max_links,
        rules,
    })
}
