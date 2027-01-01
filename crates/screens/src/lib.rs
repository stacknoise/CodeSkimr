//! The commands of the pages of the UI (ADR 0213).
//!
//! Each page is a module. A command reads the ports of `codeskimr_application` and knows no
//! adapter: the composition root builds the ports of a page and registers its commands. The crate
//! may depend on `application`, `domain`, `codes` and `i18n` only, never on `cli`, `mcp` or
//! `server`, because they use it.

pub mod agent_setup;
pub mod ambiguous;
pub mod architecture;
pub mod autostart;
pub mod browse;
pub mod change_coupling;
pub mod code_map;
pub mod consts;
pub mod conventions_findings;
pub mod conventions_limits;
pub mod conventions_runs;
mod descriptor;
pub mod explain_agents;
pub mod explain_ai_out;
pub mod explain_cache;
pub mod explain_gate;
pub mod explain_inflight;
pub mod explain_outline;
pub mod explain_overview;
pub mod explain_pseudocode;
pub mod explain_review;
pub mod explain_review_text;
pub mod review_ai;
pub mod review_ai_files;
pub mod review_ai_ports;
pub mod review_ai_run;
pub mod review_ai_store;
pub mod symbol_trace;

pub mod base_scan;
pub mod drift;
pub mod editor_queries;
pub mod editors;
pub mod explain_search;
pub mod export_explanations;
pub mod export_page;
pub mod git_history;
pub mod git_history_blame;
pub mod git_history_coupling;
pub mod git_history_file;
pub mod git_history_hotspots;
pub mod git_history_import;
pub mod git_history_knowledge;
pub mod git_history_symbols;
pub mod git_history_ticket_symbols;
pub mod git_history_tickets;
mod git_knowledge_job;
pub mod graph_bands;
pub mod graph_possible_cycles;
pub mod groups;
pub mod hotspots;
pub mod instructions_decided;
pub mod instructions_inherited;
pub mod instructions_waiting;
pub mod mcp_answer;
pub mod mcp_settings;
pub mod mcp_tools;
pub mod mcp_tools_project;
pub mod mcp_usage;
pub mod nullable;
pub mod outline_names;
pub mod place;
pub mod ports;
mod project_command;
pub mod project_login;
pub mod project_source;
pub mod rating;
pub mod register;
pub mod releases;
pub mod repo_file;
pub mod review;
pub mod review_code;
pub mod review_levels;
pub mod review_object;
pub mod review_scope;
pub mod rules_possible;
pub mod search;
pub mod snapshot_base;
pub mod snapshots_delete;
pub mod sources;
pub mod symbol_path;
pub mod symbol_path_reach;
pub mod symbol_refs;
pub mod test_reach;
pub mod work;
pub mod work_changes;
pub mod work_diffs;
pub mod work_notable;
pub mod work_plan;
pub mod work_review;
pub mod work_since;
pub mod work_states;
pub mod work_task;

pub use descriptor::diff_descriptor;
pub use register::{
    register_agent_setup, register_architecture, register_browse, register_change_coupling,
    register_drift, register_editor_queries, register_editors, register_explain_agents,
    register_git_blame, register_git_import, register_git_knowledge,
    register_graph_possible_cycles, register_groups, register_hotspots,
    register_instructions_decided, register_instructions_inherited, register_instructions_waiting,
    register_mcp_answer, register_mcp_settings, register_mcp_tools, register_mcp_usage,
    register_pages, register_project_login, register_repo_file, register_rules_possible,
    register_symbol_path, register_test_reach,
};
