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

fn pending(project: Option<u64>) -> Pending {
    Pending {
        started: Instant::now(),
        at_ms: 0,
        client: String::new(),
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
