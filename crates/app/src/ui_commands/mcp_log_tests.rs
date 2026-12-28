use std::num::NonZeroU32;

use codeskimr_application::ports::{McpCall, McpLogLevel, McpTransport};
use codeskimr_application::registry::CommandExt;
use codeskimr_codes::Coded;
use codeskimr_storage::SqliteStore;

use codeskimr_screens::mcp_settings::{McpLogSettings, McpLogSettingsSet, McpSettingsInput};

use super::*;
use crate::principal;

/// What the log keeps in these tests.
fn test_limits() -> codeskimr_application::ports::McpLogKeepSource {
    Arc::new(|| codeskimr_application::ports::McpLogLimits {
        keep_ms: 604_800_000,
        keep_count: 10_000,
        keep_bytes: 67_108_864,
    })
}

fn store() -> Arc<SqliteStore> {
    Arc::new(SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap())
}

fn call(tool: &str, code: Option<ErrorCode>) -> McpCall {
    McpCall {
        at_ms: 1_000,
        client: String::from("claude-code 2.1"),
        transport: McpTransport::Stdio,
        tool: String::from(tool),
        project: Some(1),
        symbol: Some(String::from("a::b")),
        params: Some(String::from("{\"depth\":2}")),
        duration_ms: 38,
        response_bytes: 4_100,
        result_count: Some(14),
        snapshot: Some(212),
        preliminary: false,
        stale: false,
        code,
        reason: None,
        answer: None,
    }
}

#[test]
fn the_list_shows_the_calls_with_their_parameters_as_json_and_narrows_by_filter() {
    let store = store();
    store
        .insert(
            &[
                call("get_symbol", None),
                call("find_usages", Some(ErrorCode::SymbolNotFound)),
            ],
            50,
        )
        .unwrap();
    let list = McpLogList { log: store };
    let who = principal::resolve();
    let all = list.run(&who, McpLogListInput::default()).unwrap();
    assert_eq!(all.calls.len(), 2);
    assert_eq!(all.calls[0].tool, "find_usages");
    assert_eq!(all.calls[0].code, Some("MCP-202"));
    assert_eq!(all.calls[0].params.as_ref().unwrap()["depth"], 2);
    let errors = McpLogListInput {
        errors_only: true,
        limit: Some(5),
        ..McpLogListInput::default()
    };
    assert_eq!(list.run(&who, errors).unwrap().calls.len(), 1);
}

#[test]
fn the_switch_and_the_level_change_only_what_is_given_and_a_wrong_level_is_refused() {
    let store = store();
    let set = McpLogSettingsSet {
        log: store.clone(),
        keep: test_limits(),
    };
    let who = principal::resolve();
    let off = McpSettingsInput {
        http: Some(false),
        level: Some(String::from("metadata")),
        ..McpSettingsInput::default()
    };
    let answer = set.run(&who, off).unwrap();
    assert_eq!(
        (answer.enabled, answer.stdio, answer.http, answer.level),
        (true, true, false, "metadata")
    );
    assert_eq!(store.state().unwrap().level, McpLogLevel::Metadata);
    let wrong = McpSettingsInput {
        level: Some(String::from("everything")),
        ..McpSettingsInput::default()
    };
    assert_eq!(
        set.run(&who, wrong).unwrap_err().code(),
        ErrorCode::RequestInvalid
    );
    let shown = McpLogSettings {
        log: store,
        keep: test_limits(),
    }
    .run(&who, ())
    .unwrap();
    assert_eq!((shown.http, shown.levels.len()), (false, 4));
}

#[test]
fn clear_says_how_many_calls_went_and_export_holds_them_all() {
    let store = store();
    store
        .insert(&[call("get_symbol", None), call("get_symbol", None)], 50)
        .unwrap();
    let who = principal::resolve();
    let exported = McpLogExport { log: store.clone() }.run(&who, ()).unwrap();
    assert_eq!(exported.calls.len(), 2);
    let cleared = McpLogClear { log: store.clone() }.run(&who, ()).unwrap();
    assert_eq!(cleared.cleared, 2);
    assert_eq!(store.stats().unwrap().rows, 0);
}

#[test]
fn the_whole_limit_is_what_the_log_holds_and_an_empty_log_exports_nothing() {
    let store = store();
    let who = principal::resolve();
    assert_eq!(store.whole_limit().unwrap(), 0);
    let empty = McpLogExport { log: store.clone() }.run(&who, ()).unwrap();
    assert_eq!(empty.calls.len(), 0);
    store
        .insert(&[call("get_symbol", None), call("find_usages", None)], 50)
        .unwrap();
    assert_eq!(store.whole_limit().unwrap(), 2);
}

#[test]
fn the_rights_are_checked_before_anything_is_read_or_changed() {
    let store = store();
    let reader = principal::reader();
    let denied = McpLogList { log: store.clone() }
        .run(&reader, McpLogListInput::default())
        .unwrap_err();
    assert_eq!(denied.code(), ErrorCode::PermissionDenied);
    let export = McpLogExport { log: store.clone() }
        .run(&reader, ())
        .unwrap_err();
    assert_eq!(export.code(), ErrorCode::PermissionDenied);
    let set = McpLogSettingsSet {
        log: store.clone(),
        keep: test_limits(),
    }
    .run(&reader, McpSettingsInput::default())
    .unwrap_err();
    assert_eq!(set.code(), ErrorCode::PermissionDenied);
    assert!(
        McpLogSettings {
            log: store,
            keep: test_limits()
        }
        .run(&reader, ())
        .is_ok()
    );
}

#[test]
fn a_secret_of_a_call_is_in_neither_the_list_nor_the_export_nor_the_settings() {
    use crate::mcp_recorder::McpRecorder;
    use codeskimr_application::ports::McpObserver;

    let secret = "ghp_abcdefghijklmnopqrstuvwxyz0123456789";
    let store = store();
    let recorder = McpRecorder::start(store.clone(), test_limits());
    let mut leaky = call("search_symbols", None);
    leaky.client = format!("agent {secret}");
    leaky.symbol = Some(format!("a::{secret}"));
    leaky.params = Some(format!(
        "{{\"query\":\"{secret}\",\"nested\":{{\"{secret}\":[\"{secret}\"]}}}}"
    ));
    leaky.at_ms = crate::job_mirror::now_ms();
    recorder.record(leaky);
    recorder.close();
    let who = principal::resolve();
    let list = McpLogList { log: store.clone() }
        .run(&who, McpLogListInput::default())
        .unwrap();
    let export = McpLogExport { log: store.clone() }.run(&who, ()).unwrap();
    let settings = McpLogSettings {
        log: store,
        keep: test_limits(),
    }
    .run(&who, ())
    .unwrap();
    assert_eq!(list.calls.len(), 1);
    for (name, text) in [
        ("list", serde_json::to_string(&list).unwrap()),
        ("export", serde_json::to_string(&export).unwrap()),
        ("settings", serde_json::to_string(&settings).unwrap()),
    ] {
        assert!(!text.contains("ghp_"), "secret in {name}");
    }
}

#[test]
fn the_list_sorts_before_the_cut_and_refuses_an_unknown_column() {
    use codeskimr_application::mcp_log_input::McpLogSortInput;
    let store = store();
    let mut slow = call("slow_tool", None);
    slow.duration_ms = 900;
    store
        .insert(&[slow, call("find_usages", None)], 50)
        .unwrap();
    let list = McpLogList { log: store };
    let who = principal::resolve();
    let sorted = |column: &str| McpLogListInput {
        sort: Some(McpLogSortInput {
            column: column.to_owned(),
            descending: true,
        }),
        limit: Some(1),
        ..McpLogListInput::default()
    };
    let slowest = list.run(&who, sorted("duration")).unwrap();
    let refused = list.run(&who, sorted("nonsense"));
    assert_eq!(
        (
            slowest.calls[0].tool.as_str(),
            slowest.matching,
            slowest.tools,
            refused.is_err(),
        ),
        (
            "slow_tool",
            2,
            vec!["find_usages".to_owned(), "slow_tool".to_owned()],
            true
        )
    );
}

fn stats_command(store: &Arc<SqliteStore>) -> codeskimr_screens::mcp_usage::McpLogStats {
    let overview =
        codeskimr_mcp::tool_overview(&codeskimr_i18n::Messages::load().unwrap()).unwrap();
    codeskimr_screens::mcp_usage::McpLogStats {
        log: store.clone(),
        overview,
    }
}

#[test]
fn the_usage_figures_add_the_calls_up_without_their_parameters() {
    use codeskimr_screens::mcp_usage::McpStatsInput;

    let store = store();
    let mut first = call("get_context", None);
    first.symbol = Some(String::from("secret_name"));
    first.response_bytes = 400;
    let mut second = call("find_usages", None);
    second.at_ms = 2_000;
    second.response_bytes = 800;
    store.insert(&[first, second], 0).unwrap();
    let report = stats_command(&store)
        .run(&principal::reader(), McpStatsInput::default())
        .unwrap();
    assert_eq!(
        (report.calls, report.sessions_total, report.response_bytes),
        (2, 1, 1_200)
    );
    assert_eq!(report.approx_tokens, 300);
    assert!(report.tools_offered > 0 && report.tool_list_bytes > 0);
    assert!(
        !serde_json::to_string(&report)
            .unwrap()
            .contains("secret_name")
    );
    let narrowed = McpStatsInput {
        tool: Some(String::from("get_context")),
        ..McpStatsInput::default()
    };
    let one = stats_command(&store)
        .run(&principal::reader(), narrowed)
        .unwrap();
    assert_eq!(one.calls, 1);
}

#[test]
fn the_settings_show_what_the_source_says_at_the_time_of_the_question() {
    let store = store();
    let days = Arc::new(std::sync::atomic::AtomicU32::new(3));
    let seen = days.clone();
    let keep: codeskimr_application::ports::McpLogKeepSource =
        Arc::new(move || codeskimr_application::ports::McpLogLimits {
            keep_ms: i64::from(seen.load(std::sync::atomic::Ordering::SeqCst)) * 86_400_000,
            keep_count: 5,
            keep_bytes: 1_048_576,
        });
    let who = principal::resolve();
    let settings = McpLogSettings { log: store, keep };
    let first = settings.run(&who, ()).unwrap();
    assert_eq!(
        (first.keep_ms, first.keep_count, first.keep_bytes),
        (3 * 86_400_000, 5, 1_048_576)
    );
    days.store(9, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(settings.run(&who, ()).unwrap().keep_ms, 9 * 86_400_000);
}
