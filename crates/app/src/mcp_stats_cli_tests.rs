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

#[test]
fn the_json_has_the_answer_of_the_command_and_the_filters_narrow_it() {
    let calls = [
        call("find_usages", 1_000, None),
        call("impact_of_change", 2_000, None),
    ];
    let args = McpStatsArgs {
        tool: Some(String::from("find_usages")),
        json: true,
        ..McpStatsArgs::default()
    };
    let answer: Value = serde_json::from_str(&run(&calls, &args, "en")).unwrap();
    assert_eq!(answer["calls"], 1, "{answer}");
    assert_eq!(answer["tools"][0]["tool"], "find_usages", "{answer}");
    assert!(answer["tool_list_bytes"].as_u64().unwrap() > 0, "{answer}");
}
