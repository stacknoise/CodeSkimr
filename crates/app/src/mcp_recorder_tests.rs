use std::num::NonZeroU32;

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    McpAnswer, McpCallRow, McpLogChoices, McpLogFilter, McpLogKeepSource, McpLogLevel,
    McpLogLimits, McpLogStats, McpTransport,
};
use codeskimr_codes::ErrorCode;
use codeskimr_mcp::{LOG_CHARS_KEY, LOG_PARAMS_TEXT_MAX};
use codeskimr_storage::SqliteStore;

use super::*;

/// What the log keeps in these tests: the defaults of `config/default.toml`.
fn test_limits() -> McpLogKeepSource {
    Arc::new(|| McpLogLimits {
        keep_ms: 7 * 86_400_000,
        keep_count: 10_000,
        keep_bytes: 64 * 1_048_576,
    })
}

fn call(symbol: &str) -> McpCall {
    McpCall {
        at_ms: crate::job_mirror::now_ms(),
        client: String::from("claude-code 2.1"),
        transport: McpTransport::Stdio,
        tool: String::from("find_usages"),
        project: Some(1),
        symbol: Some(String::from(symbol)),
        params: Some(String::from(
            "{\"token\":\"ghp_abcdefghijklmnopqrstuvwxyz0123456789\"}",
        )),
        duration_ms: 5,
        response_bytes: 100,
        result_count: None,
        snapshot: None,
        preliminary: false,
        stale: false,
        code: None,
        reason: None,
        answer: None,
    }
}

fn store() -> Arc<SqliteStore> {
    Arc::new(SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap())
}

#[test]
fn recorded_calls_reach_the_catalog_after_close_and_a_secret_in_a_parameter_does_not() {
    let store = store();
    let recorder = McpRecorder::start(store.clone(), test_limits());
    for name in ["a::b", "a::c", "a::d"] {
        recorder.record(call(name));
    }
    recorder.close();
    let filter = McpLogFilter {
        limit: 10,
        ..McpLogFilter::default()
    };
    let rows = store.list(&filter).unwrap();
    assert_eq!(rows.len(), 3);
    let params = rows[0].call.params.as_deref().unwrap();
    assert!(!params.contains("ghp_"), "a secret is in the parameters");
    assert!(params.contains("redacted"), "no mark of the redaction");
}

#[test]
fn a_secret_in_an_answer_never_reaches_the_catalog_and_a_cut_answer_stays_cut() {
    let store = store();
    let recorder = McpRecorder::start(store.clone(), test_limits());
    let secret = "ghp_abcdefghijklmnopqrstuvwxyz0123456789";
    let mut kept = call("a::b");
    kept.answer = Some(McpAnswer {
        text: format!("line one\ntoken {secret}\nline three"),
        cut: true,
    });
    recorder.record(kept);
    recorder.close();
    let filter = McpLogFilter {
        limit: 10,
        ..McpLogFilter::default()
    };
    let rows = store.list(&filter).unwrap();
    assert!(rows[0].has_answer);
    let answer = store.answer(rows[0].id).unwrap().unwrap();
    assert!(!answer.text.contains("ghp_"), "a secret is in the answer");
    assert!(answer.text.contains("line one") && answer.cut);
}

#[test]
fn an_answer_that_grows_past_the_limit_by_redaction_is_cut_a_second_time() {
    let secret = "ghp_abcdefghijklmnopqrstuvwxyz0123456789";
    let line = format!("{secret}\n");
    let text = line.repeat(codeskimr_mcp::LOG_ANSWER_TEXT_MAX / line.len());
    let kept = redacted(McpCall {
        answer: Some(McpAnswer { text, cut: false }),
        ..call("a::b")
    });
    let answer = kept.answer.unwrap();
    assert!(!answer.text.contains("ghp_"));
    assert!(answer.text.len() <= codeskimr_mcp::LOG_ANSWER_TEXT_MAX);
}

#[test]
fn the_text_fields_of_a_row_are_bounded() {
    let store = store();
    let recorder = McpRecorder::start(store.clone(), test_limits());
    let mut long = call("a::b");
    long.client = "é".repeat(MCP_LOG_FIELD_MAX);
    long.tool = "t".repeat(MCP_LOG_FIELD_MAX * 4);
    long.symbol = Some("s".repeat(MCP_LOG_FIELD_MAX * 4));
    recorder.record(long);
    recorder.close();
    let rows = store
        .list(&McpLogFilter {
            limit: 10,
            ..McpLogFilter::default()
        })
        .unwrap();
    let kept = &rows[0].call;
    assert!(kept.client.len() <= MCP_LOG_FIELD_MAX);
    assert!(kept.tool.len() <= MCP_LOG_FIELD_MAX);
    assert!(kept.symbol.as_ref().unwrap().len() <= MCP_LOG_FIELD_MAX);
}

#[test]
fn a_call_after_close_is_dropped_without_failing() {
    let store = store();
    let recorder = McpRecorder::start(store.clone(), test_limits());
    recorder.close();
    recorder.record(call("a::b"));
    assert_eq!(store.stats().unwrap().rows, 0);
}

/// Waits until `check` holds, at most a few seconds.
fn eventually(check: impl Fn() -> bool) -> bool {
    for _ in 0..200 {
        if check() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    false
}

#[test]
fn the_switch_is_read_at_the_start_and_then_again_by_the_reader_not_by_a_call() {
    let store = store();
    let off = McpState {
        enabled: false,
        level: McpLogLevel::Off,
        ..McpState::default()
    };
    store.set_state(off).unwrap();
    // Known before the first call: the first read is done at the start.
    let recorder = McpRecorder::start_with(store.clone(), test_limits(), Duration::from_millis(20));
    assert_eq!(recorder.state(), off);
    store.set_state(McpState::default()).unwrap();
    assert!(eventually(|| recorder.state() == McpState::default()));
    recorder.close();
}

#[test]
fn a_slow_read_of_the_switch_does_not_hold_up_a_call() {
    let log = Arc::new(SlowState::default());
    let recorder = McpRecorder::start_with(log.clone(), test_limits(), Duration::from_millis(10));
    assert!(eventually(|| log.reads.load(Ordering::SeqCst) >= 2));
    let started = Instant::now();
    for _ in 0..100 {
        let _ = recorder.state();
    }
    assert!(started.elapsed() < Duration::from_millis(500));
    recorder.close();
}

#[test]
fn a_call_that_meets_a_lock_of_the_catalog_is_written_when_the_lock_is_gone() {
    let log = Arc::new(Locked::default());
    let recorder = McpRecorder::start(log.clone(), test_limits());
    recorder.record(call("a::b"));
    assert!(eventually(|| log.written.load(Ordering::SeqCst) == 1));
    // Two attempts met the lock, the third one wrote the row.
    assert_eq!(log.attempts.load(Ordering::SeqCst), 3);
    recorder.close();
}

#[test]
fn rows_wait_for_a_lock_of_any_length_and_are_written_in_order_when_it_goes() {
    let log = Arc::new(Locked::default());
    log.held.store(true, Ordering::SeqCst);
    let recorder = McpRecorder::start(log.clone(), test_limits());
    recorder.record(call("a::b"));
    // More than one pause: the writer holds the row and tries again.
    assert!(eventually(|| log.attempts.load(Ordering::SeqCst) >= 3));
    recorder.record(call("a::c"));
    recorder.record(call("a::d"));
    assert_eq!(log.written.load(Ordering::SeqCst), 0);
    log.held.store(false, Ordering::SeqCst);
    assert!(eventually(|| log.written.load(Ordering::SeqCst) == 3));
    recorder.close();
}

#[test]
fn closing_drops_the_whole_backlog_after_one_attempt_when_the_lock_stays() {
    let log = Arc::new(Locked::default());
    log.held.store(true, Ordering::SeqCst);
    let recorder = McpRecorder::start(log.clone(), test_limits());
    for round in 0..200 {
        recorder.record(call(&format!("a::f{round}")));
    }
    assert!(eventually(|| log.attempts.load(Ordering::SeqCst) >= 2));
    let before = log.attempts.load(Ordering::SeqCst);
    let started = Instant::now();
    recorder.close();
    // Four batches wait: one attempt (50 ms) for all of them, not one for each, and one that was
    // already running.
    assert!(started.elapsed() < Duration::from_millis(500));
    assert!(log.attempts.load(Ordering::SeqCst) <= before + 2);
    assert_eq!(log.written.load(Ordering::SeqCst), 0);
}

#[test]
fn rows_beyond_the_backlog_are_counted_not_taken() {
    let (sender, receiver) = sync_channel(8);
    let mut backlog = Backlog::new();
    for _ in 0..MCP_LOG_BACKLOG_MAX - 1 {
        backlog.push_back(call("a::b"));
    }
    for _ in 0..4 {
        sender.send(call("a::c")).unwrap();
    }
    let taken = take_queued(&mut backlog, &receiver, true);
    assert!(taken.open);
    assert_eq!((backlog.len(), taken.overflow), (MCP_LOG_BACKLOG_MAX, 3));
}

#[test]
fn a_failure_that_is_no_lock_is_not_tried_again() {
    let log = Arc::new(Locked {
        fails: ErrorCode::DatabaseFailed,
        ..Locked::default()
    });
    let recorder = McpRecorder::start(log.clone(), test_limits());
    recorder.record(call("a::b"));
    recorder.close();
    assert_eq!(log.attempts.load(Ordering::SeqCst), 1);
    assert_eq!(log.written.load(Ordering::SeqCst), 0);
}

/// The methods of a fake log that no test looks at.
macro_rules! idle_log_methods {
    () => {
        fn prune(&self, _: i64, _: &McpLogLimits, _: u64) -> Result<(), CodedError> {
            Ok(())
        }
        fn list(&self, _: &McpLogFilter) -> Result<Vec<McpCallRow>, CodedError> {
            Ok(Vec::new())
        }
        fn choices(&self, _: &McpLogFilter) -> Result<McpLogChoices, CodedError> {
            Ok(McpLogChoices::default())
        }
        fn clear(&self) -> Result<u64, CodedError> {
            Ok(0)
        }
        fn stats(&self) -> Result<McpLogStats, CodedError> {
            Ok(McpLogStats::default())
        }
        fn set_state(&self, _: McpState) -> Result<(), CodedError> {
            Ok(())
        }
    };
}

/// A log whose catalog is locked for the first two attempts to write.
struct Locked {
    attempts: AtomicUsize,
    written: AtomicUsize,
    fails: ErrorCode,
    /// The lock stays as long as this is set.
    held: AtomicBool,
}

impl Default for Locked {
    fn default() -> Self {
        Self {
            attempts: AtomicUsize::new(0),
            written: AtomicUsize::new(0),
            fails: ErrorCode::TransactionConflict,
            held: AtomicBool::new(false),
        }
    }
}

impl McpLog for Locked {
    fn answer(&self, _: u64) -> Result<Option<McpAnswer>, CodedError> {
        Ok(None)
    }

    fn insert(&self, rows: &[McpCall], _: u64) -> Result<(), CodedError> {
        let attempt = self.attempts.fetch_add(1, Ordering::SeqCst) + 1;
        if self.held.load(Ordering::SeqCst)
            || attempt < 3
            || self.fails != ErrorCode::TransactionConflict
        {
            return Err(CodedError::new(self.fails));
        }
        self.written.fetch_add(rows.len(), Ordering::SeqCst);
        Ok(())
    }
    idle_log_methods!();
    fn state(&self) -> Result<McpState, CodedError> {
        Ok(McpState::default())
    }
}

/// A log whose switch takes long to read, as a catalog does that a scan or the pruning holds.
#[derive(Default)]
struct SlowState {
    reads: AtomicUsize,
}

impl McpLog for SlowState {
    fn answer(&self, _: u64) -> Result<Option<McpAnswer>, CodedError> {
        Ok(None)
    }

    fn insert(&self, _: &[McpCall], _: u64) -> Result<(), CodedError> {
        Ok(())
    }
    idle_log_methods!();
    fn state(&self) -> Result<McpState, CodedError> {
        if self.reads.fetch_add(1, Ordering::SeqCst) > 0 {
            std::thread::sleep(Duration::from_millis(300));
        }
        Ok(McpState::default())
    }
}

#[test]
fn a_secret_in_the_parameters_is_replaced_and_the_json_stays_valid() {
    let secret = "ghp_abcdefghijklmnopqrstuvwxyz0123456789";
    let mut secret_call = call("a::b");
    secret_call.client = format!("agent {secret}");
    secret_call.symbol = Some(format!("a::{secret}"));
    secret_call.params = Some(format!(
        "{{\"{secret}\":\"x\",\"query\":\"{secret}\",\"nested\":[{{\"token\":\"{secret}\"}}]}}"
    ));
    let kept = redacted(secret_call);
    let params = kept.params.unwrap();
    assert!(
        serde_json::from_str::<serde_json::Value>(&params).is_ok(),
        "the parameters are no JSON"
    );
    for text in [&params, &kept.client, kept.symbol.as_ref().unwrap()] {
        assert!(!text.contains("ghp_"), "a secret is left in a text");
    }
}

#[test]
fn parameters_that_grow_past_the_limit_or_are_no_json_are_replaced_by_their_length() {
    let mut big = call("a::b");
    big.params = Some(format!("{{\"a\":\"{}\"}}", "x".repeat(LOG_PARAMS_TEXT_MAX)));
    assert!(redacted(big).params.unwrap().len() <= LOG_PARAMS_TEXT_MAX);
    let mut broken = call("a::b");
    broken.params = Some(String::from(
        "{not json ghp_abcdefghijklmnopqrstuvwxyz0123456789",
    ));
    let params = redacted(broken).params.unwrap();
    assert!(
        !params.contains("ghp_") && params.contains(LOG_CHARS_KEY),
        "the text of broken parameters was kept"
    );
}
