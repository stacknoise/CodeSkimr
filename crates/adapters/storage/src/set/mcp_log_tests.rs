use std::num::NonZeroU32;

use codeskimr_application::ports::{
    McpCall, McpLog, McpLogColumn, McpLogFilter, McpLogLevel, McpLogLimits, McpLogSort, McpState,
    McpTransport,
};
use codeskimr_codes::ErrorCode;

use super::SqliteStore;

fn store() -> SqliteStore {
    SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap()
}

fn call(at_ms: i64, tool: &str, symbol: Option<&str>) -> McpCall {
    McpCall {
        at_ms,
        client: String::from("claude-code 2.1"),
        transport: McpTransport::Stdio,
        tool: String::from(tool),
        project: Some(1),
        symbol: symbol.map(String::from),
        params: Some(String::from("{\"depth\":2}")),
        duration_ms: 38,
        response_bytes: 4_100,
        result_count: Some(14),
        snapshot: Some(212),
        preliminary: false,
        stale: false,
        code: None,
    }
}

fn newest(limit: u32) -> McpLogFilter {
    McpLogFilter {
        limit,
        ..McpLogFilter::default()
    }
}

#[test]
fn a_call_is_written_and_read_back_newest_first() {
    let store = store();
    let mut failed = call(2_000, "find_usages", Some("a::b"));
    failed.code = Some(ErrorCode::SymbolNotFound);
    store
        .insert(&[call(1_000, "get_symbol", None), failed.clone()], 50)
        .unwrap();
    let rows = store.list(&newest(10)).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].call, failed);
    assert_eq!(rows[1].call.tool, "get_symbol");
    assert!(rows[0].id > rows[1].id);
}

#[test]
fn the_filter_narrows_by_tool_errors_time_and_text() {
    let store = store();
    let mut failed = call(3_000, "find_usages", Some("codeskimr::Nope"));
    failed.code = Some(ErrorCode::SymbolNotFound);
    store
        .insert(
            &[
                call(1_000, "get_symbol", Some("codeskimr::Tools")),
                call(2_000, "find_usages", Some("codeskimr::Tools")),
                failed,
            ],
            50,
        )
        .unwrap();
    let tool = McpLogFilter {
        tool: Some(String::from("find_usages")),
        ..newest(10)
    };
    assert_eq!(store.list(&tool).unwrap().len(), 2);
    let errors = McpLogFilter {
        errors_only: true,
        ..newest(10)
    };
    assert_eq!(store.list(&errors).unwrap().len(), 1);
    let since = McpLogFilter {
        since_ms: Some(2_000),
        ..newest(10)
    };
    assert_eq!(store.list(&since).unwrap().len(), 2);
    let search = McpLogFilter {
        search: Some(String::from("NOPE")),
        ..newest(10)
    };
    assert_eq!(store.list(&search).unwrap().len(), 1);
    assert_eq!(store.list(&newest(1)).unwrap().len(), 1);
}

#[test]
fn prune_forgets_old_rows_then_the_oldest_beyond_count_and_bytes() {
    let store = store();
    let calls: Vec<McpCall> = (0..5)
        .map(|n| call(1_000 * n, "get_symbol", None))
        .collect();
    store.insert(&calls, 50).unwrap();
    let limits = McpLogLimits {
        keep_ms: 3_500,
        keep_count: 10,
        keep_bytes: u64::MAX >> 1,
    };
    store.prune(5_000, &limits, 50).unwrap();
    assert_eq!(store.stats().unwrap().rows, 3);
    let count = McpLogLimits {
        keep_count: 2,
        ..limits
    };
    store.prune(5_000, &count, 50).unwrap();
    assert_eq!(store.stats().unwrap().rows, 2);
    let one_row = store.stats().unwrap().bytes / 2;
    let bytes = McpLogLimits {
        keep_bytes: one_row,
        ..limits
    };
    store.prune(5_000, &bytes, 50).unwrap();
    let rows = store.list(&newest(10)).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].call.at_ms, 4_000);
}

#[test]
fn clear_deletes_every_row_and_says_how_many() {
    let store = store();
    store
        .insert(
            &[call(1, "get_symbol", None), call(2, "get_symbol", None)],
            50,
        )
        .unwrap();
    assert_eq!(store.clear().unwrap(), 2);
    assert_eq!(store.stats().unwrap().rows, 0);
}

#[test]
fn the_state_is_on_until_written_and_comes_back_as_written() {
    let store = store();
    assert_eq!(store.state().unwrap(), McpState::default());
    let off = McpState {
        enabled: true,
        stdio: false,
        http: true,
        level: McpLogLevel::Metadata,
    };
    store.set_state(off).unwrap();
    assert_eq!(store.state().unwrap(), off);
    assert!(!off.allows(McpTransport::Stdio));
    assert!(off.allows(McpTransport::Http));
}

fn slow(at_ms: i64, tool: &str, duration_ms: u64) -> McpCall {
    McpCall {
        duration_ms,
        ..call(at_ms, tool, None)
    }
}

fn by_duration(descending: bool, limit: u32, tool: Option<&str>) -> McpLogFilter {
    McpLogFilter {
        tool: tool.map(String::from),
        sort: Some(McpLogSort {
            column: McpLogColumn::Duration,
            descending,
        }),
        limit,
        ..McpLogFilter::default()
    }
}

fn tools_of(store: &SqliteStore, filter: &McpLogFilter) -> Vec<String> {
    store
        .list(filter)
        .unwrap()
        .into_iter()
        .map(|row| row.call.tool)
        .collect()
}

#[test]
fn a_sort_is_applied_before_the_cut() {
    let store = store();
    let calls = [
        slow(1_000, "slowest", 900),
        slow(2_000, "quick", 5),
        slow(3_000, "middle", 50),
        slow(4_000, "other", 7),
    ];
    store.insert(&calls, 50).unwrap();
    assert_eq!(
        (
            tools_of(&store, &by_duration(true, 2, None)),
            tools_of(&store, &by_duration(false, 1, None)),
            tools_of(&store, &by_duration(false, 10, Some("middle"))),
        ),
        (
            vec!["slowest".to_owned(), "middle".to_owned()],
            vec!["quick".to_owned()],
            vec!["middle".to_owned()],
        )
    );
}

#[test]
fn the_choices_cover_the_whole_log_and_the_count_the_filter() {
    let store = store();
    store
        .insert(&[slow(1_000, "quick", 5), slow(2_000, "middle", 50)], 50)
        .unwrap();
    let choices = store.choices(&by_duration(true, 1, Some("quick"))).unwrap();
    assert_eq!(
        (choices.matching, choices.tools),
        (1, vec!["middle".to_owned(), "quick".to_owned()])
    );
}

#[test]
fn the_flags_of_an_answer_survive_the_log() {
    let store = store();
    let mut flagged = call(1_000, "find_usages", None);
    flagged.preliminary = true;
    flagged.stale = true;
    store.insert(&[flagged.clone()], 50).unwrap();
    assert_eq!(store.list(&newest(1)).unwrap()[0].call, flagged);
}

#[test]
fn a_catalog_from_before_the_flags_gets_the_columns_and_keeps_its_calls() {
    let folder = std::env::temp_dir().join(format!("codeskimr-mcp-flags-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("catalog.db");
    {
        let old = rusqlite::Connection::open(&path).unwrap();
        old.execute_batch(
            "CREATE TABLE mcp_calls (id INTEGER PRIMARY KEY AUTOINCREMENT, at INTEGER NOT NULL, \
             client TEXT NOT NULL, transport TEXT NOT NULL, tool TEXT NOT NULL, project INTEGER, \
             symbol TEXT, params TEXT, duration_ms INTEGER NOT NULL, response_bytes INTEGER NOT NULL, \
             result_count INTEGER, snapshot INTEGER, code TEXT, bytes INTEGER NOT NULL) STRICT; \
             INSERT INTO mcp_calls (at, client, transport, tool, duration_ms, response_bytes, bytes) \
             VALUES (5, 'c', 'stdio', 'get_symbol', 1, 2, 3);",
        )
        .unwrap();
    }
    let store = SqliteStore::open(&path, NonZeroU32::MIN).unwrap();
    let rows = store.list(&newest(10)).unwrap();
    assert_eq!(rows.len(), 1);
    assert!(!rows[0].call.preliminary && !rows[0].call.stale);
    let mut flagged = call(9, "find_usages", None);
    flagged.stale = true;
    store.insert(&[flagged], 50).unwrap();
    drop(store);
    // A second open finds the columns there and changes nothing.
    let again = SqliteStore::open(&path, NonZeroU32::MIN).unwrap();
    assert_eq!(again.list(&newest(10)).unwrap().len(), 2);
    drop(again);
    std::fs::remove_dir_all(&folder).unwrap();
}
