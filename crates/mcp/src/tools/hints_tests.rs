use serde_json::json;

use super::hint_kinds;

#[test]
fn a_plain_answer_earns_no_hint() {
    let answer = json!({"snapshot": {"stale": false}, "total": 3});
    assert_eq!(hint_kinds(&answer), Vec::<&str>::new());
}

#[test]
fn a_stale_snapshot_says_to_scan_again() {
    let answer = json!({"snapshot": {"stale": true}});
    assert_eq!(hint_kinds(&answer), ["stale"]);
}

#[test]
fn an_unknown_state_is_no_hint() {
    let answer = json!({"snapshot": {"stale": null}});
    assert_eq!(hint_kinds(&answer), Vec::<&str>::new());
}

#[test]
fn a_next_page_names_the_offset_and_a_cut_without_a_page_says_to_narrow() {
    let paged = json!({"next_offset": 20, "notice": {"code": "MCP-501"}});
    assert_eq!(hint_kinds(&paged), ["next_page"]);
    let cut = json!({"notice": {"code": "MCP-501"}});
    assert_eq!(hint_kinds(&cut), ["cut"]);
}

#[test]
fn a_language_without_level_two_and_syntax_errors_are_named() {
    let answer = json!({
        "preliminary": true,
        "reliability": {
            "languages": [{"language": "go", "level2": "not_run"}],
            "syntax_error_files": 2
        }
    });
    assert_eq!(hint_kinds(&answer), ["level2", "syntax_errors"]);
}

#[test]
fn preliminary_usages_are_named_when_no_reliability_block_is_there() {
    let answer = json!({"preliminary": true});
    assert_eq!(hint_kinds(&answer), ["preliminary"]);
}

#[test]
fn a_fully_checked_project_earns_no_level_two_hint() {
    let answer = json!({"reliability": {
        "languages": [{"language": "go", "level2": "checked"}],
        "syntax_error_files": 0
    }});
    assert_eq!(hint_kinds(&answer), Vec::<&str>::new());
}

#[test]
fn a_language_no_tool_can_check_is_no_gap() {
    let answer = json!({"reliability": {
        "languages": [
            {"language": "go", "level2": "checked"},
            {"language": "markdown", "level2": "no_indexer"}
        ],
        "syntax_error_files": 0
    }});
    assert_eq!(hint_kinds(&answer), Vec::<&str>::new());
    let gap = json!({"reliability": {
        "languages": [
            {"language": "go", "level2": "not_run"},
            {"language": "markdown", "level2": "no_indexer"}
        ],
        "syntax_error_files": 0
    }});
    assert_eq!(hint_kinds(&gap), ["level2"]);
}

#[test]
fn preliminary_stays_when_only_no_indexer_languages_are_left() {
    let answer = json!({"preliminary": true, "reliability": {
        "languages": [{"language": "markdown", "level2": "no_indexer"}],
        "syntax_error_files": 0
    }});
    assert_eq!(hint_kinds(&answer), ["preliminary"]);
}
