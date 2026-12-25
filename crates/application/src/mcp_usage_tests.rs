use super::*;
use crate::ports::McpTransport;
use codeskimr_codes::ErrorCode;

const MINUTE: i64 = 60_000;

fn call(client: &str, at_ms: i64, tool: &str, bytes: u64) -> McpCall {
    McpCall {
        at_ms,
        client: client.to_owned(),
        transport: McpTransport::Stdio,
        tool: tool.to_owned(),
        project: Some(1),
        symbol: None,
        params: None,
        duration_ms: 10,
        response_bytes: bytes,
        result_count: None,
        snapshot: None,
        preliminary: false,
        stale: false,
        code: None,
        reason: None,
        answer: None,
    }
}

#[test]
fn a_pause_longer_than_the_gap_starts_a_new_session() {
    let calls = [
        call("a", 0, "get_context", 100),
        call("a", MINUTE, "find_usages", 100),
        call("a", 10 * MINUTE, "find_usages", 100),
    ];
    let found = sessions(&calls, MCP_SESSION_GAP_MS);
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].calls, 1);
    assert_eq!(found[1].calls, 2);
}

#[test]
fn clients_and_projects_have_sessions_of_their_own() {
    let mut other = call("a", 0, "get_context", 1);
    other.project = Some(2);
    let calls = [
        call("a", 0, "get_context", 1),
        call("b", 0, "get_context", 1),
        other,
    ];
    assert_eq!(sessions(&calls, MCP_SESSION_GAP_MS).len(), 3);
}

#[test]
fn the_order_of_the_rows_does_not_matter() {
    let calls = [call("a", MINUTE, "x", 1), call("a", 0, "x", 1)];
    let found = sessions(&calls, MCP_SESSION_GAP_MS);
    assert_eq!(
        (found.len(), found[0].first_ms, found[0].last_ms),
        (1, 0, MINUTE)
    );
}

#[test]
fn the_figures_add_up_and_name_the_tools_nobody_called() {
    let mut failed = call("a", 0, "find_usages", 300);
    failed.code = Some(ErrorCode::RequestInvalid);
    let calls = [
        call("a", 1, "get_context", 100),
        failed,
        call("a", 2, "get_context", 500),
    ];
    let report = usage(&calls, &["get_context", "find_usages", "rescan"]);
    assert_eq!(
        (report.calls, report.errors, report.error_per_mille),
        (3, 1, 333)
    );
    assert_eq!(report.response_bytes, 900);
    assert_eq!(report.approx_tokens, 225);
    assert_eq!(report.tools[0].tool, "get_context");
    assert_eq!(report.tools[0].median_bytes, 500);
    assert_eq!(report.never_called, vec!["rescan".to_owned()]);
}

#[test]
fn an_empty_log_gives_zeros_and_no_division() {
    let report = usage(&[], &["get_context"]);
    assert_eq!(
        (
            report.calls,
            report.error_per_mille,
            report.median_calls_per_session
        ),
        (0, 0, 0)
    );
    assert_eq!(report.never_called, vec!["get_context".to_owned()]);
}

#[test]
fn the_shares_of_preliminary_and_stale_answers_are_counted_in_all_and_per_session() {
    let mut first = call("a", 0, "find_usages", 100);
    first.preliminary = true;
    let mut second = call("a", MINUTE, "find_usages", 100);
    second.preliminary = true;
    second.stale = true;
    let calls = [
        first,
        second,
        call("a", 2 * MINUTE, "get_symbol", 100),
        call("b", 0, "get_symbol", 100),
    ];
    let report = usage(&calls, &[]);
    assert_eq!((report.preliminary, report.preliminary_per_mille), (2, 500));
    assert_eq!((report.stale, report.stale_per_mille), (1, 250));
    let session = report.sessions.iter().find(|s| s.client == "a").unwrap();
    assert_eq!((session.preliminary, session.stale), (2, 1));
    assert_eq!(usage(&[], &[]).preliminary_per_mille, 0);
}

#[test]
fn the_newest_reason_of_a_failed_call_is_named_per_tool() {
    let failed = |at_ms, reason: &str| {
        let mut one = call("a", at_ms, "get_context", 10);
        one.code = Some(ErrorCode::ToolArgumentsInvalid);
        one.reason = Some(reason.to_owned());
        one
    };
    let calls = [
        failed(5, "newest"),
        failed(1, "oldest"),
        call("a", 9, "get_context", 10),
    ];
    assert_eq!(
        usage(&calls, &[]).tools[0].last_reason.as_deref(),
        Some("newest")
    );
    assert_eq!(usage(&calls[2..], &[]).tools[0].last_reason, None);
}

#[test]
fn the_codes_of_the_failed_calls_are_counted_per_tool_with_the_most_frequent_first() {
    let failed = |code| {
        let mut one = call("a", 0, "get_context", 10);
        one.code = Some(code);
        one
    };
    let calls = [
        failed(ErrorCode::ToolArgumentsInvalid),
        failed(ErrorCode::SymbolNotFound),
        failed(ErrorCode::SymbolNotFound),
        call("a", 0, "get_context", 10),
    ];
    let report = usage(&calls, &[]);
    let tool = &report.tools[0];
    assert_eq!(tool.errors, 3);
    assert_eq!(
        tool.error_codes,
        vec![
            (ErrorCode::SymbolNotFound.id().to_owned(), 2),
            (ErrorCode::ToolArgumentsInvalid.id().to_owned(), 1),
        ]
    );
}

#[test]
fn a_tool_without_a_failed_call_lists_no_code() {
    let report = usage(&[call("a", 0, "get_context", 10)], &[]);
    assert_eq!(report.tools[0].error_codes, Vec::<(String, u64)>::new());
}
