//! `codeskimr mcp-stats` over a log that holds calls: the text and the JSON it prints.

use codeskimr_application::config::Config;
use codeskimr_application::ports::{McpCall, McpLog, McpTransport};
use codeskimr_cli::{GlobalOptions, McpStatsArgs};
use codeskimr_codes::ErrorCode;
use codeskimr_i18n::Messages;
use serde_json::Value;

use crate::annotations_cli::Surroundings;
use crate::mcp_http_tests::locations;
use crate::mcp_stats_cli::run_mcp_stats;
use crate::wiring::open_store;

const BUSY_MS: u64 = 1_000;

fn call(tool: &str, at_ms: i64, code: Option<ErrorCode>) -> McpCall {
    McpCall {
        at_ms,
        client: String::from("claude-code 2.1"),
        transport: McpTransport::Stdio,
        tool: tool.to_owned(),
        project: Some(1),
        symbol: None,
        params: None,
        duration_ms: 5,
        response_bytes: 400,
        result_count: None,
        snapshot: None,
        preliminary: false,
        stale: false,
        code,
        reason: None,
        answer: None,
    }
}

fn run(calls: &[McpCall], args: &McpStatsArgs, language: &str) -> String {
    let root = tempfile::tempdir().unwrap();
    let data = locations(&root.path().join("data"));
    let global = GlobalOptions::default();
    let store = open_store(&data, &Config::defaults().unwrap()).unwrap();
    if !calls.is_empty() {
        store.insert(calls, BUSY_MS).unwrap();
    }
    drop(store);
    let messages = Messages::load().unwrap();
    let around = Surroundings {
        global: &global,
        locations: &data,
        messages: &messages,
        language,
    };
    run_mcp_stats(args, &around).unwrap()
}

#[test]
fn an_empty_log_says_so() {
    let text = run(&[], &McpStatsArgs::default(), "en");
    assert_eq!(text, "No calls in the MCP log.");
}

#[test]
fn the_text_names_the_figures_and_the_tools_nobody_called() {
    let calls = [
        call("find_usages", 1_000, None),
        call(
            "find_usages",
            2_000,
            Some(ErrorCode::UnexpectedInternalError),
        ),
        call("impact_of_change", 3_000, None),
    ];
    let text = run(&calls, &McpStatsArgs::default(), "en");
    assert!(text.contains("3 calls in one session"), "{text}");
    assert!(text.contains("1 failed (33.3 %)"), "{text}");
    assert!(text.contains("find_usages: 2 calls, 1 failed"), "{text}");
    assert!(text.contains("Never called: "), "{text}");
    assert!(!text.contains("Never called: find_usages"), "{text}");
    assert!(text.contains("Tool list: "), "{text}");
    let german = run(&calls, &McpStatsArgs::default(), "de");
    assert!(german.contains("3 Aufrufe in einer Sitzung"), "{german}");
}

/// The English JSON answer of the command for these calls.
fn json_answer(calls: &[McpCall], args: &McpStatsArgs) -> Value {
    serde_json::from_str(&run(calls, args, "en")).unwrap()
}

/// The JSON answer with the filter `args`, which must keep exactly one call: its first tool.
fn only_tool_of(calls: &[McpCall], args: McpStatsArgs) -> String {
    let answer = json_answer(calls, &McpStatsArgs { json: true, ..args });
    assert_eq!(answer["calls"], 1, "{answer}");
    answer["tools"][0]["tool"].as_str().unwrap().to_owned()
}

#[test]
fn the_json_has_the_answer_of_the_command_and_the_filters_narrow_it() {
    let calls = [
        call("find_usages", 1_000, None),
        call("impact_of_change", 2_000, None),
    ];
    let args = McpStatsArgs {
        tool: Some(String::from("find_usages")),
        ..McpStatsArgs::default()
    };
    assert_eq!(only_tool_of(&calls, args), "find_usages");
    let all = json_answer(
        &calls,
        &McpStatsArgs {
            json: true,
            ..McpStatsArgs::default()
        },
    );
    assert!(all["tool_list_bytes"].as_u64().unwrap() > 0, "{all}");
}

#[test]
fn a_tool_with_failed_calls_names_their_codes_and_the_json_lists_them() {
    let calls = [
        call("get_context", 1_000, Some(ErrorCode::SymbolNotFound)),
        call("get_context", 2_000, Some(ErrorCode::SymbolNotFound)),
        call("get_context", 3_000, Some(ErrorCode::ToolArgumentsInvalid)),
        call("find_usages", 4_000, None),
    ];
    let text = run(&calls, &McpStatsArgs::default(), "en");
    assert!(
        text.contains("get_context failed with: MCP-202 x 2, MCP-101 x 1"),
        "{text}"
    );
    assert!(!text.contains("find_usages failed with"), "{text}");
    let german = run(&calls, &McpStatsArgs::default(), "de");
    assert!(
        german.contains("get_context schlug fehl mit: MCP-202 x 2"),
        "{german}"
    );
    let json = McpStatsArgs {
        json: true,
        ..McpStatsArgs::default()
    };
    let answer = json_answer(&calls, &json);
    assert_eq!(
        answer["tools"][0]["error_codes"][0]["code"], "MCP-202",
        "{answer}"
    );
    assert_eq!(answer["tools"][0]["error_codes"][0]["count"], 2, "{answer}");
}

#[test]
fn since_days_leaves_out_the_older_calls() {
    let now: i64 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis()
        .try_into()
        .unwrap();
    let day = 86_400_000;
    let calls = [
        call("find_usages", now - 3 * day, None),
        call("impact_of_change", now - 1_000, None),
    ];
    let args = McpStatsArgs {
        since_days: Some(1),
        ..McpStatsArgs::default()
    };
    assert_eq!(only_tool_of(&calls, args), "impact_of_change");
}
