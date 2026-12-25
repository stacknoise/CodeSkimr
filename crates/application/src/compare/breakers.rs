//! Which symbols of a comparison carry a new layer violation or a new cycle (ADR 0291).
//!
//! The dependency map says which pairs of layers are new; a symbol carries one if it refers from
//! the first layer of a pair into the second one. The symbols are read once for the newest target
//! and the pairs: a review reads the comparison page by page, and they do not change between the
//! pages. A symbol that only an older target snapshot holds has another id there and is not found,
//! so it is not named (the level may be too low, never too high).

use std::collections::HashSet;
use std::sync::{Arc, PoisonError};

use codeskimr_domain::{LayerName, SnapshotId, SymbolId};

use super::ScanComparer;
use super::report::LayerChanges;
use crate::error::CodedError;

/// The symbols that carry a new layer dependency.
pub(super) type BreakingSymbols = Arc<HashSet<SymbolId>>;

/// A pair of layers: the depending one and the one it depends on.
type Pair = (LayerName, LayerName);

/// The breaking symbols of one snapshot for the pairs they were read for.
pub(super) struct BreakersCache {
    snapshot: SnapshotId,
    pairs: Vec<Pair>,
    symbols: BreakingSymbols,
}

/// The new violating and cyclic pairs of layers, each once.
fn new_pairs(layers: &LayerChanges) -> Vec<Pair> {
    let mut pairs: Vec<Pair> = Vec::new();
    for change in layers.new_violations.iter().chain(&layers.new_cycles) {
        let pair = (change.from.clone(), change.to.clone());
        if !pairs.contains(&pair) {
            pairs.push(pair);
        }
    }
    pairs
}

impl ScanComparer {
    /// The symbols of `snapshot` that carry a new layer dependency of `layers`, read again only
    /// for another snapshot or other pairs. Without a new pair nothing is read.
    pub(super) fn breakers_in(
        &self,
        snapshot: SnapshotId,
        layers: &LayerChanges,
    ) -> Result<BreakingSymbols, CodedError> {
        let pairs = new_pairs(layers);
        if pairs.is_empty() {
            return Ok(BreakingSymbols::default());
        }
        let mut cache = self
            .breakers_cache
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(held) = cache
            .as_ref()
            .filter(|held| held.snapshot == snapshot && held.pairs == pairs)
        {
            return Ok(held.symbols.clone());
        }
        let found = self.ports.index.layer_breakers(snapshot, &pairs)?;
        let symbols: BreakingSymbols = Arc::new(found.into_iter().collect());
        *cache = Some(BreakersCache {
            snapshot,
            pairs,
            symbols: symbols.clone(),
        });
        Ok(symbols)
    }
}
