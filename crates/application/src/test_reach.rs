//! Which tests reach a symbol and which code no test reaches (ADR 0218).
//!
//! The reach is counted with the statistics after a scan and read from the store. This service
//! holds the settings the counting depends on (the test folders), so the screen, the command and
//! the tool all ask the same way and judge the same way.

use std::collections::HashSet;
use std::sync::Arc;

use codeskimr_domain::{SnapshotId, SymbolId};

use crate::config::Config;
use crate::consts::UNREACHED_PAGE_ROWS;
use crate::error::CodedError;
use crate::ports::{
    ReachFilter, StatisticsSetup, TestHit, TestReachIndex, UnreachedSymbols, UntestedPage,
    UntestedQuery,
};

/// The questions about the reach of the tests, with the settings of the configuration.
pub struct TestReach {
    index: Arc<dyn TestReachIndex>,
    /// `conventions.test_folders`.
    test_names: Vec<String>,
    /// `ui.approximate_languages`.
    approximate: Vec<String>,
}

impl TestReach {
    /// Asks `index` with the settings of `config`.
    #[must_use]
    pub fn new(index: Arc<dyn TestReachIndex>, config: &Config) -> Self {
        Self {
            index,
            test_names: config.conventions.test_folders.clone(),
            approximate: config.ui.approximate_languages.clone(),
        }
    }

    fn setup(&self) -> StatisticsSetup<'_> {
        StatisticsSetup {
            test_names: &self.test_names,
            approximate: &self.approximate,
        }
    }

    /// The symbols by reach, the most used first, with the sums over the snapshot.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    pub fn untested(
        &self,
        snapshot: SnapshotId,
        query: &UntestedQuery,
    ) -> Result<UntestedPage, CodedError> {
        self.index.untested(snapshot, query, self.setup())
    }

    /// The tests that reach `symbol`, the nearest first, at most `limit`, and how many there are.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    pub fn tests_for(
        &self,
        snapshot: SnapshotId,
        symbol: SymbolId,
        ask: (bool, usize),
    ) -> Result<(usize, Vec<TestHit>), CodedError> {
        self.index.tests_for(snapshot, symbol, ask, self.setup())
    }
}

impl UnreachedSymbols for TestReach {
    fn unreached(&self, snapshot: SnapshotId) -> Result<Option<HashSet<SymbolId>>, CodedError> {
        let mut found = HashSet::new();
        let mut offset = 0;
        loop {
            let page = self.untested(
                snapshot,
                &UntestedQuery {
                    filter: ReachFilter::NotReached,
                    visibility: None,
                    language: None,
                    only_checked: false,
                    sort: None,
                    offset,
                    limit: UNREACHED_PAGE_ROWS,
                },
            )?;
            if page.not_counted || page.count_failed {
                return Ok(None);
            }
            offset += page.rows.len();
            found.extend(page.rows.iter().map(|row| row.facts.id));
            if page.rows.is_empty() || offset >= page.matching {
                return Ok(Some(found));
            }
        }
    }
}
