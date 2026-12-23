use std::path::PathBuf;

use codeskimr_application::config::Config;

use super::*;

fn locations(dir: &std::path::Path) -> Locations {
    Locations {
        data_dir: dir.to_path_buf(),
        languages_dir: PathBuf::new(),
        user_config: None,
        bases: Vec::new(),
        program_dir: None,
    }
}

fn start_config(locations: &Locations) -> Config {
    config_files::load(locations, &GlobalOptions::default(), None).unwrap()
}

#[test]
fn the_source_follows_a_value_the_ui_saved_after_the_start() {
    let dir = tempfile::tempdir().unwrap();
    let locations = locations(dir.path());
    let start = start_config(&locations);
    let source = keep_source(&locations, &start);
    assert_eq!(source().keep_count, start.mcp_log.keep_count);
    std::fs::write(
        dir.path().join(crate::consts::UI_SETTINGS_FILE),
        r#"{"values":{"mcp_log.keep_count":123}}"#,
    )
    .unwrap();
    assert_eq!(source().keep_count, 123);
}

#[test]
fn the_source_keeps_the_limits_of_the_start_when_the_settings_cannot_be_read() {
    let dir = tempfile::tempdir().unwrap();
    let start = start_config(&locations(dir.path()));
    let broken = Locations {
        user_config: Some(crate::locations::UserConfig {
            path: dir.path().join("missing.toml"),
            required: true,
        }),
        ..locations(dir.path())
    };
    let source = keep_source(&broken, &start);
    assert_eq!(source(), McpLogLimits::from_config(&start.mcp_log));
}
