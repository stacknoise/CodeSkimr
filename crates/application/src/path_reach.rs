//! The symbols a call path can start from or lead to (ADR 0217): a breadth first search over the
//! references of kind call, read, write and type use, forwards from a symbol (what it reaches) or backwards (what reaches
//! it). It lets the page offer only the symbols that make a path possible.

use std::collections::{BTreeSet, VecDeque};

use codeskimr_domain::{Confidence, SymbolId};

use crate::consts::{PATH_DEFAULT_DEPTH, PATH_MAX_DEPTH, PATH_MAX_EXPANSIONS, REACH_MAX_SYMBOLS};
use crate::error::CodedError;
use crate::path_search::is_step_kind;
use crate::ports::{SymbolLabel, UsageEntry};

/// The way the calls are followed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// From the caller to what it calls.
    Forward,
    /// From the called symbol to what calls it.
    Backward,
}

/// A symbol that has a path to or from the start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reached {
    /// The symbol.
    pub symbol: SymbolLabel,
    /// Steps of the shortest path.
    pub distance: u32,
    /// Whether that path holds a step that is only presumed.
    pub presumed: bool,
}

/// The symbols found, nearest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReachOutcome {
    /// The symbols, nearest first, then by name.
    pub reached: Vec<Reached>,
    /// The depth that was searched.
    pub depth: u32,
    /// Whether a limit stopped the search or cut the list.
    pub cut: bool,
}

/// The symbol at the far end of a reference in `way`, with whether it is only presumed; `None` for
/// a reference that is no step of a path.
fn far_end(entry: UsageEntry, way: Way) -> Option<(SymbolLabel, bool)> {
    if !is_step_kind(entry.reference.kind) {
        return None;
    }
    let presumed = entry.reference.confidence != Confidence::Certain;
    let end = match way {
        Way::Forward => entry.to,
        Way::Backward => entry.from,
    };
    Some((end, presumed))
}

/// The state of the walk: what was seen, what is still to expand and what was reached.
struct Walk {
    seen: BTreeSet<SymbolId>,
    queue: VecDeque<(SymbolLabel, u32, bool)>,
    reached: Vec<Reached>,
}

impl Walk {
    /// Notes the symbols at the far end of the calls of a symbol that is `level` steps away.
    fn visit(&mut self, entries: Vec<UsageEntry>, (way, level, weak): (Way, u32, bool)) {
        for (end, presumed) in entries.into_iter().filter_map(|entry| far_end(entry, way)) {
            if self.seen.insert(end.id) {
                self.reached.push(Reached {
                    symbol: end.clone(),
                    distance: level + 1,
                    presumed: weak || presumed,
                });
                self.queue.push_back((end, level + 1, weak || presumed));
            }
        }
    }
}

/// The symbols nearest first, cut to the largest list.
fn outcome_of(mut reached: Vec<Reached>, depth: u32, mut cut: bool) -> ReachOutcome {
    reached.sort_by(|a, b| {
        (a.distance, a.symbol.qualified_name.as_str())
            .cmp(&(b.distance, b.symbol.qualified_name.as_str()))
    });
    cut |= reached.len() > REACH_MAX_SYMBOLS;
    reached.truncate(REACH_MAX_SYMBOLS);
    ReachOutcome {
        reached,
        depth,
        cut,
    }
}

/// Finds the symbols reached from `start` in `way`, up to `depth` steps (the default for zero,
/// never more than the largest depth). `neighbours` lists the references out of (forwards) or
/// into (backwards) one symbol.
///
/// # Errors
/// The error of `neighbours`, if the index cannot be read.
pub fn find_reachable<F>(
    start: &SymbolLabel,
    way: Way,
    depth: u32,
    mut neighbours: F,
) -> Result<ReachOutcome, CodedError>
where
    F: FnMut(&SymbolLabel) -> Result<Vec<UsageEntry>, CodedError>,
{
    let depth = match depth {
        0 => PATH_DEFAULT_DEPTH,
        asked => asked.min(PATH_MAX_DEPTH),
    };
    let mut walk = Walk {
        seen: BTreeSet::from([start.id]),
        queue: VecDeque::from([(start.clone(), 0, false)]),
        reached: Vec::new(),
    };
    let mut expansions = usize::default();
    while let Some((symbol, level, weak)) = walk.queue.pop_front() {
        if level >= depth {
            continue;
        }
        if expansions >= PATH_MAX_EXPANSIONS {
            return Ok(outcome_of(walk.reached, depth, true));
        }
        expansions += 1;
        walk.visit(neighbours(&symbol)?, (way, level, weak));
    }
    Ok(outcome_of(walk.reached, depth, false))
}

#[cfg(test)]
mod tests {
    use super::*;

    use codeskimr_domain::ReferenceKind;

    use crate::path_search::tests::{call, label};

    fn entry(from: u64, to: u64, kind: ReferenceKind, confidence: Confidence) -> UsageEntry {
        let mut one = call(from, to, confidence, 1);
        one.reference.kind = kind;
        one
    }

    /// The references among `edges`, out of the symbol (forwards) or into it (backwards).
    fn index(
        edges: &[(u64, u64, ReferenceKind, Confidence)],
        way: Way,
    ) -> impl FnMut(&SymbolLabel) -> Result<Vec<UsageEntry>, CodedError> + '_ {
        move |at| {
            Ok(edges
                .iter()
                .filter(|edge| match way {
                    Way::Forward => edge.0 == at.id.get(),
                    Way::Backward => edge.1 == at.id.get(),
                })
                .map(|edge| entry(edge.0, edge.1, edge.2, edge.3))
                .collect())
        }
    }

    const CALL: ReferenceKind = ReferenceKind::Call;
    const SURE: Confidence = Confidence::Certain;

    fn ids(out: &ReachOutcome) -> Vec<(u64, u32)> {
        out.reached
            .iter()
            .map(|one| (one.symbol.id.get(), one.distance))
            .collect()
    }

    #[test]
    fn forwards_lists_what_the_start_reaches_nearest_first() {
        let edges = [(1, 2, CALL, SURE), (2, 3, CALL, SURE), (1, 3, CALL, SURE)];
        let out = find_reachable(&label(1), Way::Forward, 0, index(&edges, Way::Forward)).unwrap();
        assert_eq!(ids(&out), vec![(2, 1), (3, 1)]);
        assert!(!out.cut);
    }

    #[test]
    fn backwards_lists_what_reaches_the_start() {
        let edges = [(1, 2, CALL, SURE), (2, 3, CALL, SURE)];
        let out =
            find_reachable(&label(3), Way::Backward, 0, index(&edges, Way::Backward)).unwrap();
        assert_eq!(ids(&out), vec![(2, 1), (1, 2)]);
    }

    #[test]
    fn calls_and_accesses_count_imports_do_not_and_the_depth_limits_the_walk() {
        let edges = [
            (1, 2, CALL, SURE),
            (2, 3, CALL, SURE),
            (1, 4, ReferenceKind::Read, SURE),
            (1, 5, ReferenceKind::TypeUse, SURE),
            (1, 6, ReferenceKind::Import, SURE),
        ];
        let out = find_reachable(&label(1), Way::Forward, 1, index(&edges, Way::Forward)).unwrap();
        assert_eq!(ids(&out), vec![(2, 1), (4, 1), (5, 1)]);
    }

    #[test]
    fn a_presumed_step_makes_everything_behind_it_presumed() {
        let edges = [(1, 2, CALL, Confidence::Probable), (2, 3, CALL, SURE)];
        let out = find_reachable(&label(1), Way::Forward, 0, index(&edges, Way::Forward)).unwrap();
        assert!(out.reached.iter().all(|one| one.presumed));
    }

    #[test]
    fn a_cycle_ends_and_the_start_is_not_listed() {
        let edges = [(1, 2, CALL, SURE), (2, 1, CALL, SURE)];
        let out = find_reachable(&label(1), Way::Forward, 0, index(&edges, Way::Forward)).unwrap();
        assert_eq!(ids(&out), vec![(2, 1)]);
    }
}
