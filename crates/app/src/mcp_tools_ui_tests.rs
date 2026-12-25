//! The commands of the switches of the MCP tools of the app (ADR 0295): only a person sets a
//! switch (the proof of the UI is needed whoever calls), every tool starts on, a name that is no
//! tool is refused, and the tool of the rules of the project cannot be switched off.

use std::num::NonZeroU32;
use std::sync::Arc;

use codeskimr_application::ports::ArchitectureSettings;
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{ArchitectureWrite, ProjectId};
use codeskimr_mcp::GROUPED_TOOLS;
use codeskimr_screens::mcp_tools::{McpToolPorts, McpToolsOut, McpToolsSetIn};
use codeskimr_screens::mcp_tools_project::McpToolsProjectSetIn;
use codeskimr_storage::SqliteStore;
use serde_json::{Value, json};

use crate::architecture_ui_tests::DENIED;
use crate::architecture_ui_tests::NO_PROOF;
use crate::mcp_tools_service::tool_ports;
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
    tool_ports(&store, &fixture.locations).unwrap()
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
fn a_caller_without_the_right_to_read_gets_no_answer_about_a_project() {
    let fixture = Fixture::installed(None);
    let project = fixture.scanned();
    let input = json!({ "project": project });
    assert_eq!(
        fixture.call_as(principal::nobody(), "mcp_tools.project_get", input.clone()),
        Err(DENIED)
    );
    assert!(
        fixture
            .call_as(principal::reader(), "mcp_tools.project_get", input)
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

fn project_view(
    ports: &McpToolPorts,
    project: u64,
) -> codeskimr_screens::mcp_tools_project::McpToolsProjectOut {
    ports.project_shown(ProjectId::new(project)).unwrap()
}

fn project_tool<'a>(
    shown: &'a codeskimr_screens::mcp_tools_project::McpToolsProjectOut,
    tool: &str,
) -> &'a codeskimr_screens::mcp_tools::ToolOut {
    shown
        .groups
        .iter()
        .flat_map(|group| &group.tools)
        .find(|entry| entry.name == tool)
        .unwrap()
}

fn project_change(ports: &McpToolPorts, project: u64, tools: &[&str], on: bool) {
    let input = McpToolsProjectSetIn {
        project,
        change: McpToolsSetIn {
            tools: tools.iter().map(|name| (*name).to_owned()).collect(),
            on,
        },
    };
    ports.project_changed(&input).unwrap();
}

#[test]
fn a_project_reads_on_and_writes_off_until_a_person_switches_it() {
    let fixture = Fixture::installed(None);
    let project = fixture.scanned();
    let ports = ports(&fixture);
    let shown = project_view(&ports, project);
    assert!(!shown.own);
    assert!(project_tool(&shown, "check_rules").on);
    assert!(!project_tool(&shown, WRITING).on);
    // Switching a writing tool on does not offer it while its older switch is still off.
    project_change(&ports, project, &[WRITING], true);
    let shown = project_view(&ports, project);
    assert!(shown.own);
    assert!(project_tool(&shown, WRITING).on && project_tool(&shown, WRITING).older_off);
    project_change(&ports, project, &["check_rules"], false);
    assert!(!project_tool(&project_view(&ports, project), "check_rules").on);
    let reset = ports.project_reset(ProjectId::new(project)).unwrap();
    assert!(!reset.own);
    assert!(project_tool(&reset, "check_rules").on);
}

#[test]
fn what_the_app_switched_off_is_locked_in_the_project() {
    let fixture = Fixture::installed(None);
    let project = fixture.scanned();
    let ports = ports(&fixture);
    // Even the own "on" of the project does not pass what the app switched off.
    project_change(&ports, project, &["rescan"], true);
    change(&ports, &["rescan"], false).unwrap();
    let shown = project_view(&ports, project);
    let rescan = project_tool(&shown, "rescan");
    assert!(rescan.locked && !rescan.on);
    assert!(!project_tool(&shown, "check_rules").locked);
}

#[test]
fn an_older_switch_that_a_person_set_counts_as_the_own_on_of_the_project() {
    let fixture = Fixture::installed(None);
    let project = fixture.scanned();
    let store =
        Arc::new(SqliteStore::open(&fixture.locations.database(), NonZeroU32::MIN).unwrap());
    store
        .set_architecture_write(ProjectId::new(project), ArchitectureWrite::Full)
        .unwrap();
    let ports = tool_ports(&store, &fixture.locations).unwrap();
    let shown = project_view(&ports, project);
    assert!(project_tool(&shown, "edit_architecture").on);
    assert!(!project_tool(&shown, "edit_architecture").older_off);
    project_change(&ports, project, &["edit_architecture"], false);
    assert!(!project_tool(&project_view(&ports, project), "edit_architecture").on);
}

#[test]
fn the_project_commands_need_the_proof_of_the_ui_and_a_known_project() {
    let fixture = Fixture::installed(None);
    let project = fixture.scanned();
    for id in ["mcp_tools.project_set", "mcp_tools.project_reset"] {
        let input = json!({ "project": project, "tools": [WRITING], "on": true });
        assert_eq!(
            fixture.call_as(principal::resolve(), id, input),
            Err(NO_PROOF)
        );
    }
    let shown = fixture
        .call("mcp_tools.project_get", json!({ "project": project }))
        .unwrap();
    assert_eq!(state_of(&shown, WRITING), Some(false));
    let ports = ports(&fixture);
    assert!(ports.project_shown(ProjectId::new(project + 99)).is_err());
}

#[test]
fn every_tool_tells_how_much_it_adds_to_the_list_an_agent_reads() {
    let fixture = Fixture::installed(None);
    let shown = ports(&fixture).app_shown().unwrap();
    let silent: Vec<_> = shown
        .groups
        .iter()
        .flat_map(|group| &group.tools)
        .filter(|tool| tool.bytes == 0)
        .map(|tool| tool.name)
        .collect();
    assert!(silent.is_empty(), "no size for {silent:?}");
}
