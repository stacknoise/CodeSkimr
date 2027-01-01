//! Range checks of the typed configuration (blueprint section 14: validated at start-up).

use std::collections::HashSet;

use super::consts::{
    CALL_NAME_EXTRA, COMPILE_COMMANDS_DOTS, COMPILE_COMMANDS_FORBIDDEN,
    COMPILE_COMMANDS_MAX_ENTRIES, COMPILE_COMMANDS_SEPARATOR, COMPILE_COMMANDS_SUFFIX,
    DECIMAL_POINT, DRIVE_MARK, FORBIDDEN_EDITOR_SCHEMES, LANGUAGE_ID_EXTRA_CHARS,
    MAX_COMPARE_LINES_LIMIT, MAX_CREATED_SYMBOLS_LIMIT, MAX_INDEX_BYTES_LIMIT,
    MAX_INDEXER_MEMORY_MB, MAX_MCP_LOG_KEEP_COUNT, MAX_MCP_LOG_KEEP_DAYS, MAX_MCP_LOG_KEEP_MB,
    MAX_OUTPUT_BYTES_LIMIT, MAX_PARALLEL_RUNS_LIMIT, MAX_TIMEOUT_SECONDS_LIMIT,
    MAX_TSCONFIG_DEPTH_LIMIT, NEGATIVE_MARK, NO_FRACTION, PARENT_PART, PATH_SEPARATORS,
    PERCENT_MAX, PLACEHOLDER_PATH, PREFIX_MARK, SCHEME_EXTRA_CHARS, SEVERITY_CHECKS,
    SWITCHABLE_CHECKS, UI_COOLDOWN_MIN_SECONDS, UNIT_MAX, UNIT_MIN, URL_SCHEME_SEPARATOR,
    WORK_ENV_DEPTH_MAX, WORK_FETCH_DEPTH_MAX, WORK_POLL_SECONDS_MIN, WORK_TASK_FILE_BYTES_MAX,
    keys,
};
use super::error::{ConfigError, Violation};
use super::model::{
    Annotations, Budgets, Compare, Config, Conventions, Editor, Explain, Graph, KeySources, Level2,
    McpLimits, McpLogKeep, MetricThresholds, Scan, Ui, Work,
};

fn check_keys(sources: &KeySources) -> Result<(), ConfigError> {
    positive(keys::KEYS_MAX_FILES, sources.max_files)?;
    positive(keys::KEYS_MAX_FILE_KB, sources.max_file_kb)?;
    positive(keys::KEYS_MAX_DEPTH, sources.max_depth)
}

/// Checks every value of `config`.
///
/// # Errors
/// `ConfigError::OutOfRange` (CFG-101) naming the first offending key.
pub(super) fn validate(config: &Config) -> Result<(), ConfigError> {
    check_metrics(&config.metrics)?;
    check_budgets(&config.budgets)?;
    check_mcp(&config.mcp)?;
    check_mcp_log(&config.mcp_log)?;
    positive(keys::WARN_SIZE_MB, config.snapshots.warn_size_mb)?;
    positive(keys::RECENT_COUNT, config.scans.recent_count)?;
    positive(keys::RECENT_MAX, config.scans.recent_max)?;
    positive(keys::STALE_HINT, config.projects.stale_hint)?;
    positive(keys::DEBOUNCE_MS, config.watcher.debounce_ms)?;
    positive(keys::MAX_WAIT_MS, config.watcher.max_wait_ms)?;
    if config.watcher.max_wait_ms < config.watcher.debounce_ms {
        return fail(
            keys::MAX_WAIT_MS,
            Violation::MustNotBeBelow(keys::DEBOUNCE_MS),
        );
    }
    positive(keys::NGRAM_SIZE, config.similarity.ngram_size)?;
    positive(keys::WINDOW_SIZE, config.similarity.window_size)?;
    positive(keys::MIN_TOKENS, config.similarity.min_tokens)?;
    positive(keys::SERVER_PORT, u32::from(config.server.port))?;
    check_conventions(&config.conventions)?;
    check_keys(&config.keys)?;
    check_annotations(&config.annotations)?;
    check_layers(config)?;
    check_unused(config)?;
    check_rules(config)?;
    check_bridges(config)?;
    check_scan(&config.scan)?;
    check_level2(&config.level2)?;
    check_editor(&config.editor)?;
    check_ui(&config.ui)?;
    check_graph(&config.graph)?;
    positive(keys::EXPORT_MAX_REFERENCES, config.export.max_references)?;
    check_compare(&config.compare)?;
    check_work(&config.work)?;
    check_explain(&config.explain)
}

/// The limits of the area "Work in progress" (ADR 0315).
fn check_work(work: &Work) -> Result<(), ConfigError> {
    if work.poll_seconds < WORK_POLL_SECONDS_MIN {
        return fail(
            keys::WORK_POLL_SECONDS,
            Violation::MustReach(WORK_POLL_SECONDS_MIN),
        );
    }
    positive(keys::WORK_FETCH_DEPTH, work.fetch_depth)?;
    if work.fetch_depth > WORK_FETCH_DEPTH_MAX {
        return fail(
            keys::WORK_FETCH_DEPTH,
            Violation::MustNotPass(u64::from(WORK_FETCH_DEPTH_MAX)),
        );
    }
    for (key, value) in [
        (keys::WORK_MAX_REFS, work.max_refs),
        (keys::WORK_FETCH_SECONDS, work.fetch_seconds),
        (keys::WORK_MAX_BRANCHES, work.max_branches),
        (keys::WORK_SCANS_PER_HOUR, work.scans_per_hour),
        (
            keys::WORK_MACHINE_POLLS_PARALLEL,
            work.machine_polls_parallel,
        ),
        (
            keys::WORK_MACHINE_SCANS_PER_HOUR,
            work.machine_scans_per_hour,
        ),
        (keys::WORK_STATES_KEPT, work.states_kept),
        (keys::WORK_KEEP_DAYS_AFTER_MERGE, work.keep_days_after_merge),
    ] {
        positive(key, value)?;
    }
    if !work.folder_roots.iter().all(|root| is_folder_root(root)) {
        return fail(keys::WORK_FOLDER_ROOTS, Violation::MustBeFolderRoot);
    }
    positive64(keys::WORK_MAX_REF_LIST_BYTES, work.max_ref_list_bytes)?;
    check_read_limits(work)?;
    positive64(keys::WORK_FETCH_MAX_BYTES, work.fetch_max_bytes)
}

/// The limits of what is read and shown of a work: the task file, the text to copy, the depth of
/// the environment.
fn check_read_limits(work: &Work) -> Result<(), ConfigError> {
    check_task_file_bytes(work.task_file_bytes)?;
    check_copy(work)?;
    check_plan(work)?;
    check_env_depth(work)
}

/// The limits of the plan of an agent (ADR 0317): each at least 1.
fn check_plan(work: &Work) -> Result<(), ConfigError> {
    positive(keys::WORK_PLAN_CHARS, work.plan_chars)?;
    positive(keys::WORK_PLAN_WRITES_PER_HOUR, work.plan_writes_per_hour)
}

/// The limits of the text to copy for an agent: each at least 1.
fn check_copy(work: &Work) -> Result<(), ConfigError> {
    positive(keys::WORK_COPY_NAME_CHARS, work.copy_name_chars)?;
    positive(keys::WORK_COPY_ITEMS, work.copy_items)?;
    positive(keys::WORK_COPY_CHARS, work.copy_chars)
}

/// The depth of the walk over callees: 1 to [`WORK_ENV_DEPTH_MAX`].
fn check_env_depth(work: &Work) -> Result<(), ConfigError> {
    positive(keys::WORK_ENV_DEPTH, work.env_depth)?;
    if work.env_depth > WORK_ENV_DEPTH_MAX {
        return fail(
            keys::WORK_ENV_DEPTH,
            Violation::MustNotPass(u64::from(WORK_ENV_DEPTH_MAX)),
        );
    }
    Ok(())
}

/// The largest task file that is read: at least one byte, at most [`WORK_TASK_FILE_BYTES_MAX`].
fn check_task_file_bytes(bytes: u64) -> Result<(), ConfigError> {
    positive64(keys::WORK_TASK_FILE_BYTES, bytes)?;
    if bytes > WORK_TASK_FILE_BYTES_MAX {
        return fail(
            keys::WORK_TASK_FILE_BYTES,
            Violation::MustNotPass(WORK_TASK_FILE_BYTES_MAX),
        );
    }
    Ok(())
}

/// Whether `root` can be a root for folder sources: absolute (a separator or a drive and a
/// separator in front), at least one folder below the root, no `..` part and no control character.
fn is_folder_root(root: &str) -> bool {
    if root.chars().any(char::is_control) {
        return false;
    }
    let mut chars = root.chars();
    let (first, second, third) = (chars.next(), chars.next(), chars.next());
    let below = match (first, second, third) {
        (Some(a), _, _) if PATH_SEPARATORS.contains(&a) => root,
        (Some(a), Some(DRIVE_MARK), Some(c))
            if a.is_ascii_alphabetic() && PATH_SEPARATORS.contains(&c) =>
        {
            &root[a.len_utf8() + DRIVE_MARK.len_utf8()..]
        }
        _ => return false,
    };
    let mut parts = below.split(PATH_SEPARATORS).filter(|part| !part.is_empty());
    parts.clone().next().is_some() && parts.all(|part| part != PARENT_PART)
}

/// Every limit of the comparison.
fn check_compare(compare: &Compare) -> Result<(), ConfigError> {
    positive(keys::COMPARE_MAX_SYMBOLS, compare.max_symbols)?;
    positive(keys::COMPARE_MAX_USAGES, compare.max_usages)?;
    check_compare_lines(compare.max_lines)?;
    check_metric_thresholds(compare)?;
    check_base_scan_limits(compare)
}

/// The limits of the explanation of code must be positive.
fn check_explain(explain: &Explain) -> Result<(), ConfigError> {
    positive(keys::EXPLAIN_FLOW_MAX_NODES, explain.flow.max_nodes)?;
    positive(keys::EXPLAIN_AI_MAX_CHARS, explain.ai.max_chars)?;
    positive(
        keys::EXPLAIN_AI_MAX_OUTPUT_TOKENS,
        explain.ai.max_output_tokens,
    )?;
    positive(keys::EXPLAIN_AI_TIMEOUT_SECONDS, explain.ai.timeout_seconds)?;
    positive(
        keys::EXPLAIN_AI_REVIEW_MAX_CHARS,
        explain.ai.review_max_chars,
    )?;
    positive(
        keys::EXPLAIN_AI_REVIEW_MAX_OUTPUT_TOKENS,
        explain.ai.review_max_output_tokens,
    )?;
    positive(
        keys::EXPLAIN_AI_REVIEW_TIMEOUT_SECONDS,
        explain.ai.review_timeout_seconds,
    )
}

/// `value` of the setting `key` must be positive and at most `limit`.
fn bounded(key: &'static str, value: u32, limit: u32) -> Result<(), ConfigError> {
    positive(key, value)?;
    if value > limit {
        return fail(key, Violation::MustNotPass(u64::from(limit)));
    }
    Ok(())
}

/// The three limits of the MCP log must be positive and at most their upper bounds.
fn check_mcp_log(keep: &McpLogKeep) -> Result<(), ConfigError> {
    bounded(
        keys::MCP_LOG_KEEP_DAYS,
        keep.keep_days,
        MAX_MCP_LOG_KEEP_DAYS,
    )?;
    bounded(
        keys::MCP_LOG_KEEP_COUNT,
        keep.keep_count,
        MAX_MCP_LOG_KEEP_COUNT,
    )?;
    bounded(keys::MCP_LOG_KEEP_MB, keep.keep_mb, MAX_MCP_LOG_KEEP_MB)
}

/// `scan.max_tsconfig_depth` must be positive and at most `MAX_TSCONFIG_DEPTH_LIMIT`.
fn check_tsconfig_depth(depth: u32) -> Result<(), ConfigError> {
    bounded(keys::MAX_TSCONFIG_DEPTH, depth, MAX_TSCONFIG_DEPTH_LIMIT)
}

/// `compare.max_lines` must be positive and at most `MAX_COMPARE_LINES_LIMIT`.
fn check_compare_lines(max_lines: u32) -> Result<(), ConfigError> {
    bounded(keys::COMPARE_MAX_LINES, max_lines, MAX_COMPARE_LINES_LIMIT)
}

/// The sizes and limits of the dependency map must be positive.
fn check_graph(graph: &Graph) -> Result<(), ConfigError> {
    positive(keys::GRAPH_NODE_WIDTH, graph.node_width)?;
    positive(keys::GRAPH_NODE_HEIGHT, graph.node_height)?;
    positive(keys::GRAPH_ROW_BOXES, graph.row_boxes)?;
    positive(keys::GRAPH_RISK_MAX, graph.risk_max)?;
    positive(keys::GRAPH_MAX_MODULES, graph.max_modules)?;
    positive(keys::GRAPH_MAX_FILES, graph.max_files)?;
    positive(keys::GRAPH_MAX_PLACES, graph.max_places)?;
    positive(keys::GRAPH_SUGGEST_MAX_LAYERS, graph.suggest_max_layers)
}

/// The thresholds of the metric changes (ADR 0114) must be positive: zero would list every move.
fn check_metric_thresholds(compare: &Compare) -> Result<(), ConfigError> {
    positive(keys::COMPARE_RISK_MANY_CALLERS, compare.risk_many_callers)?;
    positive(
        keys::COMPARE_RISK_SOFT_FOR_MEDIUM,
        compare.risk_soft_for_medium,
    )?;
    positive(keys::COMPARE_METRIC_MIN_CC, compare.metric_min_cc)?;
    positive(keys::COMPARE_METRIC_MIN_MI, compare.metric_min_mi)?;
    positive(keys::COMPARE_METRIC_MIN_CE, compare.metric_min_ce)?;
    positive(
        keys::COMPARE_METRIC_MIN_INSTABILITY,
        compare.metric_min_instability,
    )?;
    positive(keys::COMPARE_METRIC_LOC_GROWTH, compare.metric_loc_growth)
}

/// The limits of a base scan (ADR 0305) must be positive: zero would refuse every scan, or for
/// the number of kept base scans delete the one that was just made.
fn check_base_scan_limits(compare: &Compare) -> Result<(), ConfigError> {
    positive(
        keys::COMPARE_BASE_SCAN_MAX_FILES,
        compare.base_scan_max_files,
    )?;
    positive(
        keys::COMPARE_BASE_SCAN_MAX_ENTRIES,
        compare.base_scan_max_entries,
    )?;
    positive64(
        keys::COMPARE_BASE_SCAN_MAX_BYTES,
        compare.base_scan_max_bytes,
    )?;
    positive64(
        keys::COMPARE_BASE_SCAN_MAX_FILE_BYTES,
        compare.base_scan_max_file_bytes,
    )?;
    positive(
        keys::COMPARE_BASE_SCAN_MAX_DEPTH,
        compare.base_scan_max_depth,
    )?;
    positive(
        keys::COMPARE_BASE_SCAN_MAX_SECONDS,
        compare.base_scan_max_seconds,
    )?;
    positive(keys::COMPARE_BASE_SCAN_PER_HOUR, compare.base_scan_per_hour)?;
    positive(keys::COMPARE_BASE_FETCH_SECONDS, compare.base_fetch_seconds)?;
    positive64(
        keys::COMPARE_BASE_FETCH_MAX_BYTES,
        compare.base_fetch_max_bytes,
    )?;
    positive(
        keys::COMPARE_BASE_SNAPSHOTS_KEPT,
        compare.base_snapshots_kept,
    )
}

fn check_conventions(conventions: &Conventions) -> Result<(), ConfigError> {
    positive(keys::MAX_FUNCTION_LINES, conventions.max_function_lines)?;
    positive(
        keys::MAX_COGNITIVE_COMPLEXITY,
        conventions.max_cognitive_complexity,
    )?;
    positive(keys::MAX_PARAMETERS, conventions.max_parameters)?;
    // `max_constructor_parameters` may be 0 (the same limit as `max_parameters`); it is unsigned.
    positive(
        keys::DUPLICATE_SIMILARITY_PERCENT,
        conventions.duplicate_similarity_percent,
    )?;
    positive(keys::DUPLICATE_MIN_LINES, conventions.duplicate_min_lines)?;
    positive(keys::DUPLICATE_MAX_OWNERS, conventions.duplicate_max_owners)?;
    percent(
        keys::DUPLICATE_SIMILARITY_PERCENT,
        conventions.duplicate_similarity_percent,
    )?;
    check_test_patterns(&conventions.test_patterns)?;
    check_exempt_calls(&conventions.exempt_calls)?;
    check_allowed_numbers(&conventions.allowed_numbers)?;
    check_disabled_rules(&conventions.disabled_rules)?;
    check_severity_rules(conventions)
}

/// Every entry of `conventions.exempt_calls` is a name of letters, digits and `_`, with an optional
/// `*` at its end; nothing else (no regular expression, no qualified name).
fn check_exempt_calls(entries: &[String]) -> Result<(), ConfigError> {
    let name = |entry: &String| {
        let bare = entry.strip_suffix(PREFIX_MARK).unwrap_or(entry);
        !bare.is_empty()
            && bare
                .chars()
                .all(|ch| ch.is_alphanumeric() || ch == CALL_NAME_EXTRA)
    };
    if entries.iter().all(name) {
        return Ok(());
    }
    fail(keys::EXEMPT_CALLS, Violation::MustBeCallName)
}

/// Every entry of `conventions.allowed_numbers` is a number as the code writes it: digits with
/// one point at most, and a minus sign in front (ADR 0246).
fn check_allowed_numbers(entries: &[String]) -> Result<(), ConfigError> {
    let number = |entry: &String| {
        let bare = entry.strip_prefix(NEGATIVE_MARK).unwrap_or(entry);
        let (whole, fraction) = bare
            .split_once(DECIMAL_POINT)
            .unwrap_or((bare, NO_FRACTION));
        let digits = |part: &str| !part.is_empty() && part.chars().all(|ch| ch.is_ascii_digit());
        digits(whole) && digits(fraction)
    };
    if entries.iter().all(number) {
        return Ok(());
    }
    fail(keys::ALLOWED_NUMBERS, Violation::MustBeNumber)
}

/// Every entry of `conventions.test_patterns` must compile as a glob.
fn check_test_patterns(patterns: &[String]) -> Result<(), ConfigError> {
    if patterns
        .iter()
        .all(|pattern| globset::Glob::new(pattern).is_ok())
    {
        return Ok(());
    }
    fail(keys::TEST_PATTERNS, Violation::MustBeGlob)
}

/// Only the codes in [`SWITCHABLE_CHECKS`] can be switched off.
fn check_disabled_rules(disabled: &[String]) -> Result<(), ConfigError> {
    if disabled
        .iter()
        .all(|code| SWITCHABLE_CHECKS.contains(&code.as_str()))
    {
        return Ok(());
    }
    fail(keys::DISABLED_RULES, Violation::MustBeCheckRule)
}

/// The severity lists name rules that can have one, and no rule is in both.
fn check_severity_rules(conventions: &Conventions) -> Result<(), ConfigError> {
    let lists = [
        (keys::WARNING_RULES, &conventions.warning_rules),
        (keys::INFO_RULES, &conventions.info_rules),
    ];
    for (key, list) in lists {
        if !list
            .iter()
            .all(|code| SEVERITY_CHECKS.contains(&code.as_str()))
        {
            return fail(key, Violation::MustBeCheckRule);
        }
    }
    if conventions
        .warning_rules
        .iter()
        .any(|code| conventions.info_rules.contains(code))
    {
        return fail(keys::INFO_RULES, Violation::MustBeCheckRule);
    }
    Ok(())
}

fn check_annotations(annotations: &Annotations) -> Result<(), ConfigError> {
    positive(
        keys::ANNOTATIONS_RETENTION_DAYS,
        annotations.dismissed_retention_days,
    )?;
    positive(keys::ANNOTATIONS_MAX_TEXT_CHARS, annotations.max_text_chars)?;
    positive(
        keys::ANNOTATIONS_MAX_TITLE_CHARS,
        annotations.max_title_chars,
    )?;
    positive(
        keys::ANNOTATIONS_MAX_ASSIGNEE_CHARS,
        annotations.max_assignee_chars,
    )?;
    positive(keys::ANNOTATIONS_MAX_NAME_CHARS, annotations.max_name_chars)?;
    positive(
        keys::ANNOTATIONS_MAX_PARAMETER_CHARS,
        annotations.max_parameter_chars,
    )?;
    positive(keys::ANNOTATIONS_MAX_PARAMETERS, annotations.max_parameters)?;
    positive(
        keys::ANNOTATIONS_DEFAULT_PAGE,
        annotations.default_page_size,
    )?;
    if annotations.default_page_size > annotations.max_page_size {
        return fail(
            keys::ANNOTATIONS_DEFAULT_PAGE,
            Violation::MustNotExceed(keys::ANNOTATIONS_MAX_PAGE),
        );
    }
    if annotations.max_title_chars > annotations.max_text_chars {
        return fail(
            keys::ANNOTATIONS_MAX_TITLE_CHARS,
            Violation::MustNotExceed(keys::ANNOTATIONS_MAX_TEXT_CHARS),
        );
    }
    Ok(())
}

fn check_layers(config: &Config) -> Result<(), ConfigError> {
    let mut seen = HashSet::new();
    let each_valid = config.layers.iter().all(|rule| {
        !rule.namespaces.is_empty() && rule.to_layer().is_some() && seen.insert(rule.name.as_str())
    });
    if !(each_valid && config.layers.iter().all(|rule| rule.uses_only(&seen))) {
        return fail(keys::LAYERS, Violation::MustBeLayerRule);
    }
    Ok(())
}

fn check_unused(config: &Config) -> Result<(), ConfigError> {
    if config
        .unused
        .ignore
        .iter()
        .all(super::model::UnusedIgnore::is_valid)
    {
        Ok(())
    } else {
        fail(keys::UNUSED_IGNORE, Violation::MustBeUnusedIgnore)
    }
}

fn check_rules(config: &Config) -> Result<(), ConfigError> {
    let rules = &config.rules;
    if has_twin_rules(rules) {
        return fail(keys::RULES, Violation::MustBeArchitectureRule);
    }
    if rules.forbid.iter().all(super::model::ForbidRule::is_valid)
        && rules
            .public_api
            .iter()
            .all(super::model::PublicApiRule::is_valid)
    {
        Ok(())
    } else {
        fail(keys::RULES, Violation::MustBeArchitectureRule)
    }
}

fn check_bridges(config: &Config) -> Result<(), ConfigError> {
    positive(keys::BRIDGES_MAX_LINKS, config.bridges.max_links)?;
    if config.bridges.is_valid() {
        Ok(())
    } else {
        fail(keys::BRIDGES, Violation::MustBeBridgeRule)
    }
}

/// Whether two entries would get the same id of a rule: their violations could not be told apart in
/// the held state (ADR 0104, point 3).
fn has_twin_rules(rules: &super::model::Rules) -> bool {
    let mut forbid = HashSet::new();
    let mut modules = HashSet::new();
    rules
        .forbid
        .iter()
        .any(|rule| !forbid.insert((rule.from.as_str(), rule.to.as_str())))
        || rules
            .public_api
            .iter()
            .any(|rule| !modules.insert(rule.module.as_str()))
}

fn fail(key: &'static str, violation: Violation) -> Result<(), ConfigError> {
    Err(ConfigError::OutOfRange { key, violation })
}

fn positive(key: &'static str, value: u32) -> Result<(), ConfigError> {
    if value == 0 {
        fail(key, Violation::MustBePositive)
    } else {
        Ok(())
    }
}

fn positive64(key: &'static str, value: u64) -> Result<(), ConfigError> {
    if value == 0 {
        fail(key, Violation::MustBePositive)
    } else {
        Ok(())
    }
}

fn percent(key: &'static str, value: u32) -> Result<(), ConfigError> {
    if value > PERCENT_MAX {
        fail(key, Violation::MustBePercent)
    } else {
        Ok(())
    }
}

fn share(key: &'static str, value: f64) -> Result<(), ConfigError> {
    if (UNIT_MIN..=UNIT_MAX).contains(&value) {
        Ok(())
    } else {
        fail(key, Violation::MustBeShare)
    }
}

fn check_metrics(metrics: &MetricThresholds) -> Result<(), ConfigError> {
    positive(keys::CYCLOMATIC_GOOD_MAX, metrics.cyclomatic_good_max)?;
    if metrics.cyclomatic_good_max >= metrics.cyclomatic_medium_max {
        return fail(
            keys::CYCLOMATIC_GOOD_MAX,
            Violation::MustBeBelow(keys::CYCLOMATIC_MEDIUM_MAX),
        );
    }
    percent(
        keys::MAINTAINABILITY_GOOD_MIN,
        metrics.maintainability_good_min,
    )?;
    positive(
        keys::MAINTAINABILITY_MEDIUM_MIN,
        metrics.maintainability_medium_min,
    )?;
    if metrics.maintainability_good_min <= metrics.maintainability_medium_min {
        return fail(
            keys::MAINTAINABILITY_GOOD_MIN,
            Violation::MustBeAbove(keys::MAINTAINABILITY_MEDIUM_MIN),
        );
    }
    share(keys::INSTABILITY_STABLE_MAX, metrics.instability_stable_max)?;
    share(keys::INSTABILITY_MEDIUM_MAX, metrics.instability_medium_max)?;
    if metrics.instability_stable_max > metrics.instability_medium_max {
        return fail(
            keys::INSTABILITY_STABLE_MAX,
            Violation::MustNotExceed(keys::INSTABILITY_MEDIUM_MAX),
        );
    }
    Ok(())
}

fn check_budgets(budgets: &Budgets) -> Result<(), ConfigError> {
    let timings = [
        (keys::COLD_START_MS, budgets.cold_start_ms),
        (keys::SEARCH_KEYSTROKE_MS, budgets.search_keystroke_ms),
        (keys::EXPLORER_SWITCH_MS, budgets.explorer_switch_ms),
        (keys::USAGES_QUERY_MS, budgets.usages_query_ms),
        (keys::GRAPH_LAYOUT_MS, budgets.graph_layout_ms),
        (keys::FULL_SCAN_MS, budgets.full_scan_100k_loc_ms),
        (keys::INCREMENTAL_RESCAN_MS, budgets.incremental_rescan_ms),
        (keys::PACK_LOAD_MS, budgets.pack_load_ms),
        (keys::STATISTICS_OVERVIEW_MS, budgets.statistics_overview_ms),
        (keys::SCAN_COMPARE_MS, budgets.scan_compare_ms),
        (keys::PATTERNS_FIND_MS, budgets.patterns_find_ms),
        (keys::CONVENTIONS_CHECK_MS, budgets.conventions_check_ms),
        (keys::MEMORY_MB, budgets.memory_1m_loc_mb),
    ];
    for (key, value) in timings {
        positive(key, value)?;
    }
    percent(keys::IDLE_CPU_PERCENT, budgets.idle_cpu_percent)?;
    percent(
        keys::REGRESSION_TOLERANCE_PERCENT,
        budgets.regression_tolerance_percent,
    )
}

fn check_mcp(mcp: &McpLimits) -> Result<(), ConfigError> {
    positive(keys::MCP_DEFAULT_LIMIT, mcp.default_limit)?;
    if mcp.default_limit > mcp.max_limit {
        return fail(
            keys::MCP_DEFAULT_LIMIT,
            Violation::MustNotExceed(keys::MCP_MAX_LIMIT),
        );
    }
    positive(keys::MCP_DEFAULT_DEPTH, mcp.default_depth)?;
    if mcp.default_depth > mcp.max_depth {
        return fail(
            keys::MCP_DEFAULT_DEPTH,
            Violation::MustNotExceed(keys::MCP_MAX_DEPTH),
        );
    }
    positive(
        keys::MCP_DEFAULT_SIMILARITY_PERCENT,
        mcp.default_similarity_percent,
    )?;
    percent(
        keys::MCP_DEFAULT_SIMILARITY_PERCENT,
        mcp.default_similarity_percent,
    )?;
    positive(keys::MCP_MAX_SNIPPET_BYTES, mcp.max_snippet_bytes)?;
    check_context_items(mcp)
}

/// The three budgets of `get_context` are positive, grow from short to long and stay within
/// `mcp.max_limit`.
fn check_context_items(mcp: &McpLimits) -> Result<(), ConfigError> {
    positive(keys::MCP_CONTEXT_ITEMS_SHORT, mcp.context_items_short)?;
    if mcp.context_items_medium < mcp.context_items_short {
        return fail(
            keys::MCP_CONTEXT_ITEMS_MEDIUM,
            Violation::MustNotBeBelow(keys::MCP_CONTEXT_ITEMS_SHORT),
        );
    }
    if mcp.context_items_long < mcp.context_items_medium {
        return fail(
            keys::MCP_CONTEXT_ITEMS_LONG,
            Violation::MustNotBeBelow(keys::MCP_CONTEXT_ITEMS_MEDIUM),
        );
    }
    if mcp.context_items_long > mcp.max_limit {
        return fail(
            keys::MCP_CONTEXT_ITEMS_LONG,
            Violation::MustNotExceed(keys::MCP_MAX_LIMIT),
        );
    }
    Ok(())
}

/// Every memory limit of one indexer must lie within what a machine can have.
fn check_indexer_memory(level2: &Level2) -> Result<(), ConfigError> {
    if level2
        .indexer_memory_mb
        .values()
        .any(|megabytes| *megabytes > MAX_INDEXER_MEMORY_MB)
    {
        return fail(
            keys::LEVEL2_INDEXER_MEMORY_MB,
            Violation::MustNotPass(u64::from(MAX_INDEXER_MEMORY_MB)),
        );
    }
    Ok(())
}

/// The ceilings of the limits of level 2: the UI lets the owner change them, so a slip of a zero
/// cannot exhaust the memory or the disk (ADR 0167).
fn check_level2_ceilings(level2: &Level2) -> Result<(), ConfigError> {
    let ceilings = [
        (
            keys::LEVEL2_MAX_INDEX_BYTES,
            level2.max_index_bytes,
            MAX_INDEX_BYTES_LIMIT,
        ),
        (
            keys::LEVEL2_MAX_OUTPUT_BYTES,
            level2.max_output_bytes,
            MAX_OUTPUT_BYTES_LIMIT,
        ),
        (
            keys::LEVEL2_MAX_MEMORY_MB,
            u64::from(level2.max_memory_mb),
            u64::from(MAX_INDEXER_MEMORY_MB),
        ),
        (
            keys::LEVEL2_MAX_CREATED_SYMBOLS,
            u64::from(level2.max_created_symbols),
            u64::from(MAX_CREATED_SYMBOLS_LIMIT),
        ),
        (
            keys::LEVEL2_TIMEOUT_SECONDS,
            u64::from(level2.timeout_seconds),
            u64::from(MAX_TIMEOUT_SECONDS_LIMIT),
        ),
    ];
    match ceilings.into_iter().find(|(_, value, limit)| value > limit) {
        Some((key, _, limit)) => fail(key, Violation::MustNotPass(limit)),
        None => Ok(()),
    }
}

fn check_level2(level2: &Level2) -> Result<(), ConfigError> {
    check_indexer_memory(level2)?;
    check_level2_ceilings(level2)?;
    if level2.max_index_bytes == 0 {
        return fail(keys::LEVEL2_MAX_INDEX_BYTES, Violation::MustBePositive);
    }
    positive(keys::LEVEL2_TIMEOUT_SECONDS, level2.timeout_seconds)?;
    positive(keys::LEVEL2_MAX_MEMORY_MB, level2.max_memory_mb)?;
    if level2.max_output_bytes < level2.max_index_bytes {
        return fail(
            keys::LEVEL2_MAX_OUTPUT_BYTES,
            Violation::MustNotBeBelow(keys::LEVEL2_MAX_INDEX_BYTES),
        );
    }
    positive(keys::LEVEL2_MAX_CREATED_SYMBOLS, level2.max_created_symbols)?;
    positive(
        keys::LEVEL2_CONFIRM_WINDOW_COOLDOWN_SECONDS,
        level2.confirm_window_cooldown_seconds,
    )?;
    positive(keys::LEVEL2_MAX_PARALLEL_RUNS, level2.max_parallel_runs)?;
    if level2.max_parallel_runs > MAX_PARALLEL_RUNS_LIMIT {
        return fail(
            keys::LEVEL2_MAX_PARALLEL_RUNS,
            Violation::MustNotPass(u64::from(MAX_PARALLEL_RUNS_LIMIT)),
        );
    }
    if level2.ui_cooldown_seconds < UI_COOLDOWN_MIN_SECONDS {
        return fail(
            keys::LEVEL2_UI_COOLDOWN_SECONDS,
            Violation::MustReach(UI_COOLDOWN_MIN_SECONDS),
        );
    }
    share(keys::LEVEL2_MIN_MAPPED, level2.min_mapped)?;
    share(keys::LEVEL2_MIN_LANGUAGE_SHARE, level2.min_language_share)?;
    check_compile_commands(&level2.compile_commands)
}

/// Every entry of `level2.compile_commands` is a `.json` file below the project folder.
fn check_compile_commands(places: &[String]) -> Result<(), ConfigError> {
    if u32::try_from(places.len()).map_or(true, |count| count > COMPILE_COMMANDS_MAX_ENTRIES) {
        return fail(
            keys::LEVEL2_COMPILE_COMMANDS,
            Violation::MustNotPass(u64::from(COMPILE_COMMANDS_MAX_ENTRIES)),
        );
    }
    let is_bad = |place: &String| {
        !place.ends_with(COMPILE_COMMANDS_SUFFIX)
            || place.contains(COMPILE_COMMANDS_FORBIDDEN)
            || place
                .split(COMPILE_COMMANDS_SEPARATOR)
                .any(|part| part.is_empty() || COMPILE_COMMANDS_DOTS.contains(&part))
    };
    if places.iter().any(is_bad) {
        return fail(keys::LEVEL2_COMPILE_COMMANDS, Violation::MustBeProjectFile);
    }
    Ok(())
}

fn check_scan(scan: &Scan) -> Result<(), ConfigError> {
    positive(keys::PARSE_TIMEOUT_MS, scan.parse_timeout_ms)?;
    positive(keys::MAX_SOURCE_MB, scan.max_source_mb)?;
    positive(keys::MAX_SIGNATURE_CHARS, scan.max_signature_chars)?;
    check_tsconfig_depth(scan.max_tsconfig_depth)?;
    positive(keys::MAX_CANDIDATES, scan.max_candidates)?;
    positive(keys::MAX_MEMORY_MB, scan.max_memory_mb)?;
    positive(keys::MAX_LEFT_OUT_LISTED, scan.max_left_out_listed)?;
    positive(keys::MAX_SCOPE_ENTRIES, scan.max_scope_entries)?;
    positive(keys::OVERVIEW_DEPTH, scan.overview_depth)?;
    positive(keys::OVERVIEW_MAX_FOLDERS, scan.overview_max_folders)?;
    if !is_language_choice(&scan.header_language) {
        return fail(keys::HEADER_LANGUAGE, Violation::MustBeLanguageId);
    }
    if scan.excluded_folders.is_empty() {
        return fail(keys::EXCLUDED_FOLDERS, Violation::MustNotBeEmpty);
    }
    let is_bad = |name: &String| name.is_empty() || name.contains(PATH_SEPARATORS);
    if scan.excluded_folders.iter().any(is_bad) {
        return fail(keys::EXCLUDED_FOLDERS, Violation::MustBeFolderName);
    }
    Ok(())
}

/// Whether the text is `auto` or the id of a language: a lower-case letter, then lower-case
/// letters, digits and the characters of [`LANGUAGE_ID_EXTRA_CHARS`].
fn is_language_choice(text: &str) -> bool {
    let mut chars = text.chars();
    chars.next().is_some_and(|first| first.is_ascii_lowercase())
        && chars.all(|c| {
            c.is_ascii_lowercase() || c.is_ascii_digit() || LANGUAGE_ID_EXTRA_CHARS.contains(&c)
        })
}

/// A URL scheme in the form the allow-list needs: a lower-case letter, then lower-case letters,
/// digits, `+`, `-` or `.` (RFC 3986, lower case so that the comparison is plain).
fn is_scheme(text: &str) -> bool {
    let mut chars = text.chars();
    chars.next().is_some_and(|first| first.is_ascii_lowercase())
        && chars.all(|c| {
            c.is_ascii_lowercase() || c.is_ascii_digit() || SCHEME_EXTRA_CHARS.contains(&c)
        })
}

fn check_editor(editor: &Editor) -> Result<(), ConfigError> {
    if editor.allowed_schemes.is_empty() {
        return fail(keys::EDITOR_ALLOWED_SCHEMES, Violation::MustNotBeEmpty);
    }
    if !editor.allowed_schemes.iter().all(|name| is_scheme(name)) {
        return fail(keys::EDITOR_ALLOWED_SCHEMES, Violation::MustBeUrlScheme);
    }
    if editor
        .allowed_schemes
        .iter()
        .any(|name| FORBIDDEN_EDITOR_SCHEMES.contains(&name.as_str()))
    {
        return fail(keys::EDITOR_ALLOWED_SCHEMES, Violation::MustNotRunCode);
    }
    let scheme = editor
        .url_template
        .split_once(URL_SCHEME_SEPARATOR)
        .map(|(scheme, _)| scheme.to_ascii_lowercase());
    let allowed = scheme
        .as_ref()
        .is_some_and(|scheme| editor.allowed_schemes.contains(scheme));
    if !allowed {
        return fail(
            keys::EDITOR_URL_TEMPLATE,
            Violation::MustUseAllowedScheme(keys::EDITOR_ALLOWED_SCHEMES),
        );
    }
    if !editor.url_template.contains(PLACEHOLDER_PATH) {
        return fail(keys::EDITOR_URL_TEMPLATE, Violation::MustContainPath);
    }
    Ok(())
}

fn check_ui(ui: &Ui) -> Result<(), ConfigError> {
    positive(keys::UI_LAUNCH_CODE_SECONDS, ui.launch_code_seconds)?;
    positive(keys::UI_LEVEL2_POLL_SECONDS, ui.level2_poll_seconds)?;
    if ui.level2_poll_max_seconds < ui.level2_poll_seconds {
        return fail(
            keys::UI_LEVEL2_POLL_MAX_SECONDS,
            Violation::MustNotBeBelow(keys::UI_LEVEL2_POLL_SECONDS),
        );
    }
    let is_bad = |name: &str| name.is_empty() || name.contains(PATH_SEPARATORS);
    if is_bad(&ui.default_theme) {
        return fail(keys::UI_DEFAULT_THEME, Violation::MustBeFolderName);
    }
    if ui.dir.is_empty() {
        return fail(keys::UI_DIR, Violation::MustNotBeEmpty);
    }
    if ui
        .approximate_languages
        .iter()
        .any(|id| id.trim().is_empty())
    {
        return fail(keys::UI_APPROXIMATE_LANGUAGES, Violation::MustNotBeEmpty);
    }
    Ok(())
}
