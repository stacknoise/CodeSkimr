use std::num::NonZeroU32;

use codeskimr_application::ports::{McpLogFilter, McpLogLevel, McpTransport};
use codeskimr_storage::SqliteStore;

use super::*;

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
        code: None,
    }
}

fn store() -> Arc<SqliteStore> {
    Arc::new(SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap())
}

#[test]
fn recorded_calls_reach_the_catalog_after_close_and_a_secret_in_a_parameter_does_not() {
    let store = store();
    let recorder = McpRecorder::start(store.clone());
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
    assert!(!params.contains("ghp_"), "{params}");
    assert!(params.contains("redacted"), "{params}");
}

#[test]
fn a_call_after_close_is_dropped_without_failing() {
    let store = store();
    let recorder = McpRecorder::start(store.clone());
    recorder.close();
    recorder.record(call("a::b"));
    assert_eq!(store.stats().unwrap().rows, 0);
}

#[test]
fn the_switch_is_read_from_the_catalog_and_cached() {
    let store = store();
    let recorder = McpRecorder::start_with(store.clone(), Duration::from_secs(3_600));
    assert_eq!(recorder.state(), McpState::default());
    let off = McpState {
        enabled: false,
        level: McpLogLevel::Off,
        ..McpState::default()
    };
    store.set_state(off).unwrap();
    // Still cached: the change is seen after the cache time only.
    assert_eq!(recorder.state(), McpState::default());
    let uncached = McpRecorder::start_with(store, Duration::ZERO);
    assert_eq!(uncached.state(), off);
    recorder.close();
    uncached.close();
}
