//! Finding the similar pairs in a set of fingerprinted bodies.
//!
//! The duplicate check of `check_conventions` and `find_similar_code` share this measure with
//! [`Fingerprints::similarity`] (blueprint 10.4: one implementation). The pairs come from an
//! inverted index of the hashes, so bodies that share no hash are never compared. A hash that
//! more bodies share than `max_owners` (getters, constructors, boilerplate) does not make bodies
//! candidates: it would cost the square of its owners and says little about a copy. The
//! similarity of a candidate pair is still computed from all hashes, repeats counted (ADR 0168),
//! so it equals [`Fingerprints::similarity`]. The counts of a body are made once, not per pair.

use std::collections::HashMap;

use crate::consts::{COMPACT_GROWTH, COMPACT_PAIRS_FROM, PERCENT_BASE};
use crate::fingerprint::{Fingerprints, overlap_of, ratio};

/// Two bodies whose similarity reached the minimum.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SimilarPair {
    /// Index of the earlier body in the input.
    pub first: usize,
    /// Index of the later body in the input.
    pub second: usize,
    /// Jaccard similarity with repeats counted, the same value as [`Fingerprints::similarity`] gives.
    pub similarity: f64,
    /// The similarity in whole percent, rounded down.
    pub percent: u32,
}

/// All pairs of `bodies` with a similarity of at least `minimum_percent`, ordered by
/// `first`, then `second`. Bodies without fingerprints are never part of a pair. Two bodies are
/// only compared if they share a hash that no more than `max_owners` bodies have.
#[must_use]
pub fn similar_pairs(
    bodies: &[&Fingerprints],
    minimum_percent: u32,
    max_owners: usize,
) -> Vec<SimilarPair> {
    let counts: Vec<_> = bodies.iter().map(|body| body.counts()).collect();
    let mut owners: HashMap<u64, Vec<usize>> = HashMap::new();
    for (index, held) in counts.iter().enumerate() {
        for (hash, _) in held {
            owners.entry(*hash).or_default().push(index);
        }
    }
    let candidates = candidate_pairs(&owners, max_owners, COMPACT_PAIRS_FROM);
    let pairs: Vec<SimilarPair> = candidates
        .into_iter()
        .filter_map(|(first, second)| {
            let (common, total) = overlap_of(
                (counts.get(first)?, bodies.get(first)?.entries().len()),
                (counts.get(second)?, bodies.get(second)?.entries().len()),
            );
            Some(SimilarPair {
                first,
                second,
                similarity: ratio(common, total),
                percent: whole_percent(common, total),
            })
        })
        .filter(|pair| pair.percent >= minimum_percent)
        .collect();
    pairs
}

/// The pairs of bodies that share a hash that no more than `max_owners` bodies have, each once,
/// ordered. A pair that shares many hashes is pushed once per hash, so the list is sorted and
/// deduplicated whenever it has grown to twice its size after the last cleaning (and at least
/// `compact_from`): its memory stays bounded by the distinct pairs, not by the shared hashes.
fn candidate_pairs(
    owners: &HashMap<u64, Vec<usize>>,
    max_owners: usize,
    compact_from: usize,
) -> Vec<(usize, usize)> {
    let mut candidates: Vec<(usize, usize)> = Vec::new();
    let mut compact_at = compact_from;
    for indexes in owners.values().filter(|owners| owners.len() <= max_owners) {
        for (at, first) in indexes.iter().enumerate() {
            for second in indexes.iter().skip(at + 1) {
                candidates.push((*first, *second));
            }
        }
        if candidates.len() >= compact_at {
            candidates.sort_unstable();
            candidates.dedup();
            compact_at = compact_from.max(candidates.len().saturating_mul(COMPACT_GROWTH));
        }
    }
    candidates.sort_unstable();
    candidates.dedup();
    candidates
}

/// The share `common` of `total` in whole percent, rounded down; 0 if `total` is 0.
fn whole_percent(common: usize, total: usize) -> u32 {
    let percent = common.saturating_mul(PERCENT_BASE).checked_div(total);
    percent.map_or(0, |value| u32::try_from(value).unwrap_or(u32::MAX))
}

/// The similarity of two bodies in whole percent, rounded down: the value that `similar_pairs`
/// gives for the pair and that `CHK-102` reports.
#[must_use]
pub fn similarity_percent(first: &Fingerprints, second: &Fingerprints) -> u32 {
    let (common, total) = first.overlap(second);
    whole_percent(common, total)
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeSet, HashMap};

    use super::candidate_pairs;

    /// Cleaning the list on the way gives the same pairs as one cleaning at the end.
    #[test]
    fn cleaning_the_candidates_on_the_way_changes_nothing() {
        let owners: HashMap<u64, Vec<usize>> = (0..40_u64)
            .map(|hash| {
                let extra = 8 + usize::try_from(hash % 5).unwrap_or(0);
                (hash, (0..8).chain(std::iter::once(extra)).collect())
            })
            .collect();
        let expected: BTreeSet<(usize, usize)> = candidate_pairs(&owners, 50, usize::MAX)
            .into_iter()
            .collect();
        for compact_from in [1, 2, 7, 100] {
            let found = candidate_pairs(&owners, 50, compact_from);
            assert_eq!(found.iter().copied().collect::<BTreeSet<_>>(), expected);
            assert_eq!(found.len(), expected.len(), "no pair twice: {compact_from}");
        }
    }
}
