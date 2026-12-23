//! The layers of the project file reach a `rescan` over MCP like they reach `codeskimr scan`.

use std::fs;
use std::sync::Arc;

use codeskimr_application::config::PROJECT_CONFIG_FILE;
use codeskimr_application::ports::ProjectRepository;
use codeskimr_domain::ProjectId;
use codeskimr_i18n::Messages;
use codeskimr_mcp::{ArchitectureArgs, RescanArgs, Tools};
use serde_json::Value;

use crate::annotations_cli_tests::scanned;
use crate::config_files;
use crate::mcp::project_tools;
use crate::principal;
use crate::wiring::open_store;

const TARGET: &str = "namespace Demo.Data;\n\npublic class Target\n{\n    public static int Do(int x)\n    {\n        return x + 1;\n    }\n}\n";
const CALLER: &str = "using Demo.Data;\n\nnamespace Demo.Pages;\n\npublic class Caller\n{\n    public int Run()\n    {\n        return Target.Do(1);\n    }\n}\n";
const LAYERS: &str = "[[layers]]\nname = \"Pages\"\nnamespaces = [\"Demo.Pages\"]\nmay_use = [\"Data\"]\n\n[[layers]]\nname = \"Data\"\nnamespaces = [\"Demo.Data\"]\nmay_use = []\n";
const PROJECT: u64 = 1;

fn tools_over(done: &crate::annotations_cli_tests::Scanned) -> Tools {
    let config = config_files::load(&done.data, &done.global, Some(&done.folder)).unwrap();
    let store = open_store(&done.data, &config).unwrap();
    let messages = Arc::new(Messages::load().unwrap());
    let project = store.project(ProjectId::new(PROJECT)).unwrap();
    project_tools(store, &config, (&done.data, &messages), project.id).unwrap()
}

fn architecture(tools: &Tools) -> Value {
    let args = ArchitectureArgs {
        project: Some(PROJECT),
        limit: None,
        offset: None,
    };
    tools
        .get_architecture(&principal::remote_client(), &args)
        .unwrap()
}

fn rescan(tools: &Tools) {
    let args = RescanArgs {
        project: Some(PROJECT),
        paths: None,
    };
    tools.rescan(&principal::remote_client(), &args).unwrap();
}

fn layer_names(answer: &Value) -> Vec<&str> {
    answer["layers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|layer| layer["name"].as_str().unwrap())
        .collect()
}

#[test]
fn a_rescan_over_mcp_reads_the_layers_of_the_project_file_and_builds_their_dependencies() {
    let done = scanned(&[("Target.cs", TARGET), ("Caller.cs", CALLER)]);
    let tools = tools_over(&done);
    assert_eq!(layer_names(&architecture(&tools)), Vec::<&str>::new());
    fs::write(done.folder.join(PROJECT_CONFIG_FILE), LAYERS).unwrap();
    rescan(&tools);
    let answer = architecture(&tools);
    assert_eq!(layer_names(&answer), ["Pages", "Data"]);
    let edges = answer["dependencies"].as_array().unwrap();
    assert_eq!(edges.len(), 1, "{answer}");
    assert_eq!(edges[0]["from"], "Pages");
    assert_eq!(edges[0]["to"], "Data");
}

#[test]
fn a_layer_removed_from_the_project_file_is_gone_after_a_rescan() {
    let done = scanned(&[
        ("Target.cs", TARGET),
        ("Caller.cs", CALLER),
        (PROJECT_CONFIG_FILE, LAYERS),
    ]);
    let tools = tools_over(&done);
    assert_eq!(layer_names(&architecture(&tools)).len(), 2);
    fs::write(done.folder.join(PROJECT_CONFIG_FILE), "").unwrap();
    rescan(&tools);
    assert_eq!(layer_names(&architecture(&tools)), Vec::<&str>::new());
}
