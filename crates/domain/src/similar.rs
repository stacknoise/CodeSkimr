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

use crate::consts::PERCENT_BASE;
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
    let mut candidates: Vec<(usize, usize)> = Vec::new();
    for indexes in owners.values().filter(|owners| owners.len() <= max_owners) {
        for (at, first) in indexes.iter().enumerate() {
            for second in indexes.iter().skip(at + 1) {
                candidates.push((*first, *second));
            }
        }
    }
    // Sorted and deduplicated: cheaper than a set, and it is the order of the result.
    candidates.sort_unstable();
    candidates.dedup();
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
