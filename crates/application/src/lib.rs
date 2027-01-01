//! Use cases and the ports (traits) that adapters implement.
//!
//! This crate holds the application core of blueprint section 4.1: the ports, the scan pipeline
//! (pipes and filters), the event bus (observer), the command registry, the typestate of a
//! scan job and the level-1 reference resolver. It knows no database, file system, network or parser.

pub mod abapgit;
pub mod access;
pub mod activity;
pub mod agent_explanations;
pub mod alerts;
pub mod annotations;
pub mod architecture_edit;
pub mod bridge_main_report;
pub mod bridge_main_view;
pub mod bridge_report;
pub mod bridge_shapes;
pub mod bridge_uses;
pub mod bridges;
pub mod bridges_main;
pub mod browse;
pub mod cancel;
pub mod change_coupling;
pub mod compare;
pub mod config;
mod consts;
pub mod conventions;
pub mod current;
pub mod drift;
pub mod error;
pub mod events;
pub mod file_report;
pub mod hotspot_rank;
pub mod ids;
pub mod instructions;
pub mod jobs;
pub mod language_input;
pub mod layer_suggest;
pub mod level2;
pub mod locate;
pub mod mcp_log_input;
pub mod mcp_tools;
pub mod mcp_usage;
pub mod metrics;
pub mod module_places;
pub mod module_report;
pub mod name_migration;
pub mod path_reach;
pub mod path_search;
mod pattern_structural;
pub mod patterns;
pub mod pipeline;
pub mod ports;
pub mod registry;
pub mod releases;
pub mod rename;
pub mod rename_rows;
pub mod report_view;
pub mod resolve;
pub mod review;
pub mod root_lookup;
pub mod rules;
pub mod scope;
pub mod selection;
pub mod stack_trace;
mod stack_trace_files;
mod stack_trace_name;
pub mod stack_trace_report;
pub mod stage;
pub mod sub_projects;
pub mod test_reach;
pub mod tools;
pub mod unused;
pub mod work_copy;
#[cfg(test)]
mod work_doubles;
pub mod work_gate;
pub mod work_plan;
#[cfg(any(test, feature = "test-doubles"))]
pub mod work_plan_doubles;
pub mod work_poll;
pub mod work_scan;
pub mod work_source;
pub mod work_task;
mod workers;
