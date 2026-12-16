//! The numbers of a count of the statistics before they are stored.

use codeskimr_domain::{SymbolFacts, TestReach};

/// What a count of a snapshot finds: its symbols with their numbers, and what the tests reach.
/// Kept by the store for as long as another process blocks storing them (issue 936).
#[derive(Debug)]
pub(crate) struct Counted {
    pub(crate) facts: Vec<SymbolFacts>,
    pub(crate) reach: Vec<TestReach>,
    /// Whether the count of the reach failed (it is not the same as a count that finds nothing).
    pub(crate) reach_failed: bool,
}
