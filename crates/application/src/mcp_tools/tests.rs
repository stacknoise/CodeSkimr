use super::*;

const READ: GroupedTool = GroupedTool {
    name: "read_one",
    group: ToolGroup::SearchRead,
};
const WRITE: GroupedTool = GroupedTool {
    name: "write_one",
    group: ToolGroup::WriteInstructions,
};

fn switches(entries: &[(&str, bool)]) -> ToolSwitches {
    entries
        .iter()
        .map(|(name, on)| ((*name).to_owned(), *on))
        .collect()
}

fn off(app: &ToolSwitches, project: &ToolSwitches, held_off: &[&'static str]) -> Vec<&'static str> {
    let inputs = ToolSwitchInputs {
        app,
        project,
        held_off,
    };
    tools_off(&[READ, WRITE], &inputs).into_iter().collect()
}

#[test]
fn a_reading_tool_is_on_while_nobody_switched_it() {
    assert_eq!(off(&switches(&[]), &switches(&[]), &[]), vec!["write_one"]);
}

#[test]
fn a_writing_tool_stays_off_in_a_project_that_did_not_switch_it_on_even_if_the_app_has_everything_on()
 {
    let app = switches(&[("read_one", true), ("write_one", true)]);
    assert_eq!(off(&app, &switches(&[]), &[]), vec!["write_one"]);
}

#[test]
fn the_project_switches_a_writing_tool_on_only_below_the_app() {
    let project = switches(&[("write_one", true)]);
    assert_eq!(off(&switches(&[]), &project, &[]), Vec::<&str>::new());
    let app = switches(&[("write_one", false)]);
    assert_eq!(off(&app, &project, &[]), vec!["write_one"]);
}

#[test]
fn the_app_switches_a_reading_tool_off_for_every_project() {
    let app = switches(&[("read_one", false)]);
    let project = switches(&[("read_one", true), ("write_one", true)]);
    assert_eq!(off(&app, &project, &[]), vec!["read_one"]);
}

#[test]
fn the_project_takes_a_reading_tool_away() {
    let project = switches(&[("read_one", false), ("write_one", true)]);
    assert_eq!(off(&switches(&[]), &project, &[]), vec!["read_one"]);
}

#[test]
fn an_older_switch_that_is_off_holds_the_tool_off() {
    let project = switches(&[("write_one", true)]);
    assert_eq!(
        off(&switches(&[]), &project, &["write_one"]),
        vec!["write_one"]
    );
}
