//! The commands of the switches of the MCP tools of the app (ADR 0295): only a person sets a
//! switch (the proof of the UI is needed whoever calls), every tool starts on, a name that is no
//! tool is refused, and the tool of the rules of the project cannot be switched off.

use std::num::NonZeroU32;
use std::sync::Arc;

use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_mcp::GROUPED_TOOLS;
use codeskimr_screens::mcp_tools::{McpToolPorts, McpToolsOut, McpToolsSetIn};
use codeskimr_storage::SqliteStore;
use serde_json::{Value, json};

use crate::architecture_ui_tests::DENIED;
use crate::architecture_ui_tests::NO_PROOF;
use crate::principal;
use crate::ui_commands::tests::Fixture;

const SET: &str = "mcp_tools.app_set";
const GET: &str = "mcp_tools.app_get";
const RULES: &str = "get_instructions";
const WRITING: &str = "sync_explanations";

fn state_of(shown: &Value, tool: &str) -> Option<bool> {
    shown["groups"]
        .as_array()?
        .iter()
        .flat_map(|group| group["tools"].as_array().into_iter().flatten())
        .find(|entry| entry["name"] == tool)
        .and_then(|entry| entry["on"].as_bool())
}

#[test]
fn nobody_sets_a_switch_without_the_proof_of_the_ui() {
    let fixture = Fixture::installed(None);
    let input = json!({ "tools": [WRITING], "on": false });
    for caller in [
        principal::resolve,
        principal::remote_client,
        principal::browser_client,
        principal::nobody,
    ] {
        assert_eq!(fixture.call_as(caller(), SET, input.clone()), Err(NO_PROOF));
    }
}

fn ports(fixture: &Fixture) -> McpToolPorts {
    let store =
        Arc::new(SqliteStore::open(&fixture.locations.database(), NonZeroU32::MIN).unwrap());
    McpToolPorts {
        settings: store,
        tools: GROUPED_TOOLS,
    }
}

fn change(ports: &McpToolPorts, tools: &[&str], on: bool) -> Result<McpToolsOut, ErrorCode> {
    let input = McpToolsSetIn {
        tools: tools.iter().map(|name| (*name).to_owned()).collect(),
        on,
    };
    ports.app_changed(&input).map_err(|error| error.code())
}

fn is_on(shown: &McpToolsOut, tool: &str) -> Option<bool> {
    shown
        .groups
        .iter()
        .flat_map(|group| &group.tools)
        .find(|entry| entry.name == tool)
        .map(|entry| entry.on)
}

#[test]
fn every_tool_starts_on_and_a_person_switches_tools_off_and_on() {
    let fixture = Fixture::installed(None);
    let ports = ports(&fixture);
    let shown = ports.app_shown().unwrap();
    assert_eq!(
        shown.groups.len(),
        6,
        "the group of releases has no tool yet"
    );
    assert!(
        shown
            .groups
            .iter()
            .flat_map(|group| &group.tools)
            .all(|tool| tool.on)
    );
    assert_eq!(shown.groups.iter().filter(|group| group.writes).count(), 3);
    let off = change(&ports, &[WRITING, "rescan"], false).unwrap();
    assert_eq!(is_on(&off, WRITING), Some(false));
    assert_eq!(is_on(&off, "rescan"), Some(false));
    assert_eq!(is_on(&off, "check_rules"), Some(true));
    let on = change(&ports, &[WRITING], true).unwrap();
    assert_eq!(is_on(&on, WRITING), Some(true));
    assert_eq!(is_on(&on, "rescan"), Some(false));
    // The command answers the same as the port.
    let shown = fixture.call(GET, Value::Null).unwrap();
    assert_eq!(state_of(&shown, "rescan"), Some(false));
}

#[test]
fn an_unknown_name_and_the_rules_of_the_project_cannot_be_switched_off() {
    let fixture = Fixture::installed(None);
    let ports = ports(&fixture);
    for tools in [vec!["no_such_tool"], vec![RULES], vec![WRITING, RULES]] {
        assert_eq!(
            change(&ports, &tools, false).unwrap_err(),
            ErrorCode::RequestInvalid,
            "{tools:?}"
        );
    }
    // Nothing was changed by the refused call that also named a valid tool.
    let shown = ports.app_shown().unwrap();
    assert_eq!(is_on(&shown, WRITING), Some(true));
    assert_eq!(is_on(&shown, RULES), Some(true));
    assert!(change(&ports, &[RULES], true).is_ok());
}

#[test]
fn reading_needs_the_right_to_read() {
    let fixture = Fixture::installed(None);
    assert_eq!(
        fixture.call_as(principal::nobody(), GET, Value::Null),
        Err(DENIED)
    );
    assert!(
        fixture
            .call_as(principal::reader(), GET, Value::Null)
            .is_ok()
    );
}

#[test]
fn the_tool_of_the_rules_is_the_one_that_the_mcp_server_offers() {
    let named = GROUPED_TOOLS
        .iter()
        .any(|tool| tool.name == codeskimr_application::mcp_tools::RULES_TOOL);
    assert!(
        named,
        "the tool of the rules must be a grouped tool of the MCP server"
    );
}
