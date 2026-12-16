use super::*;
use crate::consts::{TOOL_EDIT_ARCHITECTURE, TOOL_FIND_USAGES};

#[test]
fn all_offers_every_tool() {
    assert!(ToolProfile::All.offers(TOOL_EDIT_ARCHITECTURE));
    assert!(ToolProfile::All.offers("anything"));
}

#[test]
fn core_offers_the_daily_tools_and_not_the_writing_ones() {
    assert!(ToolProfile::Core.offers(TOOL_FIND_USAGES));
    assert!(!ToolProfile::Core.offers(TOOL_EDIT_ARCHITECTURE));
}

#[test]
fn the_core_tools_are_all_different() {
    let mut names = CORE_TOOLS.to_vec();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), CORE_TOOLS.len());
}
