use super::*;

#[test]
fn the_parts_come_in_the_order_of_the_setup() {
    let ids: Vec<_> = agent_setup("/work/shop", false)
        .iter()
        .map(|part| part.id)
        .collect();
    assert_eq!(ids, ["mcp", "instructions", "hooks"]);
}

#[test]
fn the_entry_of_the_server_names_the_folder_and_is_valid_json() {
    let parts = agent_setup("/work/shop", false);
    let entry: Value = serde_json::from_str(&parts[0].content).unwrap();
    let args = &entry["mcpServers"]["codeskimr"]["args"];
    assert_eq!(args, &json!(["mcp", "--project", "/work/shop"]));
}

#[test]
fn a_folder_with_quotes_and_backslashes_stays_valid_json() {
    let folder = "C:\\Work\\\"shop\"";
    let parts = agent_setup(folder, false);
    let entry: Value = serde_json::from_str(&parts[0].content).unwrap();
    assert_eq!(entry["mcpServers"]["codeskimr"]["args"][2], folder);
}

#[test]
fn the_short_tool_list_adds_the_option() {
    let parts = agent_setup("/work/shop", true);
    let entry: Value = serde_json::from_str(&parts[0].content).unwrap();
    let args = entry["mcpServers"]["codeskimr"]["args"].as_array().unwrap();
    assert_eq!(&args[3..], [json!("--tools"), json!("core")]);
}

#[test]
fn the_example_hooks_are_valid_json_and_the_instructions_name_the_workflow() {
    let parts = agent_setup("/work/shop", false);
    assert!(serde_json::from_str::<Value>(&parts[2].content).is_ok());
    assert!(parts[1].content.contains("verify_change"));
    assert!(parts[1].content.contains("get_context"));
}
