//! Composition root: the only place where concrete adapters are created and wired.
//!
//! `main` hands the command line and the environment to [`run::execute`]. The modules:
//! `logging`, `log_writer` and `redact` write the log with secrets masked, `locations` and
//! `config_files` find and read folders and configuration, `wiring` creates the adapters, `scan`
//! `mcp`, `serve` and `open` are the commands that need wiring, `watch` is the watch mode of `scan`.

#[cfg(test)]
mod abap_package_tests;
mod agent_setup_cli;
#[cfg(test)]
mod agent_setup_cli_tests;
#[cfg(test)]
mod alert_tests;
mod annotations_cli;
#[cfg(test)]
mod annotations_cli_tests;
mod architecture_service;
#[cfg(test)]
mod architecture_ui_tests;
mod autostart;
mod background_jobs;
mod base_place;
mod base_rate;
mod base_scan_service;
mod base_work_dir;
#[cfg(test)]
mod bridge_demo_tests;
mod bridge_hits;
mod bridge_links;
#[cfg(test)]
mod bridge_links_tests;
mod bridge_proto;
#[cfg(test)]
mod bridge_proto_tests;
mod bridge_routes;
#[cfg(test)]
mod bridge_routes_tests;
mod bridge_suggest;
#[cfg(test)]
mod bridge_suggest_tests;
mod bridge_yaml;
#[cfg(test)]
mod bridge_yaml_tests;
mod bridges_main_out;
mod browser;
mod check;
mod clock;
mod compact_console;
#[cfg(test)]
mod compact_console_tests;
mod config_files;
#[cfg(test)]
mod confirm_window_http_tests;
mod confirmation_window;
mod consts;
mod convention_figures;
#[cfg(test)]
mod convention_kept_tests;
mod cpu_time;
mod credential;
#[cfg(test)]
mod drift_tests;
#[cfg(test)]
mod drift_ui_tests;
#[cfg(test)]
mod e2e;
#[cfg(test)]
mod e2e_work;
mod editor_checks;
#[cfg(test)]
mod editor_http_support_tests;
#[cfg(test)]
mod editor_queries_http_tests;
#[cfg(test)]
mod editor_queries_tests;
mod editor_wiring;
#[cfg(test)]
mod editors_http_tests;
mod embedded_packs;
mod embedded_ui;
mod explain_agents_service;
#[cfg(test)]
mod explain_agents_ui_tests;
mod explain_legacy;
mod export;
mod file_opener;
mod folder_dialog;
mod folder_guard;
mod fresh_layers;
mod fresh_limits;
mod freshness;
#[cfg(test)]
mod freshness_tests;
#[cfg(test)]
mod git_blame_tests;
#[cfg(test)]
mod git_canary_tests;
#[cfg(test)]
mod git_check_canary_tests;
#[cfg(test)]
mod git_console_canary_tests;
#[cfg(test)]
mod git_export_canary_tests;
mod git_history_reader;
#[cfg(test)]
mod git_hotspots_tests;
#[cfg(test)]
mod graph_possible_cycles_tests;
#[cfg(test)]
mod incremental_tests;
mod installation_token;
mod instruction_service;
mod instructions_cli;
#[cfg(test)]
mod instructions_cli_tests;
#[cfg(test)]
mod instructions_http_tests;
mod job_mirror;
#[cfg(test)]
mod job_scan_tests;
mod job_watch;
mod launch_file;
mod level2_consent;
mod level2_consent_tests;
mod level2_console;
mod level2_link_tests;
mod level2_redact_tests;
mod level2_runs;
#[cfg(test)]
mod level2_switch_tests;
mod local_http;
mod locations;
mod log_control;
mod log_file;
mod log_writer;
mod logging;
mod login_jobs;
mod mcp;
mod mcp_functions_cli;
#[cfg(test)]
mod mcp_functions_cli_tests;
#[cfg(test)]
mod mcp_http_tests;
mod mcp_log_keep;
mod mcp_recorder;
mod mcp_stats_cli;
#[cfg(test)]
mod mcp_stats_cli_tests;
mod mcp_tools_service;
#[cfg(test)]
mod mcp_tools_ui_tests;
#[cfg(test)]
mod memory_keystore;
mod memory_limit;
mod merged_rescans;
mod naming_check;
#[cfg(test)]
mod oauth_stub;
mod open;
mod principal;
#[cfg(any(windows, test))]
mod private_acl;
mod project_file;
mod project_files_sweep;
mod project_ref;
mod project_removal;
#[cfg(test)]
mod project_removal_tests;
mod project_roots;
mod query_cli;
#[cfg(test)]
mod query_cli_compare_tests;
#[cfg(test)]
mod query_cli_find_tests;
#[cfg(test)]
mod query_cli_symbols_tests;
#[cfg(test)]
mod query_cli_tests;
mod redact;
mod redacted_refs;
mod refresh;
mod retention;
#[cfg(test)]
mod retention_tests;
#[cfg(test)]
mod review_ai_tests;
mod rules_check;
#[cfg(test)]
mod rules_possible_tests;
mod run;
mod running;
#[cfg(test)]
mod rust_manifest_tests;
mod scan;
mod scan_compare;
mod scan_lock;
mod scope_cli;
mod screens_wiring;
#[cfg(test)]
mod security_git_tests;
#[cfg(test)]
mod security_http_tests;
#[cfg(test)]
mod security_login_tests;
#[cfg(test)]
mod security_tests;
mod serve;
mod shared_keystore;
mod source_arg;
mod start;
mod starting_folders;
mod store_service;
mod sweep_jobs;
#[cfg(test)]
mod symbol_trace_tests;
mod temp_file;
#[cfg(test)]
mod tool_check_tests;
mod trace_cli;
#[cfg(test)]
mod trace_cli_tests;
mod tray;
#[cfg(any(windows, target_os = "macos"))]
mod tray_ui;
mod ui_commands;
mod ui_scan_env;
mod ui_settings;
mod unused_symbols;
mod watch;
#[cfg(windows)]
mod windows_owner;
mod wiring;
#[cfg(test)]
mod work_commands_tests;
mod work_plan_desk;
#[cfg(test)]
mod work_plan_tests;
mod work_scan_env;
mod work_scanner;
mod work_timer;
mod work_world;

use std::process::ExitCode;

fn main() -> ExitCode {
    run::execute(std::env::args_os(), &|name| std::env::var(name).ok())
}
