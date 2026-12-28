//! `find_usages` and `impact_of_change` against fake ports.

#[cfg(test)]
mod common;

use std::sync::Arc;

use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{Direction, Principal};
use codeskimr_mcp::{ImpactArgs, UsagesArgs};
use common::{
    FakeIndex, FakeUsages, break_the_project_file, have_no_bridge_rules, tools, tools_using,
};
use serde_json::Value;

#[cfg(test)]
fn owner() -> Principal {
    Principal::local_owner()
}

#[cfg(test)]
fn usages(symbol: &str) -> UsagesArgs {
    UsagesArgs {
        symbol: symbol.to_owned(),
        direction: None,
        depth: None,
        include_tests: None,
        project: None,
        limit: None,
        offset: None,
    }
}

#[cfg(test)]
fn impact(symbol: &str, limit: Option<u32>) -> ImpactArgs {
    ImpactArgs {
        symbol: symbol.to_owned(),
        project: None,
        limit,
        offset: None,
    }
}

#[cfg(test)]
fn list(value: &Value, field: &str) -> Vec<Value> {
    value[field].as_array().unwrap().clone()
}

#[cfg(test)]
fn scanned() -> FakeIndex {
    FakeIndex {
        scanned: true,
        fail: false,
    }
}

#[test]
fn usages_show_kind_confidence_and_one_based_location() {
    let answer = tools().find_usages(&owner(), &usages("1")).unwrap();
    let first = &answer["usages"][0];
    assert_eq!(first["kind"], "call");
    assert_eq!(first["confidence"], "certain");
    assert_eq!(first["path"], "src/app/service.cs");
    assert_eq!(first["line"], 12);
    assert_eq!(first["column"], 8);
    assert_eq!(
        first["from"]["qualified_name"],
        "App.Application.Service.Run"
    );
    assert_eq!(first["to"]["kind"], "class");
    assert_eq!(answer["symbol"]["qualified_name"], "App.Domain.Order");
    assert_eq!(answer["snapshot"]["id"], 10);
}

#[test]
fn a_probable_usage_is_marked_as_such() {
    let answer = tools().find_usages(&owner(), &usages("1")).unwrap();
    assert_eq!(answer["usages"][1]["confidence"], "probable");
}

#[test]
fn usages_default_to_incoming_depth_one_without_tests() {
    let used = Arc::new(FakeUsages::default());
    let answer = tools_using(scanned(), used.clone())
        .find_usages(&owner(), &usages("App.Domain.Order"))
        .unwrap();
    let (query, limit) = used.asked.lock().unwrap()[0];
    assert_eq!(query.direction, Direction::Incoming);
    assert_eq!((query.depth, query.include_tests, limit), (1, false, 3));
    assert_eq!(answer["direction"], "incoming");
    assert_eq!(answer["depth"], 1);
    assert_eq!(answer["total"], 3);
}

#[test]
fn usages_pass_direction_depth_and_tests_on() {
    let used = Arc::new(FakeUsages::default());
    let args = UsagesArgs {
        direction: Some("outgoing".to_owned()),
        depth: Some(2),
        include_tests: Some(true),
        ..usages("1")
    };
    let answer = tools_using(scanned(), used.clone())
        .find_usages(&owner(), &args)
        .unwrap();
    let (query, _) = used.asked.lock().unwrap()[0];
    assert_eq!(query.direction, Direction::Outgoing);
    assert_eq!((query.depth, query.include_tests), (2, true));
    assert_eq!(answer["direction"], "outgoing");
    assert_eq!(answer["include_tests"], true);
    assert_eq!(list(&answer, "usages"), Vec::<Value>::new());
}

#[test]
fn usages_cut_at_the_limit_and_say_so() {
    let answer = tools().find_usages(&owner(), &usages("1")).unwrap();
    assert_eq!(list(&answer, "usages").len(), 2);
    assert_eq!(answer["total"], 3);
    assert_eq!(answer["notice"]["code"], "MCP-501");
    assert_eq!(answer["notice"]["params"]["total"], "3");
}

#[test]
fn usages_are_read_in_pages_with_next_offset() {
    let first = tools().find_usages(&owner(), &usages("1")).unwrap();
    assert_eq!(first["next_offset"], 2);
    let second = tools()
        .find_usages(
            &owner(),
            &UsagesArgs {
                offset: Some(2),
                ..usages("1")
            },
        )
        .unwrap();
    assert_eq!(list(&second, "usages").len(), 1);
    assert!(second["next_offset"].is_null());
    assert_eq!(second["total"], 3);
    let mut seen: Vec<Value> = list(&first, "usages");
    seen.extend(list(&second, "usages"));
    assert_eq!(seen.len(), 3);
    assert_ne!(seen[1], seen[2]);
}

#[test]
fn impact_is_read_in_pages_with_next_offset() {
    let first = tools()
        .impact_of_change(&owner(), &impact("1", Some(1)))
        .unwrap();
    let next = first["next_offset"].as_u64();
    assert_eq!(next, Some(1));
    assert_eq!(first["probable_end"].as_u64(), Some(0));
    let args = ImpactArgs {
        offset: Some(1),
        ..impact("1", Some(1))
    };
    let second = tools().impact_of_change(&owner(), &args).unwrap();
    assert_ne!(list(&first, "symbols"), list(&second, "symbols"));
}

#[test]
fn usages_hold_depth_and_limit_to_the_maximum_and_say_so() {
    let used = Arc::new(FakeUsages::default());
    let args = UsagesArgs {
        depth: Some(50),
        limit: Some(50),
        ..usages("1")
    };
    let answer = tools_using(scanned(), used.clone())
        .find_usages(&owner(), &args)
        .unwrap();
    let (query, limit) = used.asked.lock().unwrap()[0];
    assert_eq!((query.depth, limit), (3, 4));
    assert_eq!(answer["depth"], 3);
    assert_eq!(answer["notice"]["code"], "MCP-501");
    assert_eq!(answer["notice"]["params"]["depth"], "3");
}

#[test]
fn a_complete_answer_has_no_notice() {
    let args = UsagesArgs {
        limit: Some(3),
        ..usages("1")
    };
    let answer = tools().find_usages(&owner(), &args).unwrap();
    assert!(answer["notice"].is_null());
}

#[test]
fn usages_reject_bad_arguments_with_the_argument_name() {
    let bad = [
        (
            UsagesArgs {
                depth: Some(0),
                ..usages("1")
            },
            "depth",
        ),
        (
            UsagesArgs {
                direction: Some("sideways".to_owned()),
                ..usages("1")
            },
            "direction",
        ),
        (usages(""), "symbol"),
    ];
    for (args, name) in bad {
        let error = tools().find_usages(&owner(), &args).unwrap_err();
        assert_eq!(error.code(), ErrorCode::ToolArgumentsInvalid);
        assert_eq!(error.report().params["detail"], name);
    }
}

#[test]
fn usages_of_an_unknown_symbol_are_an_error_not_an_empty_list() {
    let error = tools().find_usages(&owner(), &usages("999")).unwrap_err();
    assert_eq!(error.code(), ErrorCode::SymbolNotFound);
    let project = UsagesArgs {
        project: Some(9),
        ..usages("1")
    };
    let error = tools().find_usages(&owner(), &project).unwrap_err();
    assert_eq!(error.code(), ErrorCode::ProjectNotRegistered);
}

#[test]
fn impact_groups_by_layer_and_marks_public_interfaces() {
    let used = Arc::new(FakeUsages::default());
    let answer = tools_using(scanned(), used.clone())
        .impact_of_change(&owner(), &impact("1", Some(3)))
        .unwrap();
    assert_eq!(used.impact_asked.lock().unwrap()[0], (3, 4));
    let symbols = list(&answer, "symbols");
    assert_eq!(symbols[0]["layer"], "Application");
    assert_eq!(symbols[0]["public_interface"], true);
    assert_eq!(symbols[1]["public_interface"], false);
    assert_eq!(symbols[2]["layer"], "Domain");
    assert_eq!(
        answer["layers"][0],
        serde_json::json!({"layer": "Application", "count": 2})
    );
    assert_eq!(
        answer["layers"][1],
        serde_json::json!({"layer": "Domain", "count": 1})
    );
    assert_eq!(answer["public_interfaces"], 2);
    assert_eq!(answer["total"], 4);
    assert_eq!(answer["depth"], 3);
    assert_eq!(answer["notice"]["code"], "MCP-501");
}

#[test]
fn the_layers_of_an_impact_count_every_reached_symbol_not_only_the_page() {
    let answer = tools()
        .impact_of_change(&owner(), &impact("1", Some(1)))
        .unwrap();
    assert_eq!(list(&answer, "symbols").len(), 1);
    assert_eq!(
        answer["layers"],
        serde_json::json!([
            {"layer": "Application", "count": 2},
            {"layer": "Domain", "count": 1}
        ])
    );
}

#[test]
fn impact_of_an_unknown_symbol_is_an_error() {
    let error = tools()
        .impact_of_change(&owner(), &impact("999", None))
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::SymbolNotFound);
    let error = tools()
        .impact_of_change(&owner(), &impact("", None))
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::ToolArgumentsInvalid);
}

#[test]
fn an_unscanned_project_has_no_usages() {
    let index = FakeIndex {
        scanned: false,
        fail: false,
    };
    let error = tools_using(index, Arc::new(FakeUsages::default()))
        .find_usages(&owner(), &usages("1"))
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::ProjectNotScanned);
}

#[test]
fn usages_count_verified_and_unchecked_apart_and_list_verified_first() {
    let mut args = usages("1");
    args.limit = Some(10);
    let answer = tools().find_usages(&owner(), &args).unwrap();
    assert_eq!(answer["usages"][0]["verified"], true);
    assert_eq!(answer["usages"][1]["verified"], false);
    assert_eq!(answer["verified"], 1);
    assert_eq!(answer["unchecked"], 2);
    assert_eq!(answer["preliminary"], true);
}

#[test]
fn impact_counts_verified_and_unchecked_apart() {
    let answer = tools()
        .impact_of_change(&owner(), &impact("1", Some(10)))
        .unwrap();
    assert_eq!(answer["symbols"][0]["verified"], true);
    assert_eq!(answer["verified"], 1);
    assert_eq!(answer["unchecked"], 2);
    assert_eq!(answer["preliminary"], true);
}

#[test]
fn a_provider_shows_its_consumers_over_the_bridge_apart_from_its_usages() {
    let answer = tools().find_usages(&owner(), &usages("1")).unwrap();
    let bridge = &answer["via_bridge"];
    assert_eq!(bridge["total"], 1);
    let first = &bridge["usages"][0];
    assert_eq!(first["origin"], "bridge");
    assert_eq!(first["certainty"], "declared");
    assert_eq!(first["rule"], "orders");
    assert_eq!(first["kind"], "route");
    assert_eq!(first["contract"], "GET /api/orders");
    assert_eq!(first["other"]["qualified_name"], "App.Domain.Invoice");
}

#[test]
fn bridge_usages_never_count_as_verified_usages() {
    let plain = tools().find_usages(&owner(), &usages("1")).unwrap();
    assert!(
        list(&plain, "usages")
            .iter()
            .all(|usage| usage["origin"].is_null())
    );
    assert_eq!(plain["total"], 3);
}

#[test]
fn a_rule_that_is_too_wide_is_reported_with_its_code() {
    let answer = tools().find_usages(&owner(), &usages("1")).unwrap();
    let notice = &answer["via_bridge"]["notices"][0];
    assert_eq!(notice["code"], "CFG-107");
    assert_eq!(notice["params"]["rule"], "wide");
    assert_eq!(notice["params"]["links"], "900");
}

#[test]
fn a_consumer_shows_its_providers_when_asked_outgoing() {
    let mut args = usages("5");
    args.direction = Some("outgoing".to_owned());
    let answer = tools().find_usages(&owner(), &args).unwrap();
    assert_eq!(answer["via_bridge"]["usages"][0]["other"]["id"], 1);
}

#[test]
fn the_impact_of_a_provider_names_what_uses_it_over_a_bridge() {
    let answer = tools()
        .impact_of_change(&owner(), &impact("1", None))
        .unwrap();
    assert_eq!(answer["via_bridge"]["total"], 1);
}

#[test]
fn a_project_file_that_cannot_be_read_does_not_stop_the_usages() {
    break_the_project_file();
    let answer = tools().find_usages(&owner(), &usages("1")).unwrap();
    assert_eq!(answer["total"], 3);
    assert_eq!(answer["via_bridge"]["total"], 0);
    assert_eq!(answer["via_bridge"]["notices"][0]["code"], "CFG-102");
    let impact = tools()
        .impact_of_change(&owner(), &impact("1", None))
        .unwrap();
    assert_eq!(impact["via_bridge"]["notices"][0]["code"], "CFG-102");
}

#[test]
fn get_bridges_lists_every_rule_with_its_links_and_a_sample() {
    let answer = tools()
        .get_bridges(&owner(), &codeskimr_mcp::ProjectArgs { project: None })
        .unwrap();
    assert_eq!(answer["max_links"], 500);
    let rules = list(&answer, "rules");
    assert_eq!(rules.len(), 2, "two rules: {answer}");
    let (orders, wide) = (&rules[0], &rules[1]);
    assert_eq!(orders["name"], "orders");
    assert_eq!(orders["kind"], "route");
    assert_eq!(orders["links"], 1);
    assert_eq!(
        orders["sample"][0]["from"]["qualified_name"],
        "App.Domain.Invoice"
    );
    assert_eq!(orders["sample"][0]["to"]["id"], 1);
    assert_eq!(wide["code"], "CFG-107");
    assert_eq!(wide["links"], 900);
    assert_eq!(list(wide, "sample").len(), 0);
}

#[test]
fn get_bridges_of_a_project_without_rules_is_an_empty_list() {
    have_no_bridge_rules();
    let answer = tools()
        .get_bridges(&owner(), &codeskimr_mcp::ProjectArgs { project: None })
        .unwrap();
    assert_eq!(list(&answer, "rules").len(), 0);
    assert_eq!(answer["max_links"], 500);
}

#[test]
fn get_bridges_of_an_unreadable_project_file_is_the_error_of_the_file() {
    break_the_project_file();
    let error = tools()
        .get_bridges(&owner(), &codeskimr_mcp::ProjectArgs { project: None })
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::ConfigParseFailed);
}

#[test]
fn an_answer_tells_how_far_level_two_checked_each_language() {
    let answer = tools().find_usages(&owner(), &usages("1")).unwrap();
    let languages = answer["reliability"]["languages"].as_array().unwrap();
    let state = |name: &str| {
        languages
            .iter()
            .find(|language| language["language"] == name)
            .map(|language| language["level2"].clone())
    };
    // The report says level 2 checked csharp but 2 files changed meanwhile; it skipped go. The
    // symbol is C#, so only C# is listed: the state of Go says nothing about this answer.
    assert_eq!(state("csharp"), Some(Value::from("partly")));
    assert_eq!(state("go"), None);
    assert_eq!(languages.len(), 1);
    assert_eq!(answer["reliability"]["syntax_error_files"], 2);
    // A filled answer carries no note.
    assert!(answer["reliability"].get("empty_note").is_none());
}

#[test]
fn an_empty_answer_says_that_nothing_found_is_no_proof() {
    let args = UsagesArgs {
        direction: Some("outgoing".to_owned()),
        ..usages("1")
    };
    let answer = tools().find_usages(&owner(), &args).unwrap();
    assert_eq!(answer["total"], 0);
    let note = answer["reliability"]["empty_note"].as_str().unwrap();
    assert!(note.contains("not proof"), "{note}");
}

#[test]
fn impact_carries_the_reliability_block_too() {
    let impact = tools()
        .impact_of_change(
            &owner(),
            &ImpactArgs {
                symbol: "1".to_owned(),
                project: None,
                limit: None,
                offset: None,
            },
        )
        .unwrap();
    assert!(impact["reliability"]["languages"].is_array());
}
