//! The symbols of a snapshot that the bridge rules ask about (adapter: `codeskimr_storage`).

use codeskimr_domain::{SnapshotId, SymbolId};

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
