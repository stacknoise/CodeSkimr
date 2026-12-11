//! Finds a symbol of a snapshot by its qualified name, with the line where it starts. A screen that
//! shows symbols of an older scan uses it to open the same symbol in the newest one, because symbol
//! ids differ between scans.

use codeskimr_codes::Coded;
use codeskimr_domain::{QualifiedName, SnapshotId, SymbolId, SymbolKind};

use crate::ports::{CodeIndex, SymbolKey};

/// A symbol found by name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Located {
    /// The symbol.
    pub id: SymbolId,
    /// Its kind.
    pub kind: SymbolKind,
    /// The line where it starts, counted from 0.
    pub line: u32,
}

/// Looks one name up in the snapshot. A name that no symbol carries or a failed read gives `None`.
#[must_use]
pub fn locate(index: &dyn CodeIndex, snapshot: SnapshotId, name: &str) -> Option<Located> {
    let key = SymbolKey::Qualified(QualifiedName::new(name).ok()?);
    let found = index
        .symbol(snapshot, &key)
        .inspect_err(|error| tracing::warn!(code = error.code().id()))
        .ok()
        .flatten()?
        .symbol;
    Some(Located {
        id: found.id,
        kind: found.kind,
        line: found.span.start().line,
    })
}
