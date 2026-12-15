use std::num::NonZeroU32;
use std::sync::Arc;

use codeskimr_application::mcp_log_input::McpLogListInput;
use codeskimr_application::ports::{McpCall, McpLog, McpTransport};
use codeskimr_application::registry::CommandExt;
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_i18n::Messages;
use codeskimr_storage::SqliteStore;

use super::McpLogStats;
use crate::principal;

fn call(at_ms: i64, tool: &str, bytes: u64) -> McpCall {
    McpCall {
        at_ms,
        client: "agent".to_owned(),
        transport: McpTransport::Stdio,
        tool: tool.to_owned(),
        project: Some(1),
        symbol: Some("secret_name".to_owned()),
        params: Some("{\"symbol\":\"secret_name\"}".to_owned()),
        duration_ms: 5,
        response_bytes: bytes,
        result_count: None,
        snapshot: None,
        code: None,
    }
}

fn command() -> (McpLogStats, Arc<SqliteStore>) {
    let store = Arc::new(SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap());
    let overview = codeskimr_mcp::tool_overview(&Messages::load().unwrap()).unwrap();
    let stats = McpLogStats {
        log: store.clone(),
        overview,
    };
    (stats, store)
}

#[test]
fn the_calls_of_the_log_are_added_up_without_their_parameters() {
    let (stats, store) = command();
    store
        .insert(
            &[
                call(1_000, "get_context", 400),
                call(2_000, "find_usages", 800),
            ],
            0,
        )
        .unwrap();
    let report = stats
        .run(&principal::reader(), McpLogListInput::default())
        .unwrap();
    assert_eq!(
        (report.calls, report.sessions_total, report.response_bytes),
        (2, 1, 1_200)
    );
    assert_eq!(report.approx_tokens, 300);
    assert!(report.tools_offered > 0 && report.tool_list_bytes > 0);
    assert!(report.never_called.iter().all(|tool| tool != "get_context"));
    let text = serde_json::to_string(&report).unwrap();
    assert!(!text.contains("secret_name"));
}

#[test]
fn a_sort_column_that_does_not_exist_is_refused() {
    let (stats, _store) = command();
    let input = McpLogListInput {
        sort: Some(codeskimr_application::mcp_log_input::McpLogSortInput {
            column: "nonsense".to_owned(),
            descending: false,
        }),
        ..McpLogListInput::default()
    };
    let refused = stats.run(&principal::reader(), input).unwrap_err();
    assert_eq!(refused.code(), ErrorCode::RequestInvalid);
}
