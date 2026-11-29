//! The symbols of a snapshot that the bridge rules ask about (adapter: `codeskimr_storage`).

use std::sync::Arc;

use codeskimr_domain::{Project, SnapshotId, SymbolId};

use crate::bridges::RuleOutcome;
use crate::config::Bridges;
use crate::error::CodedError;

/// One symbol with the facts a bridge rule matches on (ADR 0126).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredSymbol {
    /// The symbol.
    pub id: SymbolId,
    /// The language of its file, as the language pack names it.
    pub language: String,
    /// The relative path of its file.
    pub path: String,
    /// Its qualified name.
    pub qualified_name: String,
}

/// Reads the symbols of a snapshot for the bridge pass.
pub trait BridgeSymbols: Send + Sync {
    /// Every symbol of the snapshot, in no particular order. A snapshot that is not stored has no
    /// symbols.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn bridge_symbols(&self, snapshot: SnapshotId) -> Result<Vec<StoredSymbol>, CodedError>;
}

/// The bridge rules of a project and what they link in one snapshot.
#[derive(Debug, Clone)]
pub struct BridgeView {
    /// The rules, as the project file declares them.
    pub bridges: Bridges,
    /// What each rule linked, in the order of the rules.
    pub outcomes: Arc<Vec<RuleOutcome>>,
}

/// The bridges of a project for one snapshot, worked out when asked for (ADR 0126, point 3).
pub trait BridgeLinks: Send + Sync {
    /// The rules of `project` with their links in `snapshot`. A project without rules, or one that
    /// has no project file (a Git project), has an empty view.
    ///
    /// # Errors
    /// `CFG-101` / `CFG-102` if the project file cannot be read or holds an invalid value, or a
    /// coded failure of the `STO` group.
    fn view(&self, project: &Project, snapshot: SnapshotId) -> Result<BridgeView, CodedError>;
}
