//! `find_similar_code`, `find_constants` and `check_conventions` against fake ports.

#[cfg(test)]
mod common;

use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{Permission, PermissionSet, Principal};
use codeskimr_mcp::{ConstantsArgs, ConventionsArgs, SimilarArgs};
use common::{tools, tools_listing};

#[cfg(test)]
fn owner() -> Principal {
    Principal::local_owner()
}

#[cfg(test)]
fn similar() -> SimilarArgs {
    SimilarArgs {
        symbol: None,
        snippet: None,
        language: None,
        min_similarity_percent: None,
        project: None,
        limit: None,
        offset: None,
    }
}

#[cfg(test)]
fn snippet(code: &str, language: &str) -> SimilarArgs {
    SimilarArgs {
        snippet: Some(code.to_owned()),
        language: Some(language.to_owned()),
        ..similar()
    }
}

#[cfg(test)]
fn symbol(name: &str) -> SimilarArgs {
    SimilarArgs {
        symbol: Some(name.to_owned()),
        ..similar()
    }
}

#[cfg(test)]
fn conventions(paths: &[&str]) -> ConventionsArgs {
    ConventionsArgs {
        paths: Some(paths.iter().map(|path| (*path).to_owned()).collect()),
        project: None,
        limit: None,
        offset: None,
        include_known: None,
    }
}

#[cfg(test)]
fn code_of<T>(result: Result<T, codeskimr_mcp::McpError>) -> ErrorCode {
    result.err().expect("a failure").code()
}

#[test]
fn a_snippet_finds_similar_functions_with_one_based_lines() {
    let answer = tools()
        .find_similar_code(&owner(), &snippet("class A {}", "csharp"))
        .unwrap();
    let matches = answer["matches"].as_array().unwrap();
    assert_eq!(answer["min_similarity_percent"], 50);
    assert_eq!(matches[0]["qualified_name"], "App.Copy30");
    assert_eq!(matches[0]["similarity_percent"], 92);
    assert_eq!(matches[0]["line"], 5);
    assert_eq!(matches[0]["end_line"], 10);
    assert_eq!(answer["snapshot"]["id"], 10);
}

#[test]
fn a_stored_function_does_not_find_itself() {
    let answer = tools().find_similar_code(&owner(), &symbol("1")).unwrap();
    assert_eq!(answer["matches"].as_array().unwrap().len(), 2);
}

#[test]
fn the_minimum_similarity_cuts_the_list_and_the_limit_adds_a_notice() {
    let found = |args: SimilarArgs| {
        let answer = tools().find_similar_code(&owner(), &args).unwrap();
        (
            answer["matches"].as_array().unwrap().len(),
            answer["notice"]["code"].clone(),
        )
    };
    let strict = SimilarArgs {
        min_similarity_percent: Some(80),
        ..snippet("class A {}", "csharp")
    };
    assert_eq!(found(strict), (1, serde_json::Value::Null));
    let short = SimilarArgs {
        limit: Some(1),
        ..snippet("class A {}", "csharp")
    };
    assert_eq!(found(short), (1, serde_json::json!("MCP-501")));
}

#[test]
fn the_arguments_must_name_exactly_one_subject() {
    for args in [
        similar(),
        SimilarArgs {
            symbol: Some("1".to_owned()),
            ..snippet("x", "csharp")
        },
    ] {
        let error = tools().find_similar_code(&owner(), &args).unwrap_err();
        assert_eq!(error.code(), ErrorCode::ToolArgumentsInvalid);
        assert_eq!(error.report().params["detail"], "symbol or snippet");
    }
}

#[test]
fn bad_snippets_and_percentages_are_rejected_by_name() {
    let detail = |args: SimilarArgs| {
        let error = tools().find_similar_code(&owner(), &args).unwrap_err();
        assert_eq!(error.code(), ErrorCode::ToolArgumentsInvalid);
        error.report().params["detail"].clone()
    };
    let no_language = SimilarArgs {
        language: None,
        ..snippet("x", "csharp")
    };
    assert_eq!(detail(no_language), "language");
    assert_eq!(detail(snippet(&"x".repeat(65), "csharp")), "snippet");
    assert_eq!(detail(snippet("short", "csharp")), "snippet");
    assert_eq!(detail(snippet("x", "  ")), "language");
    let zero = SimilarArgs {
        min_similarity_percent: Some(0),
        ..symbol("1")
    };
    assert_eq!(detail(zero), "min_similarity_percent");
    let over = SimilarArgs {
        min_similarity_percent: Some(101),
        ..symbol("1")
    };
    assert_eq!(detail(over), "min_similarity_percent");
}

#[test]
fn a_rejected_snippet_names_the_rule_and_the_setting_that_holds_its_limit() {
    let params = |code: &str| {
        let error = tools()
            .find_similar_code(&owner(), &snippet(code, "csharp"))
            .unwrap_err();
        error.report().params
    };
    let small = params("short");
    assert_eq!(small["detail"], "snippet");
    assert_eq!(small["reason"], "no_function_of_enough_tokens");
    assert_eq!(small["setting"], "similarity.min_tokens");
    let large = params(&"x".repeat(65));
    assert_eq!(large["reason"], "too_large");
    assert_eq!(large["setting"], "mcp.max_snippet_bytes");
}

#[test]
fn a_language_without_a_pack_keeps_its_own_code() {
    let result = tools().find_similar_code(&owner(), &snippet("x", "cobol"));
    assert_eq!(code_of(result), ErrorCode::LanguagePackMissing);
}

#[test]
fn an_unknown_symbol_and_one_without_fingerprints_are_told_apart() {
    assert_eq!(
        code_of(tools().find_similar_code(&owner(), &symbol("App.Nothing"))),
        ErrorCode::SymbolNotFound
    );
    let args = symbol("1");
    let error = common::tools_without_prints()
        .find_similar_code(&owner(), &args)
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::ToolArgumentsInvalid);
    assert_eq!(error.report().params["detail"], "symbol");
}

#[test]
fn constants_come_with_their_declaration() {
    let args = ConstantsArgs {
        query: "limit".to_owned(),
        project: None,
        limit: Some(3),
        offset: None,
    };
    let answer = tools().find_constants(&owner(), &args).unwrap();
    let found = answer["constants"].as_array().unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["qualified_name"], "App.OrderLimit");
    assert_eq!(found[0]["path"], "src/order.cs");
}

#[test]
fn config_and_translation_keys_are_found_by_name_with_one_based_lines() {
    let args = ConstantsArgs {
        query: "LIMIT".to_owned(),
        project: None,
        limit: Some(3),
        offset: None,
    };
    let answer = tools().find_constants(&owner(), &args).unwrap();
    assert_eq!(answer["keys_searched"], true);
    let keys = answer["keys"].as_array().unwrap();
    assert_eq!(keys.len(), 3);
    assert_eq!(keys[0]["name"], "mcp.default_limit");
    assert_eq!(keys[0]["kind"], "config");
    assert_eq!(keys[0]["line"], 5);
    assert_eq!(keys[2]["kind"], "i18n");
    assert_eq!(keys[2]["path"], "locales/en/errors.ftl");
    assert_eq!(answer["notice"], serde_json::Value::Null);
}

#[test]
fn keys_are_cut_to_the_limit_with_a_notice() {
    let args = ConstantsArgs {
        query: "limit".to_owned(),
        project: None,
        limit: Some(2),
        offset: None,
    };
    let answer = tools().find_constants(&owner(), &args).unwrap();
    assert_eq!(answer["keys"].as_array().unwrap().len(), 2);
    assert_eq!(answer["notice"]["code"], "MCP-501");
}

#[test]
fn without_the_right_to_read_source_the_key_files_are_not_looked_at() {
    let reader = Principal::limited(PermissionSet::none().with(Permission::Read));
    let args = ConstantsArgs {
        query: "limit".to_owned(),
        project: None,
        limit: Some(3),
        offset: None,
    };
    let answer = tools().find_constants(&reader, &args).unwrap();
    assert_eq!(answer["keys_searched"], false);
    assert_eq!(answer["keys"].as_array().unwrap().len(), 0);
    assert_eq!(answer["constants"].as_array().unwrap().len(), 1);
}

#[test]
fn an_empty_constant_query_is_rejected() {
    let args = ConstantsArgs {
        query: "  ".to_owned(),
        project: None,
        limit: None,
        offset: None,
    };
    assert_eq!(
        code_of(tools().find_constants(&owner(), &args)),
        ErrorCode::ToolArgumentsInvalid
    );
}

#[test]
fn the_check_reports_a_long_function_with_its_numbers() {
    let answer = tools()
        .check_conventions(&owner(), &conventions(&["src"]))
        .unwrap();
    let finding = answer["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|finding| finding["code"] == "CHK-104")
        .unwrap();
    assert_eq!(answer["files_checked"], 1);
    assert_eq!(finding["code"], "CHK-104");
    assert_eq!(finding["path"], "src/big.cs");
    assert_eq!(finding["symbol"], "App.Big.Run");
    assert_eq!(finding["lines"], 50);
    assert_eq!(finding["max_lines"], 40);
    assert_eq!(answer["not_checked"], serde_json::json!([]));
    assert_eq!(answer["not_checked_languages"], serde_json::json!([]));
}

#[test]
fn the_check_reports_a_function_that_uses_a_forbidden_layer() {
    let args = ConventionsArgs {
        limit: Some(10),
        ..conventions(&["src"])
    };
    let answer = tools_listing(10)
        .check_conventions(&owner(), &args)
        .unwrap();
    let finding = answer["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|finding| finding["code"] == "CHK-103")
        .unwrap();
    assert_eq!(finding["symbol"], "App.Web.Page.Show");
    assert_eq!(finding["from_layer"], "Web");
    assert_eq!(finding["to_layer"], "Domain");
    assert_eq!(finding["uses"], 2);
}

#[test]
fn the_check_reports_complexity_and_parameters_with_their_limits() {
    let args = ConventionsArgs {
        limit: Some(10),
        ..conventions(&["src"])
    };
    let answer = tools_listing(10)
        .check_conventions(&owner(), &args)
        .unwrap();
    let findings = answer["findings"].as_array().unwrap();
    let find = |code: &str| {
        findings
            .iter()
            .find(|finding| finding["code"] == code)
            .unwrap()
    };
    assert_eq!(find("CHK-105")["value"], 20);
    assert_eq!(find("CHK-105")["max_value"], 15);
    assert_eq!(find("CHK-106")["value"], 7);
    assert_eq!(find("CHK-106")["max_value"], 5);
    assert_eq!(find("CHK-101")["literals"], 3);
    // the fake pack puts the literals on the zero-based lines 4, 4 and 9
    assert_eq!(find("CHK-101")["site_lines"], serde_json::json!([5, 5, 10]));
    assert_eq!(answer["total"], 5);
}

#[test]
fn a_path_outside_the_project_selects_nothing_and_is_listed() {
    let answer = tools()
        .check_conventions(&owner(), &conventions(&["../secret", "/etc"]))
        .unwrap();
    assert_eq!(answer["files_checked"], 0);
    assert_eq!(answer["unmatched"].as_array().unwrap().len(), 2);
}

#[test]
fn no_paths_check_the_whole_project() {
    let args = ConventionsArgs {
        paths: None,
        project: None,
        limit: None,
        offset: None,
        include_known: None,
    };
    let answer = tools().check_conventions(&owner(), &args).unwrap();
    assert_eq!(answer["files_checked"], 1);
    assert_eq!(answer["total"], 5);
}

#[test]
fn the_check_needs_the_right_to_read_source() {
    let reader = Principal::limited(PermissionSet::none().with(Permission::Read));
    let result = tools().check_conventions(&reader, &conventions(&[]));
    assert_eq!(code_of(result), ErrorCode::PermissionDenied);
}

#[test]
fn the_findings_can_be_read_page_by_page_and_are_counted_per_rule() {
    let server = tools();
    let first = server
        .check_conventions(
            &owner(),
            &ConventionsArgs {
                paths: None,
                project: None,
                limit: Some(2),
                offset: None,
                include_known: None,
            },
        )
        .unwrap();
    assert_eq!(first["total"], 5);
    assert_eq!(first["findings"].as_array().unwrap().len(), 2);
    assert_eq!(first["next_offset"], 2);
    let counted: u64 = first["by_rule"]
        .as_array()
        .unwrap()
        .iter()
        .map(|rule| rule["count"].as_u64().unwrap())
        .sum();
    assert_eq!(counted, 5);
    let last = server
        .check_conventions(
            &owner(),
            &ConventionsArgs {
                paths: None,
                project: None,
                limit: Some(2),
                offset: Some(4),
                include_known: None,
            },
        )
        .unwrap();
    assert_eq!(last["findings"].as_array().unwrap().len(), 1);
    assert!(last["next_offset"].is_null());
}

#[test]
fn a_principal_without_read_permission_gets_no_answer_from_the_new_tools() {
    let nobody = Principal::limited(PermissionSet::none().with(Permission::ReadSource));
    let tools = tools();
    let constants = ConstantsArgs {
        query: "limit".to_owned(),
        project: None,
        limit: None,
        offset: None,
    };
    let errors = [
        tools.find_similar_code(&nobody, &symbol("1")),
        tools.find_constants(&nobody, &constants),
        tools.check_conventions(&nobody, &conventions(&[])),
    ];
    common::assert_all_denied(errors);
}

/// A report with a warning (CHK-106) and an error (CHK-105) in it.
#[cfg(test)]
fn report_of_both_severities() -> codeskimr_application::conventions::CheckReport {
    use codeskimr_application::conventions::{
        CheckReport, Detail, Finding, Location, RuleSeverities,
    };
    use codeskimr_domain::{QualifiedName, RelativePath, Span};
    let at = codeskimr_domain::Position { line: 0, column: 0 };
    let finding = |code| Finding {
        code,
        location: Location {
            path: RelativePath::new("src/a.cs").unwrap(),
            span: Span::new(at, at).unwrap(),
            symbol: QualifiedName::new("App.A.Run").unwrap(),
        },
        detail: Detail::Over { value: 9, limit: 5 },
    };
    CheckReport {
        files_checked: 1,
        findings: vec![
            finding(ErrorCode::TooManyParameters),
            finding(ErrorCode::ComplexityTooHigh),
        ],
        known: Vec::new(),
        baseline_entries: 0,
        unchecked: Vec::new(),
        unmatched: Vec::new(),
        not_checked: Vec::new(),
        not_checked_languages: Vec::new(),
        severities: RuleSeverities::new(&["CHK-106".to_owned()], &[]),
    }
}

#[test]
fn every_finding_names_the_severity_of_its_rule() {
    let answer = codeskimr_mcp::conventions_answer(report_of_both_severities(), 10, false).unwrap();
    let severities: Vec<&serde_json::Value> = answer["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|finding| &finding["severity"])
        .collect();
    assert_eq!(
        severities,
        [&serde_json::json!("warning"), &serde_json::json!("error")]
    );
}

#[test]
fn the_severity_counts_cover_the_findings_that_a_short_list_leaves_out() {
    let answer = codeskimr_mcp::conventions_answer(report_of_both_severities(), 1, false).unwrap();
    assert_eq!(answer["findings"].as_array().unwrap().len(), 1);
    assert_eq!(
        answer["by_severity"],
        serde_json::json!({ "error": 1, "warning": 1 })
    );
}

#[test]
fn the_largest_limit_lists_every_finding_and_no_notice() {
    let answer =
        codeskimr_mcp::conventions_answer(report_of_both_severities(), u32::MAX, false).unwrap();
    assert_eq!(answer["findings"].as_array().unwrap().len(), 2);
    assert!(answer["notice"].is_null());
}
