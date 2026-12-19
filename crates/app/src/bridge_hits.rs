//! The bridge links the usages screen lists apart from the usages of the scan (ADR 0126): the
//! symbol at the other end of a rule, and for a sub project also the ones that lie in another
//! sub project of the same main project (ADR 0256, mock 109 C).

use codeskimr_application::bridge_main_view::CrossNeighbour;
use codeskimr_application::bridge_uses::BridgeNeighbour;
use codeskimr_application::config::BridgeKind;
use codeskimr_application::root_lookup::Layering;
use codeskimr_screens::place::{Place, place};
use serde::Serialize;

/// The sub project a bridge link reaches into.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HitProject {
    /// Id of the sub project.
    pub id: u64,
    /// Its name.
    pub name: String,
}

/// A symbol at the other end of a bridge rule: no line, no confidence, only the rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BridgeHit {
    /// Name of the rule that links the two.
    pub rule: String,
    /// What the contract is made of.
    pub kind: BridgeKind,
    /// The contract in words.
    pub contract: String,
    /// File of the symbol at the other end.
    pub path: String,
    /// The symbol at the other end.
    pub other: Place,
    /// The other sub project the symbol lies in; absent for a link inside the project.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project: Option<HitProject>,
}

/// The bridge links of one direction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BridgeWalk {
    /// Number of links found, also those that were cut.
    pub total: usize,
    /// The links, in the order of the rules.
    pub hits: Vec<BridgeHit>,
}

/// A link inside the project.
pub(crate) fn bridge_hit(project: &Layering, found: BridgeNeighbour) -> BridgeHit {
    BridgeHit {
        rule: found.rule,
        kind: found.kind,
        contract: found.contract,
        path: found.path.to_string(),
        other: place(project, &found.symbol),
        project: None,
    }
}

/// A link into another sub project: its layer is not known here, the layers are the ones of the
/// sub project it lies in.
pub(crate) fn cross_hit(found: &CrossNeighbour) -> BridgeHit {
    BridgeHit {
        rule: found.rule.clone(),
        kind: found.kind,
        contract: found.contract.clone(),
        path: found.path.to_string(),
        other: Place {
            id: found.symbol.id.get(),
            qualified_name: found.symbol.qualified_name.to_string(),
            kind: found.symbol.kind.label(),
            layer: None,
        },
        project: Some(HitProject {
            id: found.project.get(),
            name: found.project_name.clone(),
        }),
    }
}
