//! A scan of the console counts the numbers of the statistics screen before the program ends
//! (ADR 0091), so that the first question of the screen need not write them while a scan runs.

use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    CodeStatistics, RankedRows, RankingRequest, StatisticsSetup, StatisticsSummary, UnusedCounts,
};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{RankingQuery, ScanMode, SnapshotId, SymbolFacts};

use super::Session;
use crate::alert_tests::session;
use crate::mcp_http_tests::locations;

const SOURCE: &str = "namespace Demo;\n\npublic class Thing\n{\n    public void Run() { }\n}\n";

/// Counts the calls of `prepare`; it answers nothing else.
#[derive(Default)]
struct Counting {
    prepared: AtomicUsize,
}

fn unused() -> CodedError {
    CodedError::new(ErrorCode::DatabaseFailed)
}

impl CodeStatistics for Counting {
    fn symbol_facts(
        &self,
        _: SnapshotId,
        _: StatisticsSetup<'_>,
    ) -> Result<Vec<SymbolFacts>, CodedError> {
        Err(unused())
    }

    fn unused_facts(
        &self,
        _: SnapshotId,
        _: &RankingQuery,
        _: StatisticsSetup<'_>,
    ) -> Result<Vec<SymbolFacts>, CodedError> {
        Err(unused())
    }

    fn prepare(&self, _: SnapshotId, _: StatisticsSetup<'_>) -> Result<(), CodedError> {
        self.prepared.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    fn ranked(&self, _: &RankingRequest<'_>) -> Result<RankedRows, CodedError> {
        Err(unused())
    }

    fn unused_counts(
        &self,
        _: SnapshotId,
        _: &RankingQuery,
        _: StatisticsSetup<'_>,
    ) -> Result<UnusedCounts, CodedError> {
        Err(unused())
    }

    fn summary(
        &self,
        _: SnapshotId,
        _: bool,
        _: StatisticsSetup<'_>,
    ) -> Result<StatisticsSummary, CodedError> {
        Err(unused())
    }
}

#[test]
fn a_scan_of_the_console_counts_the_statistics_before_it_returns() {
    let data = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    fs::write(project.path().join("Thing.cs"), SOURCE).unwrap();
    let counting = Arc::new(Counting::default());
    let scanned = Session {
        statistics: counting.clone(),
        ..session(project.path(), &locations(data.path()))
    };
    scanned.scan(ScanMode::Full).unwrap();
    assert_eq!(counting.prepared.load(Ordering::SeqCst), 1);
}
