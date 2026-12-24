use std::collections::BTreeSet;

use codeskimr_application::mcp_tools::{ToolSwitchInputs, tools_off};
use codeskimr_application::ports::ToolSwitches;

use super::*;
use crate::tool_overview_standard;

#[test]
fn every_tool_of_the_list_has_exactly_one_group_and_no_group_names_a_missing_tool() {
    let listed: BTreeSet<String> = tool_overview_standard()
        .unwrap()
        .names
        .into_iter()
        .collect();
    let grouped: Vec<&str> = GROUPED_TOOLS.iter().map(|tool| tool.name).collect();
    let distinct: BTreeSet<&str> = grouped.iter().copied().collect();
    assert_eq!(grouped.len(), distinct.len(), "a tool has two groups");
    let named: BTreeSet<String> = distinct.iter().map(|name| (*name).to_owned()).collect();
    assert_eq!(named, listed);
}

#[test]
fn a_writing_tool_is_off_in_a_project_without_a_switch_even_if_the_app_has_everything_on() {
    let app: ToolSwitches = GROUPED_TOOLS
        .iter()
        .map(|tool| (tool.name.to_owned(), true))
        .collect();
    let inputs = ToolSwitchInputs {
        app: &app,
        project: &ToolSwitches::new(),
        held_off: &[],
    };
    let off = tools_off(&GROUPED_TOOLS, &inputs);
    let writing: BTreeSet<&str> = GROUPED_TOOLS
        .iter()
        .filter(|tool| tool.group.writes())
        .map(|tool| tool.name)
        .collect();
    assert_eq!(off, writing);
}
