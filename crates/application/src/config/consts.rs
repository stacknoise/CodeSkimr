//! Fixed texts of the configuration: file names, key paths and the embedded defaults.

/// The default configuration, embedded at build time (blueprint section 14).
pub const DEFAULT_CONFIG: &str = include_str!("../../../../config/default.toml");

/// File name of the project configuration inside a repository.
pub const PROJECT_CONFIG_FILE: &str = ".codeskimr.toml";

/// In a bridge rule of a main project: the name that stands for all its sub projects.
pub const BRIDGE_ALL_PROJECTS: &str = "*";

/// Separator of dotted key paths such as `metrics.cyclomatic_good_max`.
pub const KEY_SEPARATOR: char = '.';

/// The mark at the end of an entry of `conventions.exempt_calls` that makes it a prefix.
pub const PREFIX_MARK: char = '*';
/// The minus sign in front of an entry of `conventions.allowed_numbers`.
pub const NEGATIVE_MARK: char = '-';
/// The point inside a decimal entry of `conventions.allowed_numbers`.
pub const DECIMAL_POINT: char = '.';
/// The fraction of a whole number, which has no point.
pub const NO_FRACTION: &str = "0";
/// The characters besides letters and digits that a call name may hold.
pub const CALL_NAME_EXTRA: char = '_';

/// Key under which a raw command-line value is wrapped so that it parses as TOML.
pub const OVERRIDE_VALUE_KEY: &str = "value";

/// Joins a key and its value in a TOML line.
pub const ASSIGNMENT: &str = " = ";

/// Key path prefix of the top level of a table.
pub const NO_PREFIX: &str = "";

/// Most places of a compilation database that `level2.compile_commands` may name.
pub const COMPILE_COMMANDS_MAX_ENTRIES: u32 = 8;

/// The separator of the parts of a place in `level2.compile_commands`.
pub const COMPILE_COMMANDS_SEPARATOR: char = '/';

/// Characters that a place in `level2.compile_commands` must not hold: a backslash and the colon
/// of a drive.
pub const COMPILE_COMMANDS_FORBIDDEN: [char; 2] = ['\\', ':'];

/// Parts of a place that name the folder itself or the one above.
pub const COMPILE_COMMANDS_DOTS: [&str; 2] = [".", ".."];

/// The ending of the name of a compilation database (`level2.compile_commands`).
pub const COMPILE_COMMANDS_SUFFIX: &str = ".json";

/// Shortest pause after a level 2 run of the browser, in seconds (`level2.ui_cooldown_seconds`).
/// Fixed limit (ADR 0221): a lower bound that validates a setting.
pub const UI_COOLDOWN_MIN_SECONDS: u32 = 10;
/// Value of `level2.indexer_memory_mb.<indexer>` that means "use `level2.max_memory_mb`".
pub const MEMORY_FOLLOWS_GLOBAL: u32 = 0;
/// Most memory in megabytes that `level2.indexer_memory_mb.<indexer>` may name (1 TiB).
/// Fixed limit (ADR 0221): the upper bound that validates a setting; the file cannot widen it.
pub const MAX_INDEXER_MEMORY_MB: u32 = 1_048_576;
/// Most bytes `level2.max_index_bytes` may name (4 GiB): the index is read into the memory of the
/// program as a whole.
/// Fixed limit (ADR 0221): the upper bound that validates a setting; the file cannot widen it.
pub const MAX_INDEX_BYTES_LIMIT: u64 = 4_294_967_296;
/// Most bytes `level2.max_output_bytes` may name (16 GiB): an indexer writes them to the disk.
/// Fixed limit (ADR 0221): the upper bound that validates a setting; the file cannot widen it.
pub const MAX_OUTPUT_BYTES_LIMIT: u64 = 17_179_869_184;
/// Most configuration files `scan.max_tsconfig_depth` may name: a chain of `extends` is followed
/// recursively, so the value is bounded to keep it far from the stack of a scan thread.
/// Fixed limit (ADR 0221): the upper bound that validates a setting; the file cannot widen it.
pub const MAX_TSCONFIG_DEPTH_LIMIT: u32 = 32;
/// Most lines `compare.max_lines` may name: the line diff of the comparison needs memory of lines
/// times lines.
/// Fixed limit (ADR 0221): the upper bound that validates a setting; the file cannot widen it.
pub const MAX_COMPARE_LINES_LIMIT: u32 = 10_000;
/// Most days `mcp_log.keep_days` may name: a year.
/// Fixed limit (ADR 0221): the upper bound that validates a setting; the file cannot widen it.
pub const MAX_MCP_LOG_KEEP_DAYS: u32 = 365;
/// Most calls `mcp_log.keep_count` may name.
/// Fixed limit (ADR 0221): the upper bound that validates a setting; the file cannot widen it.
pub const MAX_MCP_LOG_KEEP_COUNT: u32 = 1_000_000;
/// Most megabytes of text `mcp_log.keep_mb` may name.
/// Fixed limit (ADR 0221): the upper bound that validates a setting; the file cannot widen it.
pub const MAX_MCP_LOG_KEEP_MB: u32 = 4_096;
/// Most symbols `level2.max_created_symbols` may name.
/// Fixed limit (ADR 0221): the upper bound that validates a setting; the file cannot widen it.
pub const MAX_CREATED_SYMBOLS_LIMIT: u32 = 10_000_000;
/// Longest run `level2.timeout_seconds` may name (12 hours).
/// Fixed limit (ADR 0221): the upper bound that validates a setting; the file cannot widen it.
pub const MAX_TIMEOUT_SECONDS_LIMIT: u32 = 43_200;
/// The name that stands for no indexer in particular (the global limits).
pub const NO_INDEXER: &str = "";
/// Most level 2 runs at the same time that the configuration may allow.
/// Fixed limit (ADR 0221): the upper bound that validates a setting; the file cannot widen it.
pub const MAX_PARALLEL_RUNS_LIMIT: u32 = 8;

pub const UNIT_MIN: f64 = 0.0;
/// Largest allowed share (instability).
pub const UNIT_MAX: f64 = 1.0;
/// Largest allowed percentage.
pub const PERCENT_MAX: u32 = 100;

/// Key paths used in errors. They mirror `config/default.toml`.
pub mod keys {
    /// `metrics.cyclomatic_good_max`
    pub const CYCLOMATIC_GOOD_MAX: &str = "metrics.cyclomatic_good_max";
    /// `metrics.cyclomatic_medium_max`
    pub const CYCLOMATIC_MEDIUM_MAX: &str = "metrics.cyclomatic_medium_max";
    /// `metrics.maintainability_good_min`
    pub const MAINTAINABILITY_GOOD_MIN: &str = "metrics.maintainability_good_min";
    /// `metrics.maintainability_medium_min`
    pub const MAINTAINABILITY_MEDIUM_MIN: &str = "metrics.maintainability_medium_min";
    /// `metrics.instability_stable_max`
    pub const INSTABILITY_STABLE_MAX: &str = "metrics.instability_stable_max";
    /// `metrics.instability_medium_max`
    pub const INSTABILITY_MEDIUM_MAX: &str = "metrics.instability_medium_max";
    /// `budgets.cold_start_ms`
    pub const COLD_START_MS: &str = "budgets.cold_start_ms";
    /// `budgets.search_keystroke_ms`
    pub const SEARCH_KEYSTROKE_MS: &str = "budgets.search_keystroke_ms";
    /// `budgets.explorer_switch_ms`
    pub const EXPLORER_SWITCH_MS: &str = "budgets.explorer_switch_ms";
    /// `budgets.usages_query_ms`
    pub const USAGES_QUERY_MS: &str = "budgets.usages_query_ms";
    /// `budgets.graph_layout_ms`
    pub const GRAPH_LAYOUT_MS: &str = "budgets.graph_layout_ms";
    /// `budgets.full_scan_100k_loc_ms`
    pub const FULL_SCAN_MS: &str = "budgets.full_scan_100k_loc_ms";
    /// `budgets.incremental_rescan_ms`
    pub const INCREMENTAL_RESCAN_MS: &str = "budgets.incremental_rescan_ms";
    /// `budgets.pack_load_ms`
    pub const PACK_LOAD_MS: &str = "budgets.pack_load_ms";
    /// `budgets.statistics_overview_ms`
    pub const STATISTICS_OVERVIEW_MS: &str = "budgets.statistics_overview_ms";
    /// `budgets.scan_compare_ms`
    pub const SCAN_COMPARE_MS: &str = "budgets.scan_compare_ms";
    /// `budgets.patterns_find_ms`
    pub const PATTERNS_FIND_MS: &str = "budgets.patterns_find_ms";
    /// `budgets.conventions_check_ms`
    pub const CONVENTIONS_CHECK_MS: &str = "budgets.conventions_check_ms";
    /// `budgets.idle_cpu_percent`
    pub const IDLE_CPU_PERCENT: &str = "budgets.idle_cpu_percent";
    /// `budgets.memory_1m_loc_mb`
    pub const MEMORY_MB: &str = "budgets.memory_1m_loc_mb";
    /// `budgets.regression_tolerance_percent`
    pub const REGRESSION_TOLERANCE_PERCENT: &str = "budgets.regression_tolerance_percent";
    /// `mcp.default_limit`
    pub const MCP_DEFAULT_LIMIT: &str = "mcp.default_limit";
    /// `mcp.max_limit`
    pub const MCP_MAX_LIMIT: &str = "mcp.max_limit";
    /// `mcp.default_depth`
    pub const MCP_DEFAULT_DEPTH: &str = "mcp.default_depth";
    /// `mcp.max_depth`
    pub const MCP_MAX_DEPTH: &str = "mcp.max_depth";
    /// `mcp.default_similarity_percent`
    pub const MCP_DEFAULT_SIMILARITY_PERCENT: &str = "mcp.default_similarity_percent";
    /// `mcp.max_snippet_bytes`
    pub const MCP_MAX_SNIPPET_BYTES: &str = "mcp.max_snippet_bytes";
    /// `mcp.context_items_short`
    pub const MCP_CONTEXT_ITEMS_SHORT: &str = "mcp.context_items_short";
    /// `mcp.context_items_medium`
    pub const MCP_CONTEXT_ITEMS_MEDIUM: &str = "mcp.context_items_medium";
    /// `mcp.context_items_long`
    pub const MCP_CONTEXT_ITEMS_LONG: &str = "mcp.context_items_long";
    /// `snapshots.warn_size_mb`
    pub const WARN_SIZE_MB: &str = "snapshots.warn_size_mb";
    /// `mcp_log.keep_days`
    pub const MCP_LOG_KEEP_DAYS: &str = "mcp_log.keep_days";
    /// `mcp_log.keep_count`
    pub const MCP_LOG_KEEP_COUNT: &str = "mcp_log.keep_count";
    /// `mcp_log.keep_mb`
    pub const MCP_LOG_KEEP_MB: &str = "mcp_log.keep_mb";
    /// `scans.recent_count`
    pub const RECENT_COUNT: &str = "scans.recent_count";
    /// `scans.recent_max`
    pub const RECENT_MAX: &str = "scans.recent_max";
    /// `projects.stale_hint`
    pub const STALE_HINT: &str = "projects.stale_hint";
    /// `annotations.dismissed_retention_days`
    pub const ANNOTATIONS_RETENTION_DAYS: &str = "annotations.dismissed_retention_days";
    /// `annotations.max_text_chars`
    pub const ANNOTATIONS_MAX_TEXT_CHARS: &str = "annotations.max_text_chars";
    /// `annotations.default_page_size`
    pub const ANNOTATIONS_DEFAULT_PAGE: &str = "annotations.default_page_size";
    /// `annotations.max_page_size`
    pub const ANNOTATIONS_MAX_PAGE: &str = "annotations.max_page_size";
    /// `annotations.max_assignee_chars`
    pub const ANNOTATIONS_MAX_ASSIGNEE_CHARS: &str = "annotations.max_assignee_chars";
    /// `annotations.max_name_chars`
    pub const ANNOTATIONS_MAX_NAME_CHARS: &str = "annotations.max_name_chars";
    /// `annotations.max_parameter_chars`
    pub const ANNOTATIONS_MAX_PARAMETER_CHARS: &str = "annotations.max_parameter_chars";
    /// `annotations.max_parameters`
    pub const ANNOTATIONS_MAX_PARAMETERS: &str = "annotations.max_parameters";
    /// `annotations.max_title_chars`
    pub const ANNOTATIONS_MAX_TITLE_CHARS: &str = "annotations.max_title_chars";
    /// `graph.node_width`
    pub const GRAPH_NODE_WIDTH: &str = "graph.node_width";
    /// `graph.node_height`
    pub const GRAPH_NODE_HEIGHT: &str = "graph.node_height";
    /// `graph.row_boxes`
    pub const GRAPH_ROW_BOXES: &str = "graph.row_boxes";
    /// `graph.risk_max`
    pub const GRAPH_RISK_MAX: &str = "graph.risk_max";
    /// `graph.max_modules`
    pub const GRAPH_MAX_MODULES: &str = "graph.max_modules";
    /// `graph.max_files`
    pub const GRAPH_MAX_FILES: &str = "graph.max_files";
    /// `graph.max_places`
    pub const GRAPH_MAX_PLACES: &str = "graph.max_places";
    /// `graph.suggest_max_layers`
    pub const GRAPH_SUGGEST_MAX_LAYERS: &str = "graph.suggest_max_layers";
    /// `export.max_references`
    pub const EXPORT_MAX_REFERENCES: &str = "export.max_references";
    /// `work.folder_roots`
    pub const WORK_FOLDER_ROOTS: &str = "work.folder_roots";
    /// `work.poll_seconds`
    pub const WORK_POLL_SECONDS: &str = "work.poll_seconds";
    /// `work.max_refs`
    pub const WORK_MAX_REFS: &str = "work.max_refs";
    /// `work.max_ref_list_bytes`
    pub const WORK_MAX_REF_LIST_BYTES: &str = "work.max_ref_list_bytes";
    /// `work.fetch_depth`
    pub const WORK_FETCH_DEPTH: &str = "work.fetch_depth";
    /// `work.fetch_max_bytes`
    pub const WORK_FETCH_MAX_BYTES: &str = "work.fetch_max_bytes";
    /// `work.fetch_seconds`
    pub const WORK_FETCH_SECONDS: &str = "work.fetch_seconds";
    /// `work.max_branches`
    pub const WORK_MAX_BRANCHES: &str = "work.max_branches";
    /// `work.scans_per_hour`
    pub const WORK_SCANS_PER_HOUR: &str = "work.scans_per_hour";
    /// `work.machine_polls_parallel`
    pub const WORK_MACHINE_POLLS_PARALLEL: &str = "work.machine_polls_parallel";
    /// `work.machine_scans_per_hour`
    pub const WORK_MACHINE_SCANS_PER_HOUR: &str = "work.machine_scans_per_hour";
    /// `work.states_kept`
    pub const WORK_STATES_KEPT: &str = "work.states_kept";
    /// `work.task_file_bytes`
    pub const WORK_TASK_FILE_BYTES: &str = "work.task_file_bytes";
    /// `work.copy_name_chars`
    pub const WORK_COPY_NAME_CHARS: &str = "work.copy_name_chars";
    /// `work.plan_chars`
    pub const WORK_PLAN_CHARS: &str = "work.plan_chars";
    /// `work.plan_writes_per_hour`
    pub const WORK_PLAN_WRITES_PER_HOUR: &str = "work.plan_writes_per_hour";
    /// `work.copy_items`
    pub const WORK_COPY_ITEMS: &str = "work.copy_items";
    /// `work.copy_chars`
    pub const WORK_COPY_CHARS: &str = "work.copy_chars";
    /// `work.env_depth`
    pub const WORK_ENV_DEPTH: &str = "work.env_depth";
    /// `work.keep_days_after_merge`
    pub const WORK_KEEP_DAYS_AFTER_MERGE: &str = "work.keep_days_after_merge";
    /// `explain.flow.max_nodes`
    pub const EXPLAIN_FLOW_MAX_NODES: &str = "explain.flow.max_nodes";
    /// `explain.ai.max_chars`
    pub const EXPLAIN_AI_MAX_CHARS: &str = "explain.ai.max_chars";
    /// `explain.ai.max_output_tokens`
    pub const EXPLAIN_AI_MAX_OUTPUT_TOKENS: &str = "explain.ai.max_output_tokens";
    /// `explain.ai.timeout_seconds`
    pub const EXPLAIN_AI_TIMEOUT_SECONDS: &str = "explain.ai.timeout_seconds";
    /// `explain.ai.review_max_chars`
    pub const EXPLAIN_AI_REVIEW_MAX_CHARS: &str = "explain.ai.review_max_chars";
    /// `explain.ai.review_max_output_tokens`
    pub const EXPLAIN_AI_REVIEW_MAX_OUTPUT_TOKENS: &str = "explain.ai.review_max_output_tokens";
    /// `explain.ai.review_timeout_seconds`
    pub const EXPLAIN_AI_REVIEW_TIMEOUT_SECONDS: &str = "explain.ai.review_timeout_seconds";
    /// `compare.base_scan_max_files`
    pub const COMPARE_BASE_SCAN_MAX_FILES: &str = "compare.base_scan_max_files";
    /// `compare.base_scan_max_entries`
    pub const COMPARE_BASE_SCAN_MAX_ENTRIES: &str = "compare.base_scan_max_entries";
    /// `compare.base_scan_max_bytes`
    pub const COMPARE_BASE_SCAN_MAX_BYTES: &str = "compare.base_scan_max_bytes";
    /// `compare.base_scan_max_file_bytes`
    pub const COMPARE_BASE_SCAN_MAX_FILE_BYTES: &str = "compare.base_scan_max_file_bytes";
    /// `compare.base_scan_max_depth`
    pub const COMPARE_BASE_SCAN_MAX_DEPTH: &str = "compare.base_scan_max_depth";
    /// `compare.base_scan_max_seconds`
    pub const COMPARE_BASE_SCAN_MAX_SECONDS: &str = "compare.base_scan_max_seconds";
    /// `compare.base_scan_per_hour`
    pub const COMPARE_BASE_SCAN_PER_HOUR: &str = "compare.base_scan_per_hour";
    /// `compare.base_fetch_seconds`
    pub const COMPARE_BASE_FETCH_SECONDS: &str = "compare.base_fetch_seconds";
    /// `compare.base_fetch_max_bytes`
    pub const COMPARE_BASE_FETCH_MAX_BYTES: &str = "compare.base_fetch_max_bytes";
    /// `compare.base_snapshots_kept`
    pub const COMPARE_BASE_SNAPSHOTS_KEPT: &str = "compare.base_snapshots_kept";
    /// `compare.max_symbols`
    pub const COMPARE_MAX_SYMBOLS: &str = "compare.max_symbols";
    /// `compare.max_usages`
    pub const COMPARE_MAX_USAGES: &str = "compare.max_usages";
    /// `compare.max_lines`
    pub const COMPARE_MAX_LINES: &str = "compare.max_lines";
    /// `compare.risk_many_callers`
    pub const COMPARE_RISK_MANY_CALLERS: &str = "compare.risk_many_callers";
    /// `compare.risk_soft_for_medium`
    pub const COMPARE_RISK_SOFT_FOR_MEDIUM: &str = "compare.risk_soft_for_medium";
    /// `compare.metric_min_cc`
    pub const COMPARE_METRIC_MIN_CC: &str = "compare.metric_min_cc";
    /// `compare.metric_min_mi`
    pub const COMPARE_METRIC_MIN_MI: &str = "compare.metric_min_mi";
    /// `compare.metric_min_ce`
    pub const COMPARE_METRIC_MIN_CE: &str = "compare.metric_min_ce";
    /// `compare.metric_min_instability`
    pub const COMPARE_METRIC_MIN_INSTABILITY: &str = "compare.metric_min_instability";
    /// `compare.metric_loc_growth`
    pub const COMPARE_METRIC_LOC_GROWTH: &str = "compare.metric_loc_growth";
    /// `similarity.ngram_size`
    pub const NGRAM_SIZE: &str = "similarity.ngram_size";
    /// `similarity.window_size`
    pub const WINDOW_SIZE: &str = "similarity.window_size";
    /// `similarity.min_tokens`
    pub const MIN_TOKENS: &str = "similarity.min_tokens";
    /// `layers`
    pub const LAYERS: &str = "layers";
    /// `unused.ignore`
    pub const UNUSED_IGNORE: &str = "unused.ignore";
    /// `bridges`
    pub const BRIDGES: &str = "bridges";
    /// `bridges.max_links`
    pub const BRIDGES_MAX_LINKS: &str = "bridges.max_links";
    /// `rules`
    pub const RULES: &str = "rules";
    /// `unused`
    pub const UNUSED: &str = "unused";
    /// `ignore`, the key of the exception list inside `unused`.
    pub const IGNORE: &str = "ignore";
    /// `conventions.max_function_lines`
    pub const MAX_FUNCTION_LINES: &str = "conventions.max_function_lines";
    /// `conventions.max_cognitive_complexity`
    pub const MAX_COGNITIVE_COMPLEXITY: &str = "conventions.max_cognitive_complexity";
    /// `conventions.max_parameters`
    pub const MAX_PARAMETERS: &str = "conventions.max_parameters";
    /// `keys.max_files`
    pub const KEYS_MAX_FILES: &str = "keys.max_files";
    /// `keys.max_depth`
    pub const KEYS_MAX_DEPTH: &str = "keys.max_depth";
    /// `keys.max_file_kb`
    pub const KEYS_MAX_FILE_KB: &str = "keys.max_file_kb";
    /// `conventions.duplicate_similarity_percent`
    pub const DUPLICATE_SIMILARITY_PERCENT: &str = "conventions.duplicate_similarity_percent";
    /// `conventions`
    pub const CONVENTIONS: &str = "conventions";
    /// `conventions.exempt_calls`
    pub const EXEMPT_CALLS: &str = "conventions.exempt_calls";
    /// `conventions.allowed_numbers`
    pub const ALLOWED_NUMBERS: &str = "conventions.allowed_numbers";
    /// `conventions.test_patterns`
    pub const TEST_PATTERNS: &str = "conventions.test_patterns";
    /// `conventions.disabled_rules`
    pub const DISABLED_RULES: &str = "conventions.disabled_rules";
    /// `conventions.warning_rules`
    pub const WARNING_RULES: &str = "conventions.warning_rules";
    /// `conventions.info_rules`
    pub const INFO_RULES: &str = "conventions.info_rules";
    /// `conventions.duplicate_min_lines`
    pub const DUPLICATE_MIN_LINES: &str = "conventions.duplicate_min_lines";
    /// `conventions.duplicate_max_owners`
    pub const DUPLICATE_MAX_OWNERS: &str = "conventions.duplicate_max_owners";
    /// `watcher.debounce_ms`
    pub const DEBOUNCE_MS: &str = "watcher.debounce_ms";
    /// `watcher.max_wait_ms`
    pub const MAX_WAIT_MS: &str = "watcher.max_wait_ms";
    /// `scan.header_language`
    pub const HEADER_LANGUAGE: &str = "scan.header_language";
    /// `scan.excluded_folders`
    pub const EXCLUDED_FOLDERS: &str = "scan.excluded_folders";
    /// `scan.parse_timeout_ms`
    pub const PARSE_TIMEOUT_MS: &str = "scan.parse_timeout_ms";
    /// `scan.max_source_mb`
    pub const MAX_SOURCE_MB: &str = "scan.max_source_mb";
    /// `scan.max_signature_chars`
    pub const MAX_SIGNATURE_CHARS: &str = "scan.max_signature_chars";
    /// `scan.max_tsconfig_depth`
    pub const MAX_TSCONFIG_DEPTH: &str = "scan.max_tsconfig_depth";
    /// `scan.max_candidates`
    pub const MAX_CANDIDATES: &str = "scan.max_candidates";
    /// `scan.max_memory_mb`
    pub const MAX_MEMORY_MB: &str = "scan.max_memory_mb";
    /// `scan.max_left_out_listed`
    pub const MAX_LEFT_OUT_LISTED: &str = "scan.max_left_out_listed";
    /// `scan.max_scope_entries`
    pub const MAX_SCOPE_ENTRIES: &str = "scan.max_scope_entries";
    /// `scan.overview_depth`
    pub const OVERVIEW_DEPTH: &str = "scan.overview_depth";
    /// `scan.overview_max_folders`
    pub const OVERVIEW_MAX_FOLDERS: &str = "scan.overview_max_folders";
    /// `level2.max_index_bytes`
    pub const LEVEL2_MAX_INDEX_BYTES: &str = "level2.max_index_bytes";
    /// `level2.timeout_seconds`
    pub const LEVEL2_TIMEOUT_SECONDS: &str = "level2.timeout_seconds";
    /// `level2.max_memory_mb`
    pub const LEVEL2_MAX_MEMORY_MB: &str = "level2.max_memory_mb";
    /// `level2.indexer_memory_mb`
    pub const LEVEL2_INDEXER_MEMORY_MB: &str = "level2.indexer_memory_mb";
    /// `level2.max_output_bytes`
    pub const LEVEL2_MAX_OUTPUT_BYTES: &str = "level2.max_output_bytes";
    /// `level2.min_mapped`
    pub const LEVEL2_MIN_MAPPED: &str = "level2.min_mapped";
    /// `level2.min_language_share`
    pub const LEVEL2_MIN_LANGUAGE_SHARE: &str = "level2.min_language_share";
    /// `level2.max_created_symbols`
    pub const LEVEL2_MAX_CREATED_SYMBOLS: &str = "level2.max_created_symbols";
    /// `level2.confirm_window_cooldown_seconds`
    pub const LEVEL2_CONFIRM_WINDOW_COOLDOWN_SECONDS: &str =
        "level2.confirm_window_cooldown_seconds";
    /// `level2.ui_cooldown_seconds`
    pub const LEVEL2_UI_COOLDOWN_SECONDS: &str = "level2.ui_cooldown_seconds";
    /// `level2.compile_commands`
    pub const LEVEL2_COMPILE_COMMANDS: &str = "level2.compile_commands";
    /// `level2.max_parallel_runs`
    pub const LEVEL2_MAX_PARALLEL_RUNS: &str = "level2.max_parallel_runs";
    /// `server.port`
    pub const SERVER_PORT: &str = "server.port";
    /// `editor.url_template`
    pub const EDITOR_URL_TEMPLATE: &str = "editor.url_template";
    /// `editor.allowed_schemes`
    pub const EDITOR_ALLOWED_SCHEMES: &str = "editor.allowed_schemes";
    /// `ui.default_theme`
    pub const UI_DEFAULT_THEME: &str = "ui.default_theme";
    /// `ui.dir`
    pub const UI_DIR: &str = "ui.dir";
    /// `ui.launch_code_seconds`
    pub const UI_LAUNCH_CODE_SECONDS: &str = "ui.launch_code_seconds";
    /// `ui.level2_poll_seconds`
    pub const UI_LEVEL2_POLL_SECONDS: &str = "ui.level2_poll_seconds";
    /// `ui.approximate_languages`
    pub const UI_APPROXIMATE_LANGUAGES: &str = "ui.approximate_languages";
    /// `ui.level2_poll_max_seconds`
    pub const UI_LEVEL2_POLL_MAX_SECONDS: &str = "ui.level2_poll_max_seconds";
}

/// Characters that make a folder name a path.
pub const PATH_SEPARATORS: [char; 2] = ['/', '\\'];

/// Separates the scheme of a URL from the rest.
pub const URL_SCHEME_SEPARATOR: char = ':';
/// Placeholder of the editor template that stands for the file path.
pub const PLACEHOLDER_PATH: &str = "{path}";
/// Characters besides lower-case letters and digits that a URL scheme may contain.
pub const SCHEME_EXTRA_CHARS: [char; 3] = ['+', '-', '.'];
/// The characters besides lower-case letters and digits that a language id may hold.
pub const LANGUAGE_ID_EXTRA_CHARS: [char; 3] = ['+', '-', '_'];

/// Tables of the project file that are never read: a scanned repository must not switch on
/// running its own build scripts (`level2`, ADR 0033, decision 9), allow other URL schemes for
/// "open in editor" (`editor`), point the server at a folder (`ui`) (ADR 0030, decisions 7, 12) or
/// lift the size limit of the HTML export (`export`, ADR 0090) or keep the MCP log longer
/// (`mcp_log`, ADR 0131) or choose what the machine polls and where it reads folders (`work`, ADR 0315).
pub const UNTRUSTED_PROJECT_TABLES: [&str; 6] =
    ["level2", "editor", "ui", "export", "mcp_log", "work"];

/// Settings that no longer exist and are ignored when a file or flag still sets them, so that an old
/// user file does not stop the program from starting: `(table, key)`. `budgets.binary_size_mb` was
/// only a target for CI and was removed with ADR 0222. `snapshots.retention_count` and
/// `snapshots.retention_max` went with ADR 0272: only the user deletes snapshots.
pub const RETIRED_KEYS: [(&str, &str); 3] = [
    ("budgets", "binary_size_mb"),
    ("snapshots", "retention_count"),
    ("snapshots", "retention_max"),
];

/// Tables inside a table that the project file may not set although the rest of the table is
/// allowed: `explain.ai` decides whether source text is sent to an AI provider, so a scanned
/// repository must not switch it on or choose where the text goes (ADR 0187). The flow diagram
/// (`explain.flow`) stays open. The limits of a base scan (`compare.base_*`, ADR 0305) are
/// single keys of this kind: a scanned repository must not lift what the machine spends on
/// writing a foreign tree, so they are dropped from the project file like a table.
pub const UNTRUSTED_PROJECT_SUBTABLES: &[(&str, &str)] = &[
    ("explain", "ai"),
    ("compare", "base_scan_max_files"),
    ("compare", "base_scan_max_entries"),
    ("compare", "base_scan_max_bytes"),
    ("compare", "base_scan_max_file_bytes"),
    ("compare", "base_scan_max_depth"),
    ("compare", "base_scan_max_seconds"),
    ("compare", "base_scan_per_hour"),
    ("compare", "base_fetch_seconds"),
    ("compare", "base_fetch_max_bytes"),
    ("compare", "base_snapshots_kept"),
];

/// URL schemes that run script or open local files in a browser. They are refused in
/// `editor.allowed_schemes` in every layer (ADR 0030).
pub const FORBIDDEN_EDITOR_SCHEMES: [&str; 4] = ["javascript", "data", "file", "vbscript"];

/// Table that holds the scan limits.
pub const SCAN_TABLE: &str = "scan";
/// Settings of [`SCAN_TABLE`] that the project file may only lower: a scanned repository must not
/// lift the protection of the machine that scans it (#54). The user file and the flags may still
/// raise them.
pub const LOWER_ONLY_SCAN_KEYS: [&str; 4] = [
    "max_source_mb",
    "parse_timeout_ms",
    "max_candidates",
    "max_memory_mb",
];

/// Header of a table in an array of tables, as it starts a layer in `.codeskimr.toml`.
pub const LAYER_TABLE_HEADER: &str = "[[layers]]";
/// Header of an entry of the exception list of the unused symbols.
pub const UNUSED_TABLE_HEADER: &str = "[[unused.ignore]]";
/// What may follow `[rules` or `[[rules` in a header: the end of the name or a sub-table.
pub const TABLE_NAME_END: [char; 2] = [']', '.'];
/// Start of the header of the table `rules` and of its sub-tables, such as `[rules]`.
pub const RULES_TABLE_HEADER: &str = "[rules";
/// Start of the header of an array of tables below `rules`, such as `[[rules.forbid]]`.
pub const RULES_ARRAY_HEADER: &str = "[[rules";
/// Start of the header of the table `bridges` and of its sub-tables, such as `[bridges]`.
pub const BRIDGES_TABLE_HEADER: &str = "[bridges";
/// Start of the header of an array of tables below `bridges`, such as `[[bridges.rule]]`.
pub const BRIDGES_ARRAY_HEADER: &str = "[[bridges";
/// Start of the header of the table `conventions`, such as `[conventions]`.
pub const CONVENTIONS_TABLE_HEADER: &str = "[conventions";
/// The codes of the convention rules that `conventions.disabled_rules` can switch off. `CHK-103`
/// is not among them: the layer rule is set by the layers (ADR 0054), and `CHK-107` belongs to
/// the architecture rules.
pub const SWITCHABLE_CHECKS: [&str; 5] = ["CHK-101", "CHK-102", "CHK-104", "CHK-105", "CHK-106"];
/// The codes of the convention rules that can be given a severity (ADR 0161): the switchable ones
/// and the layer rule `CHK-103`.
pub const SEVERITY_CHECKS: [&str; 6] = [
    "CHK-101", "CHK-102", "CHK-103", "CHK-104", "CHK-105", "CHK-106",
];
/// First character of every table header line.
pub const TABLE_HEADER_START: char = '[';
/// Separates the kept part of the project file from the written layers.
pub const BLOCK_SEPARATOR: &str = "\n\n";
/// Ends a line.
pub const LINE_END: char = '\n';
/// Ends a line in a file written on Windows.
pub const WINDOWS_LINE_END: &str = "\r\n";

/// Words of a key name that mark a value as secret (a word is a part between `.` or `_`). Such a
/// value is never shown by [`super::EffectiveSetting`]: the configuration holds no secret today,
/// and this keeps one that is added later from reaching a screen.
pub const SECRET_KEY_WORDS: [&str; 9] = [
    "token",
    "secret",
    "password",
    "passwd",
    "credential",
    "credentials",
    "private",
    "key",
    "apikey",
];

/// Separator of the words inside a key name.
pub const WORD_SEPARATOR: char = '_';

/// Hyphen, which also separates the words of a key name.
pub const HYPHEN: char = '-';

/// Marks a drive letter in an absolute Windows path (`C:\`).
pub const DRIVE_MARK: char = ':';
/// Smallest `work.poll_seconds`: a remote is not asked more often (ADR 0315).
pub const WORK_POLL_SECONDS_MIN: u32 = 15;
/// Largest `work.fetch_depth` (ADR 0315).
pub const WORK_FETCH_DEPTH_MAX: u32 = 200;
/// The most bytes `work.task_file_bytes` may allow.
/// The deepest walk over callees for "environment changed" (ADR 0315).
pub const WORK_ENV_DEPTH_MAX: u32 = 3;
pub const WORK_TASK_FILE_BYTES_MAX: u64 = 1_048_576;
/// The part of a path that goes one folder up.
pub const PARENT_PART: &str = "..";
