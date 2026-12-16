//! `codeskimr agent-setup`: the text and the JSON it prints.

use std::path::{Path, PathBuf};

use codeskimr_cli::{AgentSetupArgs, GlobalOptions};
use codeskimr_i18n::Messages;
use serde_json::Value;

use crate::agent_setup_cli::run_agent_setup;
use crate::annotations_cli::Surroundings;
use crate::mcp_http_tests::locations;

fn run(args: &AgentSetupArgs, language: &str) -> String {
    let global = GlobalOptions::default();
    let root = tempfile::tempdir().unwrap();
    let locations = locations(&root.path().join("data"));
    let messages = Messages::load().unwrap();
    let around = Surroundings {
        global: &global,
        locations: &locations,
        messages: &messages,
        language,
    };
    run_agent_setup(args, &around, Path::new("/work/shop")).unwrap()
}

#[test]
fn the_text_names_each_file_and_says_that_nothing_was_written() {
    let text = run(&AgentSetupArgs::default(), "en");
    for file in [".mcp.json", "CLAUDE.md", ".claude/settings.json"] {
        assert!(text.contains(file), "{file}");
    }
    assert!(text.contains("\"/work/shop\""));
    assert!(text.contains("wrote nothing"));
    assert!(run(&AgentSetupArgs::default(), "de").contains("hat nichts geschrieben"));
}

#[test]
fn json_has_the_parts_and_the_project_folder_of_the_argument() {
    let args = AgentSetupArgs {
        project: Some(PathBuf::from("/other")),
        core_tools: true,
        json: true,
    };
    let answer: Value = serde_json::from_str(&run(&args, "en")).unwrap();
    assert_eq!(answer["parts"].as_array().unwrap().len(), 3);
    let entry: Value =
        serde_json::from_str(answer["parts"][0]["content"].as_str().unwrap()).unwrap();
    assert_eq!(entry["mcpServers"]["codeskimr"]["args"][2], "/other");
    assert_eq!(entry["mcpServers"]["codeskimr"]["args"][4], "core");
}
