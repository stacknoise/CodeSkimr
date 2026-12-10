//! Which symbols the tests reach through the references (ADR 0218).
//!
//! One walk from all tests at once, along the references that leave a symbol, as deep as asked.
//! It is reachability in the graph, not line coverage: a test that calls a function reaches it,
//! whatever the test asserts. Two walks give the certainty: the first follows certain references
//! only, so what it finds is checked; the second follows all of them, so what only it finds is
//! assumed (ADR 0171).

use std::collections::HashMap;

use crate::reverse_index::ReverseIndex;
use crate::symbol::SymbolId;

/// Up to this many steps a reach counts as direct (ADR 0218).
pub const TESTS_DIRECT_MAX_DEPTH: u32 = 2;

/// How far a symbol is from the nearest test, and which test and first step lead to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestReach {
    /// The symbol that is reached.
    pub symbol: SymbolId,
    /// Number of references on the shortest way from a test, at least one.
    pub distance: u32,
    /// Whether every reference of that way is certain.
    pub checked: bool,
    /// The test the way starts at.
    pub test: SymbolId,
    /// The symbol after the test on that way; the symbol itself if the test uses it directly.
    pub first_step: SymbolId,
}

/// How near the tests reach a symbol.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReachState {
    /// A test reaches it in at most `direct_max` steps.
    Direct,
    /// A test reaches it only over more steps.
    Indirect,
    /// No test reaches it.
    NotReached,
}

impl ReachState {
    /// The state of a symbol from its distance to the nearest test, `None` if no test reaches it.
    #[must_use]
    pub const fn of(distance: Option<u32>, direct_max: u32) -> Self {
        match distance {
            Some(steps) if steps <= direct_max => Self::Direct,
            Some(_) => Self::Indirect,
            None => Self::NotReached,
        }
    }
}

/// What a walk from the tests remembers of a symbol it reached.
#[derive(Clone, Copy)]
struct Found {
    distance: u32,
    test: SymbolId,
    first_step: SymbolId,
}

/// One walk: the shortest distance of every symbol from the nearest test, tests excluded.
fn walk(
    index: &ReverseIndex,
    tests: &[SymbolId],
    max_depth: u32,
    certain_only: bool,
) -> HashMap<SymbolId, Found> {
    let mut found: HashMap<SymbolId, Found> = HashMap::new();
    let mut frontier: Vec<(SymbolId, SymbolId, SymbolId)> =
        tests.iter().map(|&test| (test, test, test)).collect();
    let starts: std::collections::HashSet<SymbolId> = tests.iter().copied().collect();
    for distance in 1..=max_depth {
        let mut next = Vec::new();
        for (symbol, test, first) in frontier {
            for far in index.targets(symbol, certain_only) {
                if starts.contains(&far) || found.contains_key(&far) {
                    continue;
                }
                let first_step = if distance == 1 { far } else { first };
                found.insert(
                    far,
                    Found {
                        distance,
                        test,
                        first_step,
                    },
                );
                next.push((far, test, first_step));
            }
        }
        if next.is_empty() {
            break;
        }
        frontier = next;
    }
    found
}

/// The symbols the `tests` reach within `max_depth` steps, nearest first and then by id. A symbol
/// is checked if a way of certain references reaches it as near as any other way does.
#[must_use]
pub fn reach_from_tests(
    index: &ReverseIndex,
    tests: &[SymbolId],
    max_depth: u32,
) -> Vec<TestReach> {
    let certain = walk(index, tests, max_depth, true);
    let all = walk(index, tests, max_depth, false);
    let mut reached: Vec<TestReach> = all
        .iter()
        .map(|(&symbol, any)| {
            let sure = certain.get(&symbol);
            let (picked, checked) = sure.map_or((any, false), |sure| (sure, true));
            TestReach {
                symbol,
                distance: if checked {
                    picked.distance
                } else {
                    any.distance
                },
                checked,
                test: picked.test,
                first_step: picked.first_step,
            }
        })
        .collect();
    reached.sort_by_key(|row| (row.distance, row.symbol));
    reached
}
