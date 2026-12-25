//! Which symbols of a comparison carry a new layer violation or a new cycle (ADR 0291).
//!
//! The dependency map says which pairs of layers are new; a symbol carries one if it refers from
//! the first layer of a pair into the second one. Only the listed symbols of the newest target
//! are asked about (the cost follows the size of the change, not of the project). They are read
//! once for the newest target, the pairs and the listed symbols: a review reads the comparison
//! page by page, and they do not change between the pages. A symbol that only an older target
//! snapshot holds has another id there and is not found, so it is not named (the level may be too
//! low, never too high).

use std::collections::HashSet;
use std::sync::{Arc, PoisonError};

use codeskimr_domain::{Comparison, LayerName, SnapshotId, SymbolId};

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
    candidates: Vec<SymbolId>,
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

/// The listed symbols of the newest target that a level of attention is judged for, each once and
/// in order, so that the same comparison asks the same question on every page.
pub(super) fn candidates(comparison: &Comparison) -> Vec<SymbolId> {
    let added = comparison.added.iter().map(|fact| fact.id);
    let changed = comparison.changed.iter().map(|matched| matched.target.id);
    let moved = comparison.moved.iter().map(|matched| matched.target.id);
    let mut ids: Vec<SymbolId> = added.chain(changed).chain(moved).collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

impl ScanComparer {
    /// Which of the `candidates` in `snapshot` carry a new layer dependency of `layers`, read
    /// again only for another snapshot, other pairs or other candidates. Without a new pair or a
    /// candidate nothing is read.
    pub(super) fn breakers_in(
        &self,
        snapshot: SnapshotId,
        layers: &LayerChanges,
        candidates: Vec<SymbolId>,
    ) -> Result<BreakingSymbols, CodedError> {
        let pairs = new_pairs(layers);
        if pairs.is_empty() || candidates.is_empty() {
            return Ok(BreakingSymbols::default());
        }
        let mut cache = self
            .breakers_cache
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(held) = cache.as_ref().filter(|held| {
            held.snapshot == snapshot && held.pairs == pairs && held.candidates == candidates
        }) {
            return Ok(held.symbols.clone());
        }
        let found = self
            .ports
            .index
            .layer_breakers(snapshot, &pairs, &candidates)?;
        let symbols: BreakingSymbols = Arc::new(found.into_iter().collect());
        *cache = Some(BreakersCache {
            snapshot,
            pairs,
            candidates,
            symbols: symbols.clone(),
        });
        Ok(symbols)
    }
}
