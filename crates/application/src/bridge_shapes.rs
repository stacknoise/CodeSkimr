//! The shapes of a report of bridge rules, shared by the report of a project and the report of a
//! main project (ADR 0126, ADR 0256).

use codeskimr_domain::{SnapshotId, SymbolId};
use serde::Serialize;

use crate::config::{BridgeKind, BridgeRule, BridgeSide};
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
pub struct RuleReport<L = LinkReport> {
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
    pub sample: Vec<L>,
    /// The sub projects the rule names that have no scan yet, so nothing of them is linked (the
    /// bridges of a main project, ADR 0256); left out otherwise.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub waiting: Vec<String>,
}

/// The symbol `id` of `snapshot` as one end of a link, `None` if the snapshot does not hold it.
///
/// # Errors
/// A coded failure of the `STO` group.
pub fn linked_symbol(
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

/// The report of `rule` with its `links`, its `code`, the `waiting` sub projects and a `sample`.
#[must_use]
pub fn rule_report<L>(
    rule: &BridgeRule,
    (links, code): (u64, Option<&'static str>),
    (waiting, sample): (Vec<String>, Vec<L>),
) -> RuleReport<L> {
    RuleReport {
        name: rule.name.clone(),
        kind: rule.kind,
        contract: rule.contract.clone(),
        reason: rule.reason.clone(),
        provider: rule.provider.clone(),
        consumer: rule.consumer.clone(),
        links,
        code,
        waiting,
        sample,
    }
}
