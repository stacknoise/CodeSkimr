//! The three tools against fake ports.

#[cfg(test)]
mod common;

use codeskimr_application::config::ConfigError;
use codeskimr_application::error::CodedError;
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{Permission, PermissionSet, Principal};
use codeskimr_mcp::{ArchitectureArgs, ImpactArgs, McpError, SearchArgs, SymbolArgs, UsagesArgs};
use common::{FakeIndex, NOW, SCANNED_AT, tools, tools_with};
use serde_json::Value;

#[cfg(test)]
fn owner() -> Principal {
    Principal::local_owner()
}

#[cfg(test)]
fn search(query: &str, kind: Option<&str>, limit: Option<u32>) -> SearchArgs {
    SearchArgs {
        query: query.to_owned(),
        kind: kind.map(str::to_owned),
        path: None,
        project: None,
        limit,
        offset: None,
    }
}

#[cfg(test)]
fn symbol(text: &str, project: Option<u64>) -> SymbolArgs {
    SymbolArgs {
        symbol: text.to_owned(),
        include_unreviewed: None,
        project,
    }
}

#[cfg(test)]
fn usages_of(text: &str) -> UsagesArgs {
    UsagesArgs {
        symbol: text.to_owned(),
        direction: None,
        depth: None,
        include_tests: None,
        project: None,
        limit: None,
        offset: None,
    }
}

#[cfg(test)]
fn impact_of(text: &str) -> ImpactArgs {
    ImpactArgs {
        symbol: text.to_owned(),
        project: None,
        limit: None,
        offset: None,
    }
}

#[cfg(test)]
fn count(value: &Value, field: &str) -> usize {
    value[field].as_array().unwrap().len()
}

#[test]
fn search_uses_the_default_limit_and_reports_the_snapshot_age() {
    let answer = tools()
        .search_symbols(&owner(), &search("order", None, None))
        .unwrap();
    assert_eq!(count(&answer, "hits"), 2);
    assert_eq!(answer["snapshot"]["id"], 10);
    assert_eq!(answer["snapshot"]["age_seconds"], NOW - SCANNED_AT);
    assert_eq!(answer["notice"]["code"], "MCP-501");
    assert_eq!(answer["hits"][0]["qualified_name"], "App.Order");
    assert_eq!(answer["hits"][0]["kind"], "class");
}

#[test]
fn search_says_so_when_more_hits_exist_than_the_limit() {
    let answer = tools()
        .search_symbols(&owner(), &search("order", None, Some(1)))
        .unwrap();
    assert_eq!(count(&answer, "hits"), 1);
    assert_eq!(answer["notice"]["code"], "MCP-501");
}

#[test]
fn search_is_read_in_pages_with_next_offset() {
    let first = tools()
        .search_symbols(&owner(), &search("order", None, Some(1)))
        .unwrap();
    assert_eq!(first["next_offset"], 1);
    let args = SearchArgs {
        offset: Some(1),
        ..search("order", None, Some(1))
    };
    let second = tools().search_symbols(&owner(), &args).unwrap();
    assert_eq!(count(&second, "hits"), 1);
    assert_ne!(first["hits"][0]["id"], second["hits"][0]["id"]);
}

#[test]
fn get_symbol_takes_only_digits_as_an_id() {
    let error = tools()
        .get_symbol(&owner(), &symbol("+1", None))
        .unwrap_err();
    assert_eq!(error.report().code, "MCP-202");
}

#[test]
fn a_short_name_of_one_symbol_finds_it() {
    let answer = tools()
        .get_symbol(&owner(), &symbol("Quote", None))
        .unwrap();
    assert_eq!(answer["id"], 7);
    assert_eq!(answer["qualified_name"], "App.Domain.Quote");
}

#[test]
fn a_short_name_of_several_symbols_names_the_candidates() {
    let report = tools()
        .get_symbol(&owner(), &symbol("Invoice", None))
        .unwrap_err()
        .report();
    assert_eq!(report.code, "MCP-202");
    assert_eq!(report.params["symbol"], "Invoice");
    assert_eq!(
        report.params["candidates"],
        "App.Domain.Invoice, App.Billing.Invoice"
    );
}

#[test]
fn fuzzy_hits_are_left_out_after_an_exact_hit_and_kept_without_one() {
    let names = |query: &str| -> Vec<String> {
        let answer = tools()
            .search_symbols(&owner(), &search(query, None, None))
            .unwrap();
        answer["hits"]
            .as_array()
            .unwrap()
            .iter()
            .map(|hit| hit["name"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(names("Rate"), ["Rate", "RateCard"]);
    assert!(names("order").contains(&"Order".to_owned()));
}

#[test]
fn a_module_and_its_component_of_one_name_are_the_component() {
    let answer = tools()
        .get_symbol(&owner(), &symbol("Dialog", None))
        .unwrap();
    assert_eq!(answer["id"], 12);
    assert_eq!(answer["qualified_name"], "App.Dialog.Dialog");
}

#[test]
fn a_name_like_a_style_sheet_says_that_style_sheets_are_not_indexed() {
    let report = tools()
        .find_usages(&owner(), &usages_of("Lists.module.css"))
        .unwrap_err()
        .report();
    assert_eq!(report.code, "MCP-202");
    assert_eq!(report.params["not_indexed"], "css");
    let plain = tools()
        .get_symbol(&owner(), &symbol("Nothing", None))
        .unwrap_err()
        .report();
    assert!(!plain.params.contains_key("not_indexed"));
}

#[test]
fn a_name_that_fits_nothing_names_no_candidates() {
    let report = tools()
        .get_symbol(&owner(), &symbol("Nothing", None))
        .unwrap_err()
        .report();
    assert_eq!(report.code, "MCP-202");
    assert!(!report.params.contains_key("candidates"));
}

#[test]
fn every_search_hit_says_how_the_query_fits() {
    let answer = tools()
        .search_symbols(&owner(), &search("Order", None, Some(3)))
        .unwrap();
    let fits: Vec<&str> = answer["hits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|hit| hit["fit"].as_str().unwrap())
        .collect();
    assert_eq!(fits, ["exact", "prefix", "prefix"]);
    let fuzzy = tools()
        .search_symbols(&owner(), &search("odr", None, None))
        .unwrap();
    assert_eq!(fuzzy["hits"][0]["fit"], "fuzzy");
    let inside = tools()
        .search_symbols(&owner(), &search("rder", None, Some(1)))
        .unwrap();
    assert_eq!(inside["hits"][0]["fit"], "contains");
}

#[test]
fn search_clamps_the_limit_and_says_so() {
    let answer = tools()
        .search_symbols(&owner(), &search("order", None, Some(50)))
        .unwrap();
    assert_eq!(count(&answer, "hits"), 3);
    assert_eq!(answer["notice"]["code"], "MCP-501");
    assert_eq!(answer["notice"]["params"]["limit"], "3");
}

#[test]
fn search_filters_by_kind_and_still_fills_the_limit() {
    let answer = tools()
        .search_symbols(&owner(), &search("order", Some("class"), Some(2)))
        .unwrap();
    let kinds: Vec<_> = answer["hits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|hit| hit["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["class", "class"]);
    assert!(answer["notice"].is_null());
}

#[test]
fn search_keeps_only_the_files_below_a_path() {
    let below = |path: &str| SearchArgs {
        path: Some(path.to_owned()),
        ..search("order", None, None)
    };
    let inside = tools().search_symbols(&owner(), &below("src\\")).unwrap();
    assert_eq!(count(&inside, "hits"), 2);
    let outside = tools().search_symbols(&owner(), &below("lib/")).unwrap();
    assert_eq!(count(&outside, "hits"), 0);
}

#[test]
fn search_rejects_an_empty_query_and_an_unknown_kind() {
    for args in [
        search("  ", None, None),
        search("order", Some("nonsense"), None),
    ] {
        let error = tools().search_symbols(&owner(), &args).unwrap_err();
        assert_eq!(error.code(), ErrorCode::ToolArgumentsInvalid);
    }
}

#[test]
fn get_symbol_by_qualified_name_shows_layer_metrics_and_one_based_lines() {
    let answer = tools()
        .get_symbol(&owner(), &symbol("App.Domain.Order", None))
        .unwrap();
    assert_eq!(answer["layer"], "Domain");
    assert_eq!(answer["first_line"], 5);
    assert_eq!(answer["last_line"], 10);
    assert_eq!(answer["metrics"]["loc"], 40.0);
    assert_eq!(answer["signature"], "Order()");
    assert_eq!(answer["visibility"], "public");
}

#[test]
fn get_symbol_by_id_cuts_members_at_the_limit() {
    let answer = tools().get_symbol(&owner(), &symbol("1", None)).unwrap();
    assert_eq!(answer["member_count"], 4);
    assert_eq!(count(&answer, "members"), 3);
    assert_eq!(answer["notice"]["code"], "MCP-501");
    assert_eq!(answer["notice"]["params"]["total"], "4");
}

#[test]
fn get_symbol_reports_unknown_symbols_and_projects() {
    let missing = tools()
        .get_symbol(&owner(), &symbol("App.Nope", None))
        .unwrap_err();
    assert_eq!(missing.report().code, "MCP-202");
    assert_eq!(missing.report().params["symbol"], "App.Nope");
    let unknown = tools()
        .get_symbol(&owner(), &symbol("1", Some(9)))
        .unwrap_err();
    assert_eq!(unknown.report().code, "MCP-201");
    assert_eq!(unknown.report().params["project"], "9");
}

#[test]
fn an_unscanned_project_is_reported_as_such() {
    let tools = tools_with(FakeIndex {
        scanned: false,
        fail: false,
    });
    let error = tools
        .get_architecture(
            &owner(),
            &ArchitectureArgs {
                project: None,
                limit: None,
                offset: None,
            },
        )
        .unwrap_err();
    assert_eq!(error.report().code, "MCP-203");
}

#[test]
fn a_failing_port_keeps_its_own_code() {
    let tools = tools_with(FakeIndex {
        scanned: true,
        fail: true,
    });
    let error = tools
        .search_symbols(&owner(), &search("order", None, None))
        .unwrap_err();
    assert!(matches!(error, McpError::Port(_)));
    assert_eq!(error.report().code, ErrorCode::DatabaseFailed.id());
}

#[test]
fn get_architecture_lists_layers_and_dependencies() {
    let answer = tools()
        .get_architecture(
            &owner(),
            &ArchitectureArgs {
                project: Some(1),
                limit: None,
                offset: None,
            },
        )
        .unwrap();
    assert_eq!(answer["project"], "Shop");
    assert_eq!(count(&answer, "layers"), 3);
    assert_eq!(answer["layers"][0]["namespaces"][0], "App.Domain");
    assert_eq!(answer["dependencies"][0]["from"], "Application");
    assert_eq!(answer["dependencies"][0]["count"], 7);
    assert_eq!(answer["dependencies"][0]["violates_layering"], false);
}

#[test]
fn get_architecture_names_probable_dependencies_apart_from_the_certain_ones() {
    let answer = tools()
        .get_architecture(
            &owner(),
            &ArchitectureArgs {
                project: Some(1),
                limit: None,
                offset: None,
            },
        )
        .unwrap();
    assert_eq!(count(&answer, "probable_dependencies"), 1);
    let probable = &answer["probable_dependencies"][0];
    assert_eq!(probable["from"], "Application");
    assert_eq!(probable["to"], "Infrastructure");
    assert_eq!(probable["places"], 4);
    // The pair that has a certain edge already is not named again.
    assert_eq!(count(&answer, "dependencies"), 2);
}

#[test]
fn get_architecture_names_the_allowed_directions_and_the_conventions() {
    let answer = tools()
        .get_architecture(
            &owner(),
            &ArchitectureArgs {
                project: Some(1),
                limit: None,
                offset: None,
            },
        )
        .unwrap();
    assert!(answer["layers"][0]["may_use"].is_null());
    assert_eq!(answer["layers"][1]["may_use"][0], "Domain");
    assert!(
        answer["conventions"]["max_function_lines"]
            .as_u64()
            .unwrap()
            > 0
    );
    assert!(answer["conventions"]["test_folders"].is_array());
}

#[test]
fn a_principal_without_read_permission_gets_no_answer_from_any_tool() {
    let nobody = Principal::limited(PermissionSet::none().with(Permission::ReadSource));
    let tools = tools();
    let errors = [
        tools.search_symbols(&nobody, &search("order", None, None)),
        tools.get_symbol(&nobody, &symbol("App.Domain.Order", None)),
        tools.get_architecture(
            &nobody,
            &ArchitectureArgs {
                project: None,
                limit: None,
                offset: None,
            },
        ),
        tools.find_usages(&nobody, &usages_of("1")),
        tools.impact_of_change(&nobody, &impact_of("1")),
    ];
    common::assert_all_denied(errors);
}

#[test]
fn a_denial_is_checked_before_the_arguments_and_does_not_name_the_project() {
    let nobody = Principal::limited(PermissionSet::none());
    let error = tools()
        .search_symbols(&nobody, &search("", None, None))
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::PermissionDenied);
    assert!(error.report().params.is_empty());
    let unknown = tools()
        .get_symbol(&nobody, &symbol("1", Some(9)))
        .unwrap_err();
    assert_eq!(unknown.report(), error.report());
}

#[test]
fn the_details_of_an_error_from_a_port_become_parameters_of_the_report() {
    let error = McpError::from(CodedError::caused_by(ConfigError::SharedNamespace {
        namespace: "shop.orders".to_owned(),
        layer: "domain".to_owned(),
        other_layer: "ui".to_owned(),
    }));
    let report = error.report();
    assert_eq!(report.code, ErrorCode::ConfigInvalidValue.id());
    assert_eq!(report.params["namespace"], "shop.orders");
    assert_eq!(report.params["layer"], "domain");
    assert_eq!(report.params["other_layer"], "ui");
}
