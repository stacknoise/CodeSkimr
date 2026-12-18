//! A scan of the console counts the numbers of the statistics screen before the program ends
//! (ADR 0091), so that the first question of the screen need not write them while a scan runs.

use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    CodeStatistics, RankedRows, RankingRequest, StatisticsSetup, StatisticsSummary, UnusedCounts,
};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{RankingQuery, ScanMode, SnapshotId, SymbolFacts};

use super::Session;
use crate::alert_tests::session;
use crate::mcp_http_tests::locations;

/// Long enough for the thread to count, far too short to sit out a test that hangs.
const WAIT: Duration = Duration::from_secs(10);
/// How long the threads that were cancelled get to count by mistake.
const SETTLE: Duration = Duration::from_millis(500);
const POLL: Duration = Duration::from_millis(20);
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
        _: &RankingQuery,
        _: StatisticsSetup<'_>,
    ) -> Result<StatisticsSummary, CodedError> {
        Err(unused())
    }
}

/// A session over a small project that counts through `counting`; the folders live as long as
/// the pair that is returned with it.
fn counted_by(counting: &Arc<Counting>) -> (Session, [tempfile::TempDir; 2]) {
    let data = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    fs::write(project.path().join("Thing.cs"), SOURCE).unwrap();
    let scanned = Session {
        statistics: counting.clone(),
        ..session(project.path(), &locations(data.path()))
    };
    (scanned, [data, project])
}

/// Waits until the first count has started, or until `WAIT` has passed.
fn wait_for_first_count(counting: &Counting) {
    let until = Instant::now() + WAIT;
    while counting.prepared.load(Ordering::SeqCst) == 0 && Instant::now() < until {
        std::thread::sleep(POLL);
    }
}

#[test]
fn a_scan_of_the_console_counts_the_statistics_before_it_returns() {
    let counting = Arc::new(Counting::default());
    let (scanned, _folders) = counted_by(&counting);
    scanned.scan(ScanMode::Full).unwrap();
    assert_eq!(counting.prepared.load(Ordering::SeqCst), 1);
}

#[test]
fn a_rescan_of_the_watch_counts_the_statistics_in_a_thread_of_its_own() {
    let counting = Arc::new(Counting::default());
    let (scanned, _folders) = counted_by(&counting);
    scanned.scan_watched(ScanMode::Full).unwrap();
    wait_for_first_count(&counting);
    assert_eq!(counting.prepared.load(Ordering::SeqCst), 1);
}

#[test]
fn a_newer_rescan_of_the_watch_cancels_the_count_that_waits_for_quiet() {
    let counting = Arc::new(Counting::default());
    let (scanned, _folders) = counted_by(&counting);
    scanned.scan_watched(ScanMode::Full).unwrap();
    scanned.scan_watched(ScanMode::Incremental).unwrap();
    wait_for_first_count(&counting);
    std::thread::sleep(SETTLE);
    assert_eq!(counting.prepared.load(Ordering::SeqCst), 1);
}
