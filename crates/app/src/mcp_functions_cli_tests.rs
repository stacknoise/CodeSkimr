//! `codeskimr mcp-functions get` over a store: the text and the JSON it prints, for the app and for
//! a folder that is no project.

use codeskimr_application::config::Config;
use codeskimr_application::ports::McpToolSettings;
use codeskimr_cli::{GlobalOptions, McpFunctionsArgs};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{FolderPath, Project, ProjectId, ProjectName, ProjectSource};
use codeskimr_i18n::Messages;
use serde_json::Value;

use crate::annotations_cli::Surroundings;
use crate::mcp_functions_cli::run_mcp_functions;
use crate::mcp_http_tests::locations;
use crate::wiring::open_store;

const OFF_TOOL: &str = "rescan";

fn switched_off(data: &crate::locations::Locations) {
    let store = open_store(data, &Config::defaults().unwrap()).unwrap();
    store.set_app_switch(OFF_TOOL, false).unwrap();
}

fn run(args: &McpFunctionsArgs, language: &str) -> Result<String, ErrorCode> {
    run_with(args, language, |_| ())
}

/// Runs the command after `prepare` changed the store of the installation.
fn run_with(
    args: &McpFunctionsArgs,
    language: &str,
    prepare: impl FnOnce(&codeskimr_storage::SqliteStore),
) -> Result<String, ErrorCode> {
    let global = GlobalOptions::default();
    let root = tempfile::tempdir().unwrap();
    let data = locations(&root.path().join("data"));
    switched_off(&data);
    prepare(&open_store(&data, &Config::defaults().unwrap()).unwrap());
    let messages = Messages::load().unwrap();
    let around = Surroundings {
        global: &global,
        locations: &data,
        messages: &messages,
        language,
    };
    run_mcp_functions(args, &around).map_err(|error| error.code())
}

#[test]
fn the_text_of_the_app_names_the_groups_and_the_tools_that_are_off() {
    let text = run(&McpFunctionsArgs::default(), "en").unwrap();
    assert!(text.starts_with("MCP tools of the app"), "{text}");
    assert!(text.contains("check_scan: 4 of 5 on"), "{text}");
    assert!(text.contains("  off: rescan"), "{text}");
    assert!(text.contains("write_explanations: 1 of 1 on"), "{text}");
}

#[test]
fn the_text_follows_the_language() {
    let text = run(&McpFunctionsArgs::default(), "de").unwrap();
    assert!(text.starts_with("MCP-Werkzeuge der App"), "{text}");
    assert!(text.contains("check_scan: 4 von 5 an"), "{text}");
    assert!(text.contains("  aus: rescan"), "{text}");
}

#[test]
fn json_is_the_answer_of_the_command() {
    let args = McpFunctionsArgs {
        json: true,
        ..McpFunctionsArgs::default()
    };
    let shown: Value = serde_json::from_str(&run(&args, "en").unwrap()).unwrap();
    assert_eq!(shown["groups"][0]["group"], "search_read");
}

#[test]
fn a_folder_that_is_no_project_is_not_found() {
    let folder = tempfile::tempdir().unwrap();
    let args = McpFunctionsArgs {
        project: Some(folder.path().to_path_buf()),
        json: false,
    };
    assert_eq!(run(&args, "en"), Err(ErrorCode::ProjectNotFound));
}

#[test]
fn a_project_shows_what_the_app_locked_and_what_it_still_keeps_off() {
    let folder = tempfile::tempdir().unwrap();
    let args = McpFunctionsArgs {
        project: Some(folder.path().to_path_buf()),
        json: false,
    };
    let source = ProjectSource::Folder(
        FolderPath::new(folder.path().to_string_lossy().into_owned()).unwrap(),
    );
    let text = run_with(&args, "en", |store| {
        let name = ProjectName::new("shop").unwrap();
        let project = Project {
            id: ProjectId::new(1),
            name,
            source,
            layers: Vec::new(),
        };
        store.save_project(&project).unwrap();
    })
    .unwrap();
    assert!(text.contains("MCP tools of the project"), "{text}");
    assert!(
        text.contains("  off: rescan (switched off by the app)"),
        "{text}"
    );
    assert!(text.contains("write_explanations: 0 of 1 on"), "{text}");
}
