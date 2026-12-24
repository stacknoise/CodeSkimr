//! `get_dependencies` and `rescan` against fake ports.

#[cfg(test)]
mod common;

use std::sync::Arc;

use codeskimr_application::ports::PathsReport;
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{Direction, Permission, PermissionSet, Principal};
use codeskimr_mcp::{DependenciesArgs, RescanArgs};
use common::{FakeIndex, FakeScanner, FakeUsages, PROJECT, tools, tools_scanning, tools_using};
use serde_json::Value;

#[cfg(test)]
fn owner() -> Principal {
    Principal::local_owner()
}

#[cfg(test)]
fn of_symbol(symbol: &str) -> DependenciesArgs {
    DependenciesArgs {
        symbol: Some(symbol.to_owned()),
        layer: None,
        level: None,
        depth: None,
        from_module: None,
        to_module: None,
        direction: None,
        include_tests: None,
        project: None,
        limit: None,
        offset: None,
    }
}

#[cfg(test)]
fn of_layer(layer: &str) -> DependenciesArgs {
    DependenciesArgs {
        symbol: None,
        layer: Some(layer.to_owned()),
        ..of_symbol("")
    }
}

#[cfg(test)]
fn list(value: &Value, field: &str) -> Vec<Value> {
    value[field].as_array().unwrap().clone()
}

#[test]
fn dependencies_go_outgoing_by_default_and_mark_what_breaks_the_layering() {
    let mut args = of_symbol("1");
    args.limit = Some(3);
    let answer = tools().get_dependencies(&owner(), &args).unwrap();
    assert_eq!(answer["direction"], "outgoing");
    assert_eq!(answer["target"]["kind"], "symbol");
    assert_eq!(answer["target"]["name"], "App.Domain.Order");
    assert_eq!(answer["snapshot"]["id"], 10);
    assert_eq!(answer["total"], 3);
    assert_eq!(answer["violations"], 1);
    let found = list(&answer, "dependencies");
    assert_eq!(found[0]["qualified_name"], "App.Domain.Invoice");
    assert_eq!(found[0]["violates_layering"], false);
    assert_eq!(found[1]["layer"], "Application");
    assert_eq!(found[1]["violates_layering"], true);
    assert_eq!(found[2]["layer"], Value::Null);
}

#[test]
fn the_layers_add_up_the_other_layers_only() {
    let answer = tools().get_dependencies(&owner(), &of_symbol("1")).unwrap();
    let layers = list(&answer, "layers");
    assert_eq!(layers.len(), 1);
    assert_eq!(layers[0]["layer"], "Application");
    assert_eq!(layers[0]["count"], 2);
    assert_eq!(layers[0]["violates_layering"], true);
    assert_eq!(layers[0]["in_cycle"], true);
}

#[test]
fn incoming_dependencies_read_the_layer_edge_the_other_way() {
    let mut args = of_symbol("App.Domain.Order");
    args.direction = Some("incoming".to_owned());
    let answer = tools().get_dependencies(&owner(), &args).unwrap();
    assert_eq!(answer["direction"], "incoming");
    assert_eq!(answer["violations"], 0);
    assert_eq!(answer["layers"][0]["violates_layering"], false);
}

#[test]
fn the_question_reaches_the_index_with_the_symbol_and_the_test_flag() {
    let usages = Arc::new(FakeUsages::default());
    let tools = tools_using(
        FakeIndex {
            scanned: true,
            fail: false,
        },
        Arc::clone(&usages),
    );
    let mut args = of_symbol("1");
    args.include_tests = Some(true);
    tools.get_dependencies(&owner(), &args).unwrap();
    let asked = usages.dependencies_asked.lock().unwrap();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].symbol.get(), 1);
    assert_eq!(asked[0].direction, Direction::Outgoing);
    assert!(asked[0].include_tests);
}

#[test]
fn a_long_list_is_cut_with_a_notice_but_the_layers_stay_complete() {
    let mut args = of_symbol("1");
    args.limit = Some(1);
    let answer = tools().get_dependencies(&owner(), &args).unwrap();
    assert_eq!(list(&answer, "dependencies").len(), 1);
    assert_eq!(answer["total"], 3);
    assert_eq!(answer["notice"]["code"], "MCP-501");
    assert_eq!(answer["notice"]["params"]["total"], "3");
    assert_eq!(list(&answer, "layers").len(), 1);
}

#[test]
fn a_layer_shows_its_recorded_links() {
    let answer = tools()
        .get_dependencies(&owner(), &of_layer("Domain"))
        .unwrap();
    assert_eq!(answer["target"]["kind"], "layer");
    assert_eq!(answer["violations"], 1);
    assert_eq!(answer["layers"][0]["layer"], "Application");
    assert_eq!(answer["layers"][0]["count"], 2);
    assert_eq!(list(&answer, "dependencies").len(), 0);
}

#[test]
fn an_unknown_layer_and_a_missing_or_double_target_are_invalid_arguments() {
    let mut both = of_symbol("1");
    both.layer = Some("Domain".to_owned());
    for args in [
        of_layer("Nowhere"),
        both,
        DependenciesArgs {
            symbol: None,
            ..of_symbol("")
        },
    ] {
        let error = tools().get_dependencies(&owner(), &args).unwrap_err();
        assert_eq!(error.code(), ErrorCode::ToolArgumentsInvalid);
    }
    let mut bad = of_symbol("1");
    bad.direction = Some("sideways".to_owned());
    let error = tools().get_dependencies(&owner(), &bad).unwrap_err();
    assert_eq!(error.code(), ErrorCode::ToolArgumentsInvalid);
}

#[test]
fn an_unknown_symbol_and_an_unknown_project_have_their_own_codes() {
    let error = tools()
        .get_dependencies(&owner(), &of_symbol("App.Missing"))
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::SymbolNotFound);
    let mut elsewhere = of_symbol("1");
    elsewhere.project = Some(99);
    let error = tools().get_dependencies(&owner(), &elsewhere).unwrap_err();
    assert_eq!(error.code(), ErrorCode::ProjectNotRegistered);
}

#[test]
fn a_caller_without_read_gets_the_same_denial_for_valid_and_invalid_arguments() {
    let nobody = Principal::limited(PermissionSet::none());
    for args in [of_symbol("1"), of_layer("Nowhere"), of_symbol("")] {
        let error = tools().get_dependencies(&nobody, &args).unwrap_err();
        assert_eq!(error.code(), ErrorCode::PermissionDenied);
    }
}

#[test]
fn rescan_runs_the_scanner_and_names_snapshot_and_duration() {
    let scanner = Arc::new(FakeScanner::default());
    let answer = tools_scanning(Arc::clone(&scanner))
        .rescan(
            &owner(),
            &RescanArgs {
                project: None,
                paths: None,
            },
        )
        .unwrap();
    assert_eq!(answer["snapshot"]["id"], 11);
    assert_eq!(answer["snapshot"]["age_seconds"], 5);
    assert_eq!(answer["mode"], "incremental");
    assert_eq!(answer["files"], 3);
    assert_eq!(answer["symbols"], 40);
    assert_eq!(answer["references"], 90);
    assert!(answer["duration_ms"].is_u64());
    let asked = scanner.asked.lock().unwrap();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].1, PROJECT);
}

#[test]
fn rescan_hands_its_paths_to_the_scanner_and_names_them() {
    let scanner = Arc::new(FakeScanner::default());
    let paths = vec!["src/a.cs".to_owned(), "docs".to_owned()];
    let answer = tools_scanning(Arc::clone(&scanner))
        .rescan(
            &owner(),
            &RescanArgs {
                project: None,
                paths: Some(paths.clone()),
            },
        )
        .unwrap();
    assert_eq!(answer["paths"], serde_json::json!(paths));
    assert_eq!(*scanner.asked_paths.lock().unwrap(), vec![paths]);
}

#[test]
fn rescan_names_the_paths_that_matched_no_file_and_whether_it_ignored_them() {
    let scanner = Arc::new(FakeScanner {
        paths: PathsReport {
            unmatched: vec!["srcc/a.cs".to_owned()],
            ignored: true,
            ..PathsReport::default()
        },
        ..FakeScanner::default()
    });
    let answer = tools_scanning(scanner)
        .rescan(
            &owner(),
            &RescanArgs {
                project: None,
                paths: Some(vec!["srcc/a.cs".to_owned()]),
            },
        )
        .unwrap();
    assert_eq!(answer["unmatched_paths"], serde_json::json!(["srcc/a.cs"]));
    assert_eq!(answer["paths_ignored"], true);
}

#[test]
fn rescan_without_the_scan_permission_starts_nothing() {
    let scanner = Arc::new(FakeScanner::default());
    let reader = Principal::limited(PermissionSet::none().with(Permission::Read));
    let error = tools_scanning(Arc::clone(&scanner))
        .rescan(
            &reader,
            &RescanArgs {
                project: None,
                paths: None,
            },
        )
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::PermissionDenied);
    assert_eq!(scanner.asked.lock().unwrap().len(), 0);
}

#[test]
fn rescan_of_an_unknown_project_starts_nothing() {
    let scanner = Arc::new(FakeScanner::default());
    let error = tools_scanning(Arc::clone(&scanner))
        .rescan(
            &owner(),
            &RescanArgs {
                project: Some(99),
                paths: None,
            },
        )
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::ProjectNotRegistered);
    assert_eq!(scanner.asked.lock().unwrap().len(), 0);
}

#[test]
fn rescan_keeps_the_code_of_a_failed_scan() {
    let scanner = Arc::new(FakeScanner {
        fail: true,
        ..FakeScanner::default()
    });
    let error = tools_scanning(scanner)
        .rescan(
            &owner(),
            &RescanArgs {
                project: None,
                paths: None,
            },
        )
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::UnexpectedInternalError);
}

#[cfg(test)]
fn of_modules() -> DependenciesArgs {
    DependenciesArgs {
        symbol: None,
        level: Some("module".to_owned()),
        ..of_symbol("")
    }
}

#[test]
fn the_module_level_answers_with_rings_coupling_and_the_layering() {
    let mut args = of_modules();
    args.limit = Some(3);
    let answer = tools().get_dependencies(&owner(), &args).unwrap();
    assert_eq!(answer["level"], "module");
    assert_eq!(answer["snapshot"]["id"], 10);
    assert_eq!(answer["total"], 3);
    let modules = list(&answer, "modules");
    assert_eq!(modules[0]["name"], "App.Domain");
    assert_eq!(modules[0]["incoming"], 11);
    assert_eq!(modules[0]["outgoing"], 2);
    assert_eq!(modules[0]["in_cycle"], true);
    assert_eq!(modules[0]["layer"], "Domain");
    assert_eq!(answer["notice"], Value::Null);
}

#[test]
fn the_module_level_names_the_rings_and_the_dependencies_against_the_layering() {
    let mut args = of_modules();
    args.limit = Some(3);
    let answer = tools().get_dependencies(&owner(), &args).unwrap();
    let cycles = list(&answer, "cycles");
    assert_eq!(cycles.len(), 1);
    assert_eq!(cycles[0]["modules"][0], "App.Domain");
    assert_eq!(cycles[0]["resolution"][0]["from"], "App.Domain");
    assert_eq!(cycles[0]["resolution"][0]["count"], 2);
    let violations = list(&answer, "violations");
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0]["from_layer"], "Web");
    assert_eq!(violations[0]["to_layer"], "Domain");
}

#[test]
fn the_module_level_cuts_the_list_and_the_lists_of_a_ring_at_the_limit() {
    let mut args = of_modules();
    args.limit = Some(1);
    let answer = tools().get_dependencies(&owner(), &args).unwrap();
    assert_eq!(answer["total"], 3);
    assert_eq!(list(&answer, "modules").len(), 1);
    assert_eq!(answer["notice"]["code"], "MCP-501");
    // One ring is listed, but its modules and dependencies are cut at the limit and counted.
    assert_eq!(answer["cycles_total"], 1);
    let cycles = list(&answer, "cycles");
    assert_eq!(cycles.len(), 1);
    assert_eq!(cycles[0]["modules"].as_array().unwrap().len(), 1);
    assert_eq!(cycles[0]["modules_total"], 2);
    assert_eq!(cycles[0]["edges"].as_array().unwrap().len(), 1);
    assert_eq!(cycles[0]["edges_total"], 2);
    assert_eq!(answer["possible_cycles_total"], 0);
    assert_eq!(answer["violations_total"], 1);
}

#[test]
fn the_module_level_lists_a_whole_ring_while_it_fits_the_limit() {
    let mut args = of_modules();
    args.limit = Some(100);
    let answer = tools().get_dependencies(&owner(), &args).unwrap();
    let cycle = &list(&answer, "cycles")[0];
    assert_eq!(
        cycle["modules"].as_array().unwrap().len(),
        cycle["modules_total"]
    );
    assert_eq!(
        cycle["edges"].as_array().unwrap().len(),
        cycle["edges_total"]
    );
}

#[test]
fn the_module_level_takes_no_other_target() {
    let mut other = of_modules();
    other.layer = Some("Domain".to_owned());
    let mut unknown = of_modules();
    unknown.level = Some("package".to_owned());
    let mut direction = of_modules();
    direction.direction = Some("incoming".to_owned());
    let mut depth = of_symbol("1");
    depth.depth = Some(2);
    for args in [other, unknown, direction, depth] {
        let error = tools().get_dependencies(&owner(), &args).unwrap_err();
        assert_eq!(error.code(), ErrorCode::ToolArgumentsInvalid);
    }
}

#[cfg(test)]
fn of_places(from: &str, to: &str) -> DependenciesArgs {
    DependenciesArgs {
        from_module: Some(from.to_owned()),
        to_module: Some(to.to_owned()),
        limit: Some(3),
        ..of_modules()
    }
}

#[test]
fn the_places_of_a_module_dependency_name_file_line_and_both_symbols() {
    let args = of_places("App.Web", "App.Domain");
    let answer = tools().get_dependencies(&owner(), &args).unwrap();
    assert_eq!(answer["level"], "module");
    assert_eq!(
        (answer["from"].as_str(), answer["to"].as_str()),
        (Some("App.Web"), Some("App.Domain"))
    );
    assert_eq!(answer["total"], 2);
    let places = list(&answer, "places");
    assert_eq!(places[0]["path"], "web/Page.cs");
    assert_eq!(places[0]["line"], 8);
    assert_eq!(places[1]["line"], 20);
    assert_eq!(places[0]["from"], "App.Web.Page.Show");
    assert_eq!(places[0]["to"], "App.Domain.Invoice.Total");
    assert_eq!(answer["notice"], Value::Null);
}

#[test]
fn a_limit_cuts_the_places_and_says_so() {
    let mut args = of_places("App.Web", "App.Domain");
    args.limit = Some(1);
    let answer = tools().get_dependencies(&owner(), &args).unwrap();
    assert_eq!(answer["total"], 2);
    assert_eq!(list(&answer, "places").len(), 1);
    assert_eq!(answer["notice"]["code"], "MCP-501");
}

#[test]
fn one_module_alone_or_a_module_without_the_level_is_refused_by_name() {
    let mut only_from = of_modules();
    only_from.from_module = Some("App.Web".to_owned());
    let mut only_to = of_modules();
    only_to.to_module = Some("App.Domain".to_owned());
    let mut no_level = of_places("App.Web", "App.Domain");
    no_level.level = None;
    no_level.symbol = Some("1".to_owned());
    let details: Vec<String> = [only_from, only_to, no_level]
        .iter()
        .map(|args| {
            let error = tools().get_dependencies(&owner(), args).unwrap_err();
            assert_eq!(error.code(), ErrorCode::ToolArgumentsInvalid);
            error.report().params["detail"].clone()
        })
        .collect();
    assert_eq!(details, ["to_module", "from_module", "from_module"]);
}
