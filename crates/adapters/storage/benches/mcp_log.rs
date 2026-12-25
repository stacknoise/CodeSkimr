//! Benchmark of the MCP call log (ADR 0131): the batch the writer thread inserts and the page the
//! UI reads, on a log that is full. The call itself only hands its row to a queue; what the log
//! costs the catalog is what the writer pays here, and it must not grow unnoticed.

use std::hint::black_box;
use std::num::NonZeroU32;
use std::process::ExitCode;

use codeskimr_application::ports::{McpCall, McpLog, McpLogFilter, McpTransport};
use codeskimr_storage::SqliteStore;
use criterion::Criterion;

/// Rows the writer inserts at once (`MCP_LOG_BATCH`).
const BATCH: u64 = 64;
/// Rows of a full log of the benchmark.
const FULL: u64 = 10_000;
/// Rows of the page the UI asks for.
const PAGE: u32 = 200;
/// The busy timeout of the writer in milliseconds.
const BUSY_MS: u64 = 50;
/// Start of the log in milliseconds, far inside the retention.
const NOW_MS: i64 = 4_000_000_000_000;

fn call(index: u64) -> McpCall {
    McpCall {
        at_ms: NOW_MS + i64::try_from(index).unwrap_or_default(),
        client: String::from("claude-code 2.1"),
        transport: McpTransport::Stdio,
        tool: String::from("find_usages"),
        project: Some(1),
        symbol: Some(format!("crates::mcp::item{index}")),
        params: Some(String::from(
            "{\"depth\":2,\"symbol\":\"crates::mcp::item\"}",
        )),
        duration_ms: 12,
        response_bytes: 4_096,
        result_count: Some(7),
        snapshot: Some(1),
        preliminary: false,
        stale: false,
        code: None,
        reason: None,
        answer: None,
    }
}

fn batch(from: u64) -> Vec<McpCall> {
    (from..from + BATCH).map(call).collect()
}

fn queries(c: &mut Criterion) -> Option<()> {
    let store = SqliteStore::open_in_memory(NonZeroU32::MIN).ok()?;
    for start in (0..FULL).step_by(usize::try_from(BATCH).ok()?) {
        store.insert(&batch(start), BUSY_MS).ok()?;
    }
    let mut group = c.benchmark_group("mcp_log");
    group.bench_function("insert_batch_64", |b| {
        let mut from = FULL;
        b.iter(|| {
            from += BATCH;
            black_box(store.insert(&batch(from), BUSY_MS).ok())
        });
    });
    let page = McpLogFilter {
        limit: PAGE,
        ..McpLogFilter::default()
    };
    group.bench_function("list_page_200", |b| {
        b.iter(|| black_box(store.list(&page).ok()));
    });
    group.finish();
    Some(())
}

/// Runs the queries with the command line of criterion; a failed set-up is the exit code.
fn main() -> ExitCode {
    let mut criterion = Criterion::default().configure_from_args();
    if queries(&mut criterion).is_none() {
        return ExitCode::FAILURE;
    }
    criterion.final_summary();
    ExitCode::SUCCESS
}
