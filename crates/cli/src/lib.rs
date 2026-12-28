//! Command line interface (blueprint 10.2): the definition of the commands, the parsing of the
//! arguments and the texts the commands print.
//!
//! This crate knows no adapter. It turns `argv` into an [`Invocation`] and renders results; the
//! composition root (`codeskimr`) runs the request against the wired application.

mod agent_setup;
mod args;
mod bridge_use_text;
mod bridges_text;
mod change_risk_text;
mod change_text;
mod check;
mod check_formats;
mod codes;
mod consent;
mod consts;
mod coupling_text;
mod credential;
mod db_sizes_text;
mod drift;
mod error;
mod find_text;
mod layers_suggest;
mod level2;
mod locale;
mod mcp_functions;
mod mcp_stats;
mod metrics_text;
mod modules_text;
mod notes;
mod parser;
mod path_text;
mod patterns_query;
mod patterns_text;
mod query;
mod query_common;
mod query_find;
mod query_text;
mod render;
mod retention;
mod scope;
mod snapshots_text;
mod speech;
mod symbol_compare;
mod symbol_explain;
mod tests_query;
mod trace_text;
mod warning;

pub use args::{
    Action, AddAnnotation, AgentSetupArgs, AlertsAction, AnnotationFields, AnnotationsAction,
    BaseArg, BridgesQuery, ById, ChangeFilterArgs, CheckArgs, CheckFormat, Clears, CodesArgs,
    CompactQuery, CompareQuery, CompareSymbolsQuery, ConstantsQuery, ContainerEngineArg,
    ContextQuery, CouplingQuery, CredentialAction, DbSizesQuery, DismissAlerts, DriftQuery,
    ExplainQuery, ExportArgs, GlobalOptions, ImpactQuery, InstructionsAction, Invocation,
    LayersSuggestQuery, Level2Action, ListAlerts, ListAnnotations, ListInstructions, McpArgs,
    McpFunctionsArgs, McpStatsArgs, MetricsOptions, MetricsSide, ModulesQuery, OpenArgs, PageArgs,
    Parsed, PathQuery, PatternsQuery, ProviderChoice, QueryAction, QueryTarget, RenameQuery,
    RetentionChange, RetentionQuery, RulesQuery, ScanArgs, ScansQuery, ScopeArgs, ServeArgs,
    SideArg, SimilarQuery, SnapshotsQuery, StartArgs, SymbolArg, SymbolsQuery, SyntaxErrorsQuery,
    TestsQuery, TraceQuery, UnusedQuery, UpdateAnnotation, UsagesQuery,
};
pub use change_text::change_markdown;
pub use check::{baseline_written_text, check_json, check_text};
pub use check_formats::{check_markdown, check_sarif};
pub use codes::codes_text;
pub use consent::{
    confirm_prompt, confirm_target, confirm_warning, container_chosen, container_forgotten,
    from_ui_notice, from_ui_wait, level2_confirmed, level2_declined, level2_revoked, root_declined,
    root_prompt, root_released, root_warning, root_withdrawn,
};
pub use error::CliError;
pub use level2::{Level2Line, Level2Reason};
pub use locale::language_from;
pub use metrics_text::metrics_markdown;
pub use parser::parse;
pub use query_text::{QueryKind, query_code_report, query_error_json, query_json, query_text};
pub use render::{
    ScanSummary, StageLine, TrayLabels, credential_deleted, credential_stored, device_prompt,
    error_line, export_written, open_ready, open_url_warning, scan_finished, scan_json,
    scan_started, scan_tools, secret_prompt, serve_started, start_keep_open, start_tray,
    tray_labels, watch_started, watch_updated,
};
pub use symbol_compare::parse_side;
pub use warning::{LeftOutLine, LeftOutView, WarningLine};
