//! `SQLite` storage, read models and the search index (blueprint 6.2).
//!
//! [`ProjectDb`] implements the ports `ProjectRepository`, `ProjectCatalog`, `SnapshotStore`, `CodeIndex`,
//! `UsageIndex`, `SimilarityIndex`, `ToolReportStore`, `AnnotationStore` and `SymbolStates` of `codeskimr_application`. One snapshot is written in one transaction
//! together with its read models, or not at all. The queries on the read models are inherent
//! methods of the store.

mod agent_explanations;
mod alerts;
mod annotations;
mod answers;
mod apart_members;
mod baselines;
mod bridges;
mod catalog;
mod check_data;
mod code_map;
mod codec;
mod compare;
mod consent;
mod consts;
mod counted_statistics;
mod crate_roots;
mod cycles;
mod detail;
mod error;
mod explain_answers;
mod git_blame;
mod git_history;
mod git_import;
mod git_knowledge;
mod git_query;
mod git_ticket_settings;
mod headers;
mod hotspots;
mod instructions;
mod integrity;
mod layer_breakers;
#[cfg(test)]
mod load_cache_tests;
mod migrate;
mod module_names;
mod name_carry_over;
mod outline;
mod pending;
mod possible_graph;
mod previous;
mod probable_edges;
mod projects;
mod queries;
mod ranking_rows;
mod read_models;
#[cfg(test)]
mod reads_during_write_tests;
mod references;
mod release;
mod replace;
mod reports;
mod retention;
mod reviews;
mod scan_log;
mod scope;
mod set;
mod shadowed;
mod similarity;
mod sites;
mod snapshots;
mod sql;
mod states;
mod statistics;
#[cfg(test)]
mod step_clock_tests;
mod store;
mod sweep;
mod symbol_statistics;
mod syntax_problems;
mod temporary_statistics;
mod test_reach;
mod tools;
mod trend;
mod usages;
mod works;

pub use codeskimr_application::ports::SearchHit;
pub use queries::TypeSummary;
pub use set::{SqliteStore, SweepEvent, SweepObserver};
pub use store::{ProjectDb, StoreOptions};
