//! Which symbols of a comparison no test reaches (ADR 0291).
//!
//! The reach is counted per snapshot and read once for the newest target: a review reads the
//! comparison page by page, and the reach does not change between the pages. A symbol that only an
//! older target snapshot holds has another id there and is not found, so it is not called untested
//! (the level may be too low, never too high).

use std::collections::HashSet;
use std::sync::{Arc, PoisonError};

use codeskimr_domain::{SnapshotId, SymbolId};

use super::ScanComparer;
use crate::error::CodedError;

/// The symbols no test reaches; `None` if the reach of the snapshot is not known.
pub(super) type UnreachedSymbols = Option<Arc<HashSet<SymbolId>>>;

/// The unreached symbols of one snapshot.
pub(super) struct UnreachedCache {
    snapshot: SnapshotId,
    symbols: UnreachedSymbols,
}

impl ScanComparer {
    /// The symbols no test reaches in `snapshot`, read again only for another snapshot.
    pub(super) fn unreached_in(
        &self,
        snapshot: SnapshotId,
    ) -> Result<UnreachedSymbols, CodedError> {
        let mut cache = self
            .unreached_cache
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(held) = cache.as_ref().filter(|held| held.snapshot == snapshot) {
            return Ok(held.symbols.clone());
        }
        let symbols = self.ports.reach.unreached(snapshot)?.map(Arc::new);
        *cache = Some(UnreachedCache {
            snapshot,
            symbols: symbols.clone(),
        });
        Ok(symbols)
    }
}
