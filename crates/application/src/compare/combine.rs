//! The combined target of a comparison of several snapshots (ADR 0278).
//!
//! Every snapshot holds the whole state of the project. The combined target holds every symbol
//! that is in any of the chosen snapshots; where several of them have the same symbol, the one of
//! the newest snapshot wins. The combined state exists only while an answer is computed; no
//! snapshot is changed.

use std::collections::{HashMap, HashSet};

use codeskimr_domain::{MetricFact, SnapshotId, SymbolFact, SymbolId, SymbolIdentity};

use super::impact::TargetSnapshots;
use crate::ports::ScanEntry;

/// The symbols of the chosen snapshots as one state.
#[derive(Debug, Default)]
pub(super) struct Combined {
    /// The symbols of the combined state.
    pub facts: Vec<SymbolFact>,
    /// The keys of the symbols that the newest chosen snapshot does not have: they were there in
    /// between and are gone again (or were never in the newest one).
    pub in_between: HashSet<SymbolIdentity>,
    /// Where each symbol of the combined state comes from: the position of its snapshot in the
    /// list the state was built from (0 is the newest).
    pub origin: HashMap<SymbolId, usize>,
}

impl Combined {
    /// The snapshots the symbols of this state come from, for `targets` (newest first) the state
    /// was built from.
    pub(super) fn snapshots_of(&self, targets: &[ScanEntry]) -> TargetSnapshots {
        let newest = targets
            .first()
            .map_or(SnapshotId::new(0), |entry| entry.snapshot);
        let older = self
            .origin
            .iter()
            .filter_map(|(symbol, position)| {
                targets
                    .get(*position)
                    .map(|entry| (*symbol, entry.snapshot))
            })
            .collect();
        TargetSnapshots { newest, older }
    }
}

impl Combined {
    /// The snapshot, of `targets` (newest first), that the state of `fact` comes from.
    pub(super) fn snapshot_of(
        &self,
        fact: &SymbolFact,
        targets: &[ScanEntry],
    ) -> Option<SnapshotId> {
        let position = self.origin.get(&fact.id)?;
        targets.get(*position).map(|entry| entry.snapshot)
    }
}

/// Combines the symbols of the chosen snapshots, `newest_first` being their symbol lists from the
/// newest snapshot to the oldest one. One list gives that list and no symbol in between.
pub(super) fn combine(newest_first: Vec<Vec<SymbolFact>>) -> Combined {
    let mut combined = Combined::default();
    let mut seen: HashSet<SymbolIdentity> = HashSet::new();
    for (position, facts) in newest_first.into_iter().enumerate() {
        // Only a symbol that a newer snapshot has is left out. Symbols of one snapshot that share
        // a key (variants of a function under `#[cfg]`, overloads with the same parameter types)
        // are all kept, or the comparison would report the extra ones as removed.
        let mut own: HashSet<SymbolIdentity> = HashSet::new();
        for fact in facts {
            let key = fact.identity();
            if seen.contains(&key) {
                continue;
            }
            own.insert(key.clone());
            if position > 0 {
                combined.in_between.insert(key);
            }
            combined.origin.insert(fact.id, position);
            combined.facts.push(fact);
        }
        seen.extend(own);
    }
    combined
}

/// Combines the measured objects of the chosen snapshots the same way: an object of any of them
/// counts, the one of the newest snapshot wins. `newest_first` is the lists newest first.
pub(super) fn combine_metrics(newest_first: Vec<Vec<MetricFact>>) -> Vec<MetricFact> {
    let mut seen: HashSet<SymbolIdentity> = HashSet::new();
    newest_first
        .into_iter()
        .flatten()
        .filter(|fact| seen.insert(fact.identity()))
        .collect()
}

#[cfg(test)]
mod tests {
    use codeskimr_domain::{QualifiedName, RelativePath, SymbolId, SymbolKind};

    use super::*;

    fn fact(id: u64, name: &str, signature: Option<&str>) -> SymbolFact {
        SymbolFact {
            id: SymbolId::new(id),
            kind: SymbolKind::Method,
            qualified_name: QualifiedName::new(name).unwrap(),
            signature: signature.map(str::to_owned),
            visibility: None,
            path: RelativePath::new("a.rs").unwrap(),
            content_hash: None,
        }
    }

    #[test]
    fn one_list_is_returned_as_it_is() {
        let combined = combine(vec![vec![fact(1, "a", None), fact(2, "b", None)]]);
        assert_eq!(combined.facts.len(), 2);
        assert_eq!(combined.in_between.len(), 0);
    }

    #[test]
    fn a_symbol_of_an_older_snapshot_is_in_between() {
        let combined = combine(vec![vec![fact(1, "a", None)], vec![fact(9, "queue", None)]]);
        assert_eq!(combined.facts.len(), 2);
        assert_eq!(combined.in_between.len(), 1);
    }

    #[test]
    fn the_newest_snapshot_wins_when_both_have_the_symbol() {
        let combined = combine(vec![
            vec![fact(1, "a", Some("(x)"))],
            vec![fact(7, "a", Some("(x)"))],
        ]);
        assert_eq!(combined.facts.len(), 1);
        assert_eq!(combined.facts[0].id, SymbolId::new(1));
        assert_eq!(combined.in_between.len(), 0);
    }

    #[test]
    fn symbols_of_one_snapshot_with_the_same_key_are_all_kept() {
        let combined = combine(vec![vec![
            fact(1, "install", Some("()")),
            fact(2, "install", Some("()")),
            fact(3, "install", Some("()")),
        ]]);
        assert_eq!(combined.facts.len(), 3);
    }

    #[test]
    fn an_older_snapshot_adds_nothing_for_a_key_the_newest_has_even_if_it_has_it_twice() {
        let combined = combine(vec![
            vec![fact(1, "a", None)],
            vec![fact(7, "a", None), fact(8, "a", None)],
        ]);
        assert_eq!(combined.facts.len(), 1);
        assert_eq!(combined.in_between.len(), 0);
    }
}
