use serde_json::json;

use super::*;

fn args(value: &Value) -> JsonObject {
    value.as_object().unwrap().clone()
}

#[test]
fn the_short_level_keeps_names_and_numbers_and_replaces_a_snippet_by_its_length() {
    let arguments = args(&json!({
        "symbol": "a::b",
        "project": "7",
        "depth": 2,
        "snippet": "fn latest() {}",
        "query": "x".repeat(200),
        "paths": ["crates/mcp"]
    }));
    let shaped = shape(McpLogLevel::ParamsShort, Some(&arguments));
    assert_eq!(
        (shaped.project, shaped.symbol.as_deref()),
        (Some(7), Some("a::b"))
    );
    let params: Value = serde_json::from_str(&shaped.params.unwrap()).unwrap();
    assert_eq!(params["depth"], 2);
    assert_eq!(params["snippet"], json!({ "chars": 14 }));
    assert_eq!(params["query"], json!({ "chars": 200 }));
    assert_eq!(params["paths"], json!(["crates/mcp"]));
}

#[test]
fn the_metadata_level_keeps_the_project_and_the_symbol_only() {
    let arguments = args(&json!({ "symbol": "a::b", "project": 3, "snippet": "secret" }));
    let shaped = shape(McpLogLevel::Metadata, Some(&arguments));
    assert_eq!(
        shaped,
        Shaped {
            project: Some(3),
            symbol: Some(String::from("a::b")),
            params: None
        }
    );
}

#[test]
fn the_full_level_keeps_text_that_fits_the_row_and_replaces_what_does_not() {
    let fits = args(&json!({ "snippet": "é".repeat(LOG_PARAMS_TEXT_MAX / 4) }));
    let shaped = shape(McpLogLevel::ParamsFull, Some(&fits));
    let params: Value = serde_json::from_str(&shaped.params.unwrap()).unwrap();
    assert!(params["snippet"].as_str().unwrap().starts_with('é'));
    let too_long = args(&json!({ "snippet": "é".repeat(LOG_PARAMS_TEXT_MAX) }));
    let params = shape(McpLogLevel::ParamsFull, Some(&too_long))
        .params
        .unwrap();
    assert!(params.len() <= LOG_PARAMS_TEXT_MAX);
    let value: Value = serde_json::from_str(&params).unwrap();
    assert!(value[LOG_CHARS_KEY].as_u64().unwrap() > 0);
}

#[test]
fn a_pasted_stack_trace_is_logged_as_its_length_at_every_level() {
    let arguments = args(&json!({ "text": "   at Secret.Name.Run()", "language": "csharp" }));
    for level in [McpLogLevel::ParamsShort, McpLogLevel::ParamsFull] {
        let shaped = shape_of_call(TOOL_TRACE_TO_CODE, level, Some(&arguments));
        let params: Value = serde_json::from_str(&shaped.params.unwrap()).unwrap();
        assert_eq!(params["text"], json!({ "chars": 23 }));
        assert_eq!(params["language"], "csharp");
    }
}

#[test]
fn the_parameters_of_a_row_are_bounded_in_all_not_only_per_text() {
    let many = (0..40)
        .map(|index| {
            (
                format!("key{index}"),
                json!("é".repeat(LOG_PARAMS_TEXT_MAX / 4)),
            )
        })
        .collect::<serde_json::Map<String, Value>>();
    let shaped = shape(McpLogLevel::ParamsFull, Some(&many));
    let params = shaped.params.unwrap();
    assert!(params.len() <= LOG_PARAMS_TEXT_MAX, "{}", params.len());
    let value: Value = serde_json::from_str(&params).unwrap();
    assert!(value[LOG_CHARS_KEY].as_u64().unwrap() > 0);
}

#[test]
fn a_call_without_arguments_has_nothing_to_keep() {
    assert_eq!(shape(McpLogLevel::ParamsShort, None), Shaped::default());
}

#[test]
fn the_code_of_an_error_answer_is_read_from_its_structure() {
    let mut answer = CallToolResult::default();
    answer.structured_content = Some(json!({ "code": "MCP-202" }));
    assert_eq!(code_of(&answer), Some(ErrorCode::SymbolNotFound));
    assert_eq!(code_of(&CallToolResult::default()), None);
}

#[test]
fn the_flags_of_an_answer_are_read_from_its_structure() {
    let answer = json!({ "preliminary": true, "snapshot": { "id": 4, "stale": true } });
    assert!(flag_at(Some(&answer), &[ANSWER_PRELIMINARY]));
    assert!(flag_at(Some(&answer), &[ANSWER_SNAPSHOT, ANSWER_STALE]));
    let quiet = json!({ "preliminary": false, "snapshot": { "id": 4 } });
    assert!(!flag_at(Some(&quiet), &[ANSWER_PRELIMINARY]));
    assert!(!flag_at(Some(&quiet), &[ANSWER_SNAPSHOT, ANSWER_STALE]));
    let wrong = json!({ "preliminary": "yes" });
    assert!(!flag_at(Some(&wrong), &[ANSWER_PRELIMINARY]));
    assert!(!flag_at(None, &[ANSWER_PRELIMINARY]));
}

#[test]
fn a_long_answer_is_cut_at_a_line_break_so_that_no_half_secret_stays() {
    let line = "x".repeat(99);
    let text = std::iter::repeat_n(line.as_str(), 300)
        .collect::<Vec<_>>()
        .join("\n");
    let answer = fit_answer(text);
    assert!(answer.cut);
    assert!(answer.text.len() <= LOG_ANSWER_TEXT_MAX);
    assert!(answer.text.ends_with(&line), "the cut is inside a line");
    let short = fit_answer(String::from("ok"));
    assert_eq!((short.text.as_str(), short.cut), ("ok", false));
}

#[test]
fn a_cut_answer_without_a_line_break_loses_the_half_token_at_its_end() {
    let secret = "ghp_abcdefghijklmnopqrstuvwxyz0123456789";
    let head = "{\"a\":\"".to_owned() + &"x ".repeat(LOG_ANSWER_TEXT_MAX / 2);
    let text = head[..LOG_ANSWER_TEXT_MAX - 10].to_owned() + secret;
    let answer = fit_answer(text);
    assert!(answer.cut);
    assert!(!answer.text.contains("ghp_"), "a half token stays");
    assert!(answer.text.len() <= LOG_ANSWER_TEXT_MAX);
    let one_token = fit_answer("a".repeat(LOG_ANSWER_TEXT_MAX + 1));
    assert_eq!((one_token.text.as_str(), one_token.cut), ("", true));
}

#[test]
fn an_answer_of_exactly_the_limit_is_kept_whole_and_one_byte_more_is_cut() {
    let at_limit = fit_answer("y".repeat(LOG_ANSWER_TEXT_MAX));
    assert_eq!(
        (at_limit.text.len(), at_limit.cut),
        (LOG_ANSWER_TEXT_MAX, false)
    );
    let over = fit_answer(format!("{}\nzz", "y".repeat(LOG_ANSWER_TEXT_MAX - 1)));
    assert!(over.cut);
    assert_eq!(over.text.len(), LOG_ANSWER_TEXT_MAX - 1);
}

#[test]
fn a_line_break_at_the_very_start_does_not_cut_the_answer_to_its_first_line() {
    let text = format!("head\n{}", "{\"a\":1,".repeat(LOG_ANSWER_TEXT_MAX / 7 + 10));
    let answer = fit_answer(text);
    assert!(answer.cut);
    assert!(answer.text.len() > LOG_ANSWER_TEXT_MAX / 2);
}

fn pending(project: Option<u64>) -> Pending {
    Pending {
        started: Instant::now(),
        at_ms: 0,
        client: String::new(),
        keep_answer: false,
        transport: McpTransport::Stdio,
        tool: String::new(),
        shaped: Shaped {
            project,
            ..Shaped::default()
        },
    }
}

#[test]
fn a_call_without_a_project_argument_is_logged_with_the_default_project() {
    assert_eq!(
        pending(None).with_default_project(Some(9)).shaped.project,
        Some(9)
    );
    assert_eq!(
        pending(Some(3))
            .with_default_project(Some(9))
            .shaped
            .project,
        Some(3)
    );
    assert_eq!(
        pending(None).with_default_project(None).shaped.project,
        None
    );
}

fn failed(detail: &str) -> Outcome {
    let error = crate::error::McpError::ArgumentsInvalid(detail.to_owned());
    let mut result = CallToolResult::error(Vec::new());
    result.structured_content = serde_json::to_value(error.report()).ok();
    Outcome {
        result,
        code: Some(codeskimr_codes::Coded::code(&error)),
    }
}

#[test]
fn the_reason_of_a_failed_call_never_holds_a_quoted_value_of_the_caller() {
    let outcome = failed("invalid type: string \"my-secret-name\", expected u64 at line 1");
    let reason = reason_of(&outcome).unwrap();
    assert_eq!(reason, "invalid type: string …, expected u64 at line 1");
    assert!(!reason.contains("my-secret-name"));
}

#[test]
fn the_reason_holds_no_backticked_name_and_no_control_character() {
    let outcome = failed("unknown field `evil`, expected `depth`\n\u{1b}[31mred\tend");
    let reason = reason_of(&outcome).unwrap();
    assert_eq!(reason, "unknown field …, expected … [31mred end");
    assert!(!reason.contains('\u{1b}') && !reason.contains('`'));
}

#[test]
fn a_call_that_did_not_fail_has_no_reason() {
    let mut outcome = failed("depth");
    outcome.code = None;
    assert_eq!(reason_of(&outcome), None);
}

#[test]
fn another_tool_with_a_text_argument_keeps_it_as_before() {
    let arguments = args(&json!({ "text": "an explanation" }));
    let shaped = shape_of_call(
        "sync_explanations",
        McpLogLevel::ParamsFull,
        Some(&arguments),
    );
    assert_eq!(shaped.params.unwrap(), r#"{"text":"an explanation"}"#);
}

#[test]
fn the_answer_of_a_trace_is_never_kept_even_with_the_answer_log_on() {
    assert!(!keeps_answer(true, TOOL_TRACE_TO_CODE));
    assert!(keeps_answer(true, "find_usages"));
    assert!(!keeps_answer(false, "find_usages"));
}

#[test]
fn a_plan_and_a_branch_are_logged_as_their_length_at_every_level() {
    let arguments = args(&json!({ "plan": "touch the ledger", "branch": "feature/example" }));
    for level in [McpLogLevel::ParamsShort, McpLogLevel::ParamsFull] {
        let shaped = shape_of_call("submit_plan", level, Some(&arguments));
        let params: Value = serde_json::from_str(&shaped.params.unwrap()).unwrap();
        assert_eq!(params["plan"], json!({ "chars": 16 }));
        assert_eq!(params["branch"], json!({ "chars": 15 }));
    }
}

#[test]
fn the_answer_of_the_feedback_is_never_kept_but_the_receipt_of_a_plan_is() {
    assert!(!keeps_answer(true, "get_work_feedback"));
    assert!(keeps_answer(true, "submit_plan"));
}
