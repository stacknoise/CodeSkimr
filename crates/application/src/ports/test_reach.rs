//! The reach of the tests: which tests reach a symbol, and which code no test reaches (ADR 0218;
//! adapter: `codeskimr_storage`).

use crate::consts::UNREACHED_PAGE_ROWS;
use std::collections::HashSet;

use codeskimr_domain::{
    LanguageId, QualifiedName, ReachState, RelativePath, SnapshotId, SymbolFacts, SymbolId,
    Visibility,
};

use crate::consts::{
    REACH_FILTER_ALL, REACH_FILTER_INDIRECT, REACH_FILTER_NEEDS_TEST, REACH_FILTER_NOT_REACHED,
    REACH_SORT_NAME, REACH_SORT_PATH, REACH_SORT_QUALIFIED, REACH_SORT_STATE, REACH_SORT_USAGES,
    REACH_SORT_VISIBILITY,
};
use crate::error::CodedError;
use crate::ports::StatisticsSetup;

/// Which of the symbols a list holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReachFilter {
    /// Every symbol.
    All,
    /// Symbols no test reaches.
    NotReached,
    /// Symbols that tests reach only over more than the direct steps.
    IndirectOnly,
    /// Both of the above: the code that deserves a test.
    NeedsTest,
}

/// The labels of the filters.
const FILTER_LABELS: &[(&str, ReachFilter)] = &[
    (REACH_FILTER_ALL, ReachFilter::All),
    (REACH_FILTER_NOT_REACHED, ReachFilter::NotReached),
    (REACH_FILTER_INDIRECT, ReachFilter::IndirectOnly),
    (REACH_FILTER_NEEDS_TEST, ReachFilter::NeedsTest),
];

/// The labels of the sort columns.
const COLUMN_LABELS: &[(&str, ReachColumn)] = &[
    (REACH_SORT_NAME, ReachColumn::Name),
    (REACH_SORT_PATH, ReachColumn::Path),
    (REACH_SORT_QUALIFIED, ReachColumn::Qualified),
    (REACH_SORT_VISIBILITY, ReachColumn::Visibility),
    (REACH_SORT_USAGES, ReachColumn::Usages),
    (REACH_SORT_STATE, ReachColumn::State),
];

/// The value whose label is `text`.
fn labelled<T: Copy>(text: &str, labels: &[(&str, T)]) -> Result<T, ()> {
    labels
        .iter()
        .find(|(label, _)| *label == text)
        .map(|(_, value)| *value)
        .ok_or(())
}

impl std::str::FromStr for ReachFilter {
    type Err = ();

    fn from_str(text: &str) -> Result<Self, ()> {
        labelled(text, FILTER_LABELS)
    }
}

/// The columns a list can be sorted by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReachColumn {
    /// The name of the symbol.
    Name,
    /// The file that declares it.
    Path,
    /// Its qualified path (namespace, module, class and name).
    Qualified,
    /// Its visibility; symbols without one come last in either direction.
    Visibility,
    /// Its usages.
    Usages,
    /// How near the tests reach it: not reached, then indirect, then direct.
    State,
}

impl std::str::FromStr for ReachColumn {
    type Err = ();

    fn from_str(text: &str) -> Result<Self, ()> {
        labelled(text, COLUMN_LABELS)
    }
}

/// How a list is sorted before it is cut (ADR 0205).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReachSort {
    /// The column to sort by.
    pub column: ReachColumn,
    /// Largest value (or last text) first.
    pub descending: bool,
}

/// A list of symbols by their reach that is asked for.
#[derive(Debug, Clone)]
pub struct UntestedQuery {
    /// Which symbols the list holds.
    pub filter: ReachFilter,
    /// Only symbols with this visibility.
    pub visibility: Option<Visibility>,
    /// Only symbols of this language.
    pub language: Option<LanguageId>,
    /// Count only reach over certain references; an assumed reach counts as none.
    pub only_checked: bool,
    /// The sort; without one the most used symbols come first.
    pub sort: Option<ReachSort>,
    /// Rows to skip.
    pub offset: usize,
    /// Most rows to return.
    pub limit: usize,
}

/// A symbol of a list with how near the tests reach it.
#[derive(Debug, Clone, PartialEq)]
pub struct UntestedRow {
    /// The symbol with its usages.
    pub facts: SymbolFacts,
    /// Steps from the nearest test; `None` if no test reaches it.
    pub distance: Option<u32>,
    /// Whether the way from that test is certain; false if no test reaches it.
    pub checked: bool,
    /// The state that follows from the distance.
    pub state: ReachState,
}

/// What the cards over a list sum up: every callable of production code of the snapshot.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReachTotals {
    /// Callables of production code.
    pub symbols: u32,
    /// Reached in at most the direct steps.
    pub direct: u32,
    /// Reached only over more steps.
    pub indirect: u32,
    /// Not reached by any test.
    pub not_reached: u32,
    /// Of those, the public ones.
    pub not_reached_public: u32,
    /// Callables of test code, the tests.
    pub tests: u32,
}

/// One page of a list.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UntestedPage {
    /// True when the snapshot has more references than the count walks (`TESTS_MAX_REFERENCES`
    /// of the storage): the reach was not counted and every symbol shows as not reached.
    pub not_counted: bool,
    /// True when the count of the reach failed (it is logged): the table holds no rows then, and
    /// every symbol shows as not reached, the same as with `not_counted`, but a new count may
    /// help.
    pub count_failed: bool,
    /// Sums over the whole snapshot.
    pub totals: ReachTotals,
    /// How many symbols the filters match.
    pub matching: usize,
    /// The rows of the page, the most used first.
    pub rows: Vec<UntestedRow>,
}

/// A test that reaches a symbol.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestHit {
    /// The test.
    pub id: SymbolId,
    /// Its qualified name.
    pub qualified_name: QualifiedName,
    /// The file that declares it.
    pub path: RelativePath,
    /// Steps from the test to the symbol.
    pub distance: u32,
    /// Whether every step is certain.
    pub checked: bool,
    /// The symbol the test uses first on that way; the symbol itself if the test uses it directly.
    pub first_step: Option<QualifiedName>,
}

/// Answers from the counted reach of a snapshot.
pub trait TestReachIndex: Send + Sync {
    /// The symbols by reach, the most used first, with the sums over the snapshot.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn untested(
        &self,
        snapshot: SnapshotId,
        query: &UntestedQuery,
        setup: StatisticsSetup<'_>,
    ) -> Result<UntestedPage, CodedError>;

    /// The ids of the symbols of production code in `snapshot` that no test reaches, `None` if the
    /// reach was not counted or its count failed. The default asks page by page; a store that can
    /// answer in one pass should, because every page costs a pass over the snapshot.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn unreached_ids(
        &self,
        snapshot: SnapshotId,
        setup: StatisticsSetup<'_>,
    ) -> Result<Option<Vec<SymbolId>>, CodedError> {
        let mut found = Vec::new();
        loop {
            let page = self.untested(
                snapshot,
                &UntestedQuery {
                    filter: ReachFilter::NotReached,
                    visibility: None,
                    language: None,
                    only_checked: false,
                    sort: None,
                    offset: found.len(),
                    limit: UNREACHED_PAGE_ROWS,
                },
                setup,
            )?;
            if page.not_counted || page.count_failed {
                return Ok(None);
            }
            found.extend(page.rows.iter().map(|row| row.facts.id));
            if page.rows.is_empty() || found.len() >= page.matching {
                return Ok(Some(found));
            }
        }
    }

    /// The tests that reach `symbol`, the nearest first, at most `limit` of them, and how many
    /// there are; `ask` is (`only_checked`, `limit`). With `only_checked` only ways of certain
    /// references count.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn tests_for(
        &self,
        snapshot: SnapshotId,
        symbol: SymbolId,
        ask: (bool, usize),
        setup: StatisticsSetup<'_>,
    ) -> Result<(usize, Vec<TestHit>), CodedError>;
}

/// The symbols of a snapshot that no test reaches, for the level of attention of a comparison
/// (ADR 0291).
pub trait UnreachedSymbols: Send + Sync {
    /// The ids of the symbols of production code in `snapshot` that no test reaches. An id belongs
    /// to this snapshot only: the same number can mean another symbol in another snapshot. `None` if the
    /// reach of the snapshot was not counted or its count failed: then every symbol shows as not
    /// reached, which says nothing, so no symbol may be called untested.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn unreached(&self, snapshot: SnapshotId) -> Result<Option<HashSet<SymbolId>>, CodedError>;
}
