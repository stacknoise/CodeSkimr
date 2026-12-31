//! Tests of the reading of the states of a work (ADR 0315; tests only).

use std::sync::Mutex;
use std::sync::atomic::Ordering;

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{CommitHash, ProjectId, SnapshotId, Timestamp, WorkId, WorkKind, WorkName};

use super::{ScanReport, StateReader, with_waiting};
use crate::cancel::CancelToken;
use crate::error::CodedError;
use crate::ports::WorkScanner;
use crate::ports::WorkStore as _;
use crate::work_doubles::{FakeStore, state_at};
use crate::work_source::FetchedTip;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PROJECT: ProjectId = ProjectId::new(1);

/// Scans each commit to the next snapshot id; commits listed in `refuse` fail with their code.
struct FakeScanner {
    next: Mutex<u64>,
    refuse: Vec<(&'static str, ErrorCode)>,
}

impl WorkScanner for FakeScanner {
    fn scan_commit(
        &self,
        _: ProjectId,
        commit: &str,
        _: &CancelToken,
    ) -> Result<SnapshotId, CodedError> {
        if let Some((_, code)) = self.refuse.iter().find(|(text, _)| *text == commit) {
            return Err(CodedError::new(*code));
        }
        let mut next = self
            .next
            .lock()
            .map_err(|_| CodedError::new(ErrorCode::BaseWorkFailed))?;
        *next += 1;
        Ok(SnapshotId::new(*next))
    }
}

fn tip(work: u64, commit: &str) -> Result<FetchedTip, Box<dyn std::error::Error>> {
    Ok(FetchedTip {
        work: WorkId::new(work),
        name: WorkName::new(format!("claude/work-{work}"))?,
        commit: commit.to_owned(),
    })
}

fn scanner(refuse: Vec<(&'static str, ErrorCode)>) -> FakeScanner {
    FakeScanner {
        next: Mutex::new(100),
        refuse,
    }
}

/// Reads the states of the tips of the works 1 and 2 (commits "a" and "b") with `refuse`.
fn read_two(
    refuse: Vec<(&'static str, ErrorCode)>,
) -> Result<(ScanReport, FakeStore), Box<dyn std::error::Error>> {
    let (scanner, store) = (scanner(refuse), FakeStore::default());
    let reader = StateReader {
        scanner: &scanner,
        store: &store,
        keep: 5,
    };
    let report = reader.read(PROJECT, &[tip(1, "a")?, tip(2, "b")?], &CancelToken::new());
    Ok((report, store))
}

#[test]
fn a_fetched_tip_becomes_a_state_of_its_work_and_the_oldest_are_hidden() -> TestResult {
    let (report, store) = read_two(Vec::new())?;
    assert_eq!(
        (report.scanned, report.failed, report.rate_stopped),
        (2, 0, false)
    );
    let marked = store.marked.lock().map_err(|_| "lock")?.clone();
    assert_eq!(
        marked,
        [
            (SnapshotId::new(101), WorkId::new(1)),
            (SnapshotId::new(102), WorkId::new(2))
        ]
    );
    assert_eq!(store.expired.load(Ordering::SeqCst), 2);
    Ok(())
}

#[test]
fn a_tip_that_fails_does_not_stop_the_others() -> TestResult {
    let (report, store) = read_two(vec![("a", ErrorCode::BaseWorkFailed)])?;
    assert_eq!((report.scanned, report.failed), (1, 1));
    assert_eq!(store.marked.lock().map_err(|_| "lock")?.len(), 1);
    Ok(())
}

#[test]
fn a_used_up_hour_stops_the_rest_until_the_next_poll() -> TestResult {
    let (report, store) = read_two(vec![("a", ErrorCode::BaseScanRateLimited)])?;
    assert!(report.rate_stopped);
    assert_eq!(report.scanned, 0);
    assert_eq!(store.marked.lock().map_err(|_| "lock")?.len(), 0);
    Ok(())
}

#[test]
fn a_tip_without_a_state_waits_for_the_next_poll_and_a_newer_tip_of_its_work_replaces_it()
-> TestResult {
    let (failed, _) = read_two(vec![("a", ErrorCode::BaseWorkFailed)])?;
    assert_eq!(failed.waiting, [tip(1, "a")?]);
    let (stopped, _) = read_two(vec![("a", ErrorCode::BaseScanRateLimited)])?;
    assert_eq!(stopped.waiting, [tip(1, "a")?, tip(2, "b")?]);
    let all = with_waiting(&[tip(1, "c")?], stopped.waiting);
    assert_eq!(all, [tip(1, "c")?, tip(2, "b")?]);
    Ok(())
}

/// A reader over `store` that scans with a scanner that refuses nothing.
fn fork_state_read(store: &FakeStore, work: u64) -> Result<u64, Box<dyn std::error::Error>> {
    let scanner = scanner(Vec::new());
    let reader = StateReader {
        scanner: &scanner,
        store,
        keep: 5,
    };
    reader.read_fork_state(PROJECT, WorkId::new(work), &CancelToken::new())?;
    Ok(*scanner.next.lock().map_err(|_| "poisoned")? - 100)
}

fn store_with_fork(commit: Option<&str>) -> Result<FakeStore, Box<dyn std::error::Error>> {
    let store = FakeStore::default();
    let work = store.follow_work(
        PROJECT,
        WorkKind::Branch,
        &WorkName::new("claude/example")?,
        Timestamp(1),
    )?;
    if let Some(commit) = commit {
        store.set_fork_commit(PROJECT, work.id, &CommitHash::new(commit)?, Timestamp(2))?;
    }
    Ok(store)
}

#[test]
fn the_fork_state_is_scanned_once_and_marked_as_a_state_of_the_work() -> TestResult {
    let store = store_with_fork(Some("abc123"))?;
    assert_eq!(fork_state_read(&store, 1)?, 1);
    assert_eq!(
        store.marked.lock().map_err(|_| "poisoned")?.as_slice(),
        [(SnapshotId::new(101), WorkId::new(1))]
    );
    store
        .states
        .lock()
        .map_err(|_| "poisoned")?
        .push(state_at(101, "abc123")?);
    assert_eq!(
        fork_state_read(&store, 1)?,
        0,
        "a state that exists is not scanned again"
    );
    Ok(())
}

#[test]
fn a_work_without_a_fork_commit_has_no_fork_state() -> TestResult {
    let store = store_with_fork(None)?;
    assert_eq!(fork_state_read(&store, 1)?, 0);
    assert!(store.marked.lock().map_err(|_| "poisoned")?.is_empty());
    Ok(())
}
