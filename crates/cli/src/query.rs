//! The query commands `symbols`, `usages`, `impact`, `context`, `unused` and `preview-rename`
//! (blueprint 10.2): their
//! definition with clap and the translation of their arguments. They ask the same questions as
//! the MCP tools of the same names, so scripts, CI and agents without MCP get the same answers.

use clap::{Arg, ArgAction, ArgMatches, Command};
use codeskimr_codes::i18n::{
    CLI_ARG_ASSESSMENT, CLI_ARG_BUDGET, CLI_ARG_CHANGE_CAUSE, CLI_ARG_CHANGE_IN_BETWEEN,
    CLI_ARG_CHANGE_KIND, CLI_ARG_CHANGE_MATCH, CLI_ARG_CHANGE_ONLY_OPEN, CLI_ARG_CHANGE_PUBLIC,
    CLI_ARG_COMPARE_BASE, CLI_ARG_COMPARE_METRICS, CLI_ARG_COMPARE_TARGET, CLI_ARG_DEPTH,
    CLI_ARG_DIRECTION, CLI_ARG_EXPLAIN, CLI_ARG_HIDDEN, CLI_ARG_HOLD, CLI_ARG_INCLUDE_TESTS,
    CLI_ARG_KIND_FILTER, CLI_ARG_LANGUAGE_FILTER, CLI_ARG_MARKDOWN, CLI_ARG_METRICS_BETTER,
    CLI_ARG_METRICS_LEVEL, CLI_ARG_METRICS_METRIC, CLI_ARG_METRICS_WORSE, CLI_ARG_MIN_SHARED,
    CLI_ARG_MODULES_DEPTH, CLI_ARG_MODULES_FROM, CLI_ARG_MODULES_TO, CLI_ARG_QUERY_NEW_NAME,
    CLI_ARG_QUERY_TEXT, CLI_ARG_REASON, CLI_ARG_UNUSED_KIND, CLI_CMD_BRIDGES, CLI_CMD_CHANGE,
    CLI_CMD_COMPACT, CLI_CMD_COMPARE, CLI_CMD_CONTEXT, CLI_CMD_COUPLING, CLI_CMD_DB_SIZES,
    CLI_CMD_IMPACT, CLI_CMD_MODULES, CLI_CMD_PREVIEW_RENAME, CLI_CMD_RULES, CLI_CMD_SCANS,
    CLI_CMD_SNAPSHOTS, CLI_CMD_SYMBOLS, CLI_CMD_SYNTAX_ERRORS, CLI_CMD_UNUSED, CLI_CMD_USAGES,
};

use crate::args::{
    BaseArg, BridgesQuery, ChangeFilterArgs, CompactQuery, CompareQuery, ContextQuery,
    CouplingQuery, DbSizesQuery, ImpactQuery, MetricsOptions, MetricsSide, ModulesQuery,
    PatternsQuery, QueryAction, RenameQuery, RulesQuery, ScansQuery, SnapshotsQuery, SymbolsQuery,
    SyntaxErrorsQuery, UnusedQuery, UsagesQuery,
};
use crate::consts::{
    ARG_ASSESSMENT, ARG_BASE, ARG_BETTER, ARG_BUDGET, ARG_CAUSE, ARG_CERTAINTY, ARG_DEPTH,
    ARG_DIRECTION, ARG_EXPLAIN, ARG_HIDDEN, ARG_HOLD, ARG_IN_BETWEEN, ARG_INCLUDE_TESTS, ARG_JSON,
    ARG_KIND, ARG_LANGUAGE, ARG_LEVEL, ARG_MARKDOWN, ARG_MATCH, ARG_METRIC, ARG_METRICS,
    ARG_MIN_SHARED, ARG_MODULE_FROM, ARG_MODULE_TO, ARG_OFFSET, ARG_ONLY_OPEN, ARG_PATTERN,
    ARG_PUBLIC, ARG_QUERY_NEW_NAME, ARG_QUERY_SYMBOL, ARG_QUERY_TEXT, ARG_REASON, ARG_ROWS,
    ARG_SCAN_TARGET, ARG_WORSE, ASSESSMENTS, BUDGETS, CAUSES, COMMAND_BRIDGES, COMMAND_CHANGE,
    COMMAND_COMPACT, COMMAND_COMPARE, COMMAND_COMPARE_SYMBOLS, COMMAND_CONSTANTS, COMMAND_CONTEXT,
    COMMAND_COUPLING, COMMAND_DB_SIZES, COMMAND_DRIFT, COMMAND_EXPLAIN, COMMAND_IMPACT,
    COMMAND_LAYERS, COMMAND_MODULES, COMMAND_PATH, COMMAND_PATTERNS, COMMAND_PREVIEW_RENAME,
    COMMAND_RETENTION, COMMAND_RULES, COMMAND_SCANS, COMMAND_SIMILAR, COMMAND_SNAPSHOTS,
    COMMAND_SYMBOLS, COMMAND_SYNTAX_ERRORS, COMMAND_TESTS, COMMAND_TRACE, COMMAND_UNUSED,
    COMMAND_USAGES, DIRECTIONS, METRIC_LIST_DELIMITER, REASONS, UNUSED_KINDS, VALUE_ASSESSMENT,
    VALUE_BASE, VALUE_BUDGET, VALUE_CAUSE, VALUE_DIRECTION, VALUE_KIND, VALUE_LANGUAGE,
    VALUE_LEVEL, VALUE_METRICS, VALUE_MIN_SHARED, VALUE_MODULE, VALUE_QUERY_NEW_NAME,
    VALUE_QUERY_TEXT, VALUE_REASON, VALUE_ROWS, VALUE_SNAPSHOT,
};
use crate::error::CliError;
use crate::patterns_query::{patterns_command, sort_of};
use crate::query_common::{
    Say, include_tests, limit, offset, project_and_json, project_and_output, symbol, target,
    text_of,
};
use crate::query_find::{constants_command, find_action, similar_command};

fn symbols_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = Command::new(COMMAND_SYMBOLS)
        .about(say(CLI_CMD_SYMBOLS)?)
        .arg(
            Arg::new(ARG_QUERY_TEXT)
                .value_name(VALUE_QUERY_TEXT)
                .help(say(CLI_ARG_QUERY_TEXT)?)
                .required(true),
        )
        .arg(
            Arg::new(ARG_KIND)
                .long(ARG_KIND)
                .value_name(VALUE_KIND)
                .help(say(CLI_ARG_KIND_FILTER)?),
        )
        .arg(limit(say)?)
        .arg(offset(say)?);
    project_and_json(command, say)
}

fn usages_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = Command::new(COMMAND_USAGES)
        .about(say(CLI_CMD_USAGES)?)
        .arg(symbol(say)?)
        .arg(
            Arg::new(ARG_DIRECTION)
                .long(ARG_DIRECTION)
                .value_name(VALUE_DIRECTION)
                .value_parser(DIRECTIONS)
                .help(say(CLI_ARG_DIRECTION)?),
        )
        .arg(
            Arg::new(ARG_DEPTH)
                .long(ARG_DEPTH)
                .value_name(VALUE_ROWS)
                .value_parser(clap::value_parser!(u32))
                .help(say(CLI_ARG_DEPTH)?),
        )
        .arg(include_tests(say)?)
        .arg(limit(say)?)
        .arg(offset(say)?);
    project_and_json(command, say)
}

fn impact_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = Command::new(COMMAND_IMPACT)
        .about(say(CLI_CMD_IMPACT)?)
        .arg(symbol(say)?)
        .arg(limit(say)?)
        .arg(offset(say)?);
    project_and_json(command, say)
}

fn context_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = Command::new(COMMAND_CONTEXT)
        .about(say(CLI_CMD_CONTEXT)?)
        .arg(symbol(say)?)
        .arg(
            Arg::new(ARG_BUDGET)
                .long(ARG_BUDGET)
                .value_name(VALUE_BUDGET)
                .value_parser(BUDGETS)
                .help(say(CLI_ARG_BUDGET)?),
        );
    project_and_json(command, say)
}

fn unused_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = Command::new(COMMAND_UNUSED)
        .about(say(CLI_CMD_UNUSED)?)
        .arg(
            Arg::new(ARG_KIND)
                .long(ARG_KIND)
                .value_name(VALUE_KIND)
                .value_parser(UNUSED_KINDS)
                .help(say(CLI_ARG_UNUSED_KIND)?),
        )
        .arg(
            Arg::new(ARG_LANGUAGE)
                .long(ARG_LANGUAGE)
                .value_name(VALUE_LANGUAGE)
                .help(say(CLI_ARG_LANGUAGE_FILTER)?),
        )
        .arg(
            Arg::new(ARG_ASSESSMENT)
                .long(ARG_ASSESSMENT)
                .value_name(VALUE_ASSESSMENT)
                .value_parser(ASSESSMENTS)
                .help(say(CLI_ARG_ASSESSMENT)?),
        )
        .arg(
            Arg::new(ARG_REASON)
                .long(ARG_REASON)
                .value_name(VALUE_REASON)
                .value_parser(REASONS)
                .help(say(CLI_ARG_REASON)?),
        )
        .arg(include_tests(say)?)
        .arg(limit(say)?)
        .arg(offset(say)?);
    project_and_json(command, say)
}

fn coupling_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = Command::new(COMMAND_COUPLING)
        .about(say(CLI_CMD_COUPLING)?)
        .args([
            count_option(ARG_MIN_SHARED, VALUE_MIN_SHARED, say(CLI_ARG_MIN_SHARED)?),
            Arg::new(ARG_HIDDEN)
                .long(ARG_HIDDEN)
                .action(ArgAction::SetTrue)
                .help(say(CLI_ARG_HIDDEN)?),
            limit(say)?,
            offset(say)?,
        ]);
    project_and_json(command, say)
}

/// An option that takes a whole number.
fn count_option(id: &'static str, value: &'static str, help: String) -> Arg {
    Arg::new(id)
        .long(id)
        .value_name(value)
        .value_parser(clap::value_parser!(u32))
        .help(help)
}

fn rules_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = Command::new(COMMAND_RULES)
        .about(say(CLI_CMD_RULES)?)
        .arg(limit(say)?)
        .arg(offset(say)?)
        .arg(
            Arg::new(ARG_HOLD)
                .long(ARG_HOLD)
                .action(ArgAction::SetTrue)
                .help(say(CLI_ARG_HOLD)?),
        )
        .arg(
            Arg::new(ARG_EXPLAIN)
                .long(ARG_EXPLAIN)
                .action(ArgAction::SetTrue)
                .help(say(CLI_ARG_EXPLAIN)?),
        );
    project_and_json(command, say)
}

fn modules_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = Command::new(COMMAND_MODULES)
        .about(say(CLI_CMD_MODULES)?)
        .arg(
            Arg::new(ARG_DEPTH)
                .long(ARG_DEPTH)
                .value_name(VALUE_ROWS)
                .value_parser(clap::value_parser!(u32))
                .help(say(CLI_ARG_MODULES_DEPTH)?),
        )
        .arg(module_option(ARG_MODULE_FROM, say(CLI_ARG_MODULES_FROM)?).requires(ARG_MODULE_TO))
        .arg(module_option(ARG_MODULE_TO, say(CLI_ARG_MODULES_TO)?).requires(ARG_MODULE_FROM))
        .arg(limit(say)?)
        .arg(offset(say)?);
    project_and_json(command, say)
}

fn module_option(name: &'static str, help: String) -> Arg {
    Arg::new(name)
        .long(name)
        .value_name(VALUE_MODULE)
        .help(help)
}

fn rename_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = Command::new(COMMAND_PREVIEW_RENAME)
        .about(say(CLI_CMD_PREVIEW_RENAME)?)
        .arg(symbol(say)?)
        .arg(
            Arg::new(ARG_QUERY_NEW_NAME)
                .value_name(VALUE_QUERY_NEW_NAME)
                .help(say(CLI_ARG_QUERY_NEW_NAME)?)
                .required(true),
        )
        .arg(limit(say)?)
        .arg(offset(say)?);
    project_and_json(command, say)
}

fn scan_id(name: &'static str, help: String) -> Arg {
    Arg::new(name)
        .long(name)
        .value_name(VALUE_SNAPSHOT)
        .value_parser(clap::value_parser!(u64))
        .help(help)
}

fn base_arg(help: String) -> Arg {
    Arg::new(ARG_BASE)
        .long(ARG_BASE)
        .value_name(VALUE_BASE)
        .value_parser(BaseArg::parse)
        .help(help)
}

fn scans_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = Command::new(COMMAND_SCANS).about(say(CLI_CMD_SCANS)?);
    project_and_output(command, say, false)
}

fn snapshots_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = Command::new(COMMAND_SNAPSHOTS).about(say(CLI_CMD_SNAPSHOTS)?);
    project_and_output(command, say, false)
}

fn syntax_errors_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = Command::new(COMMAND_SYNTAX_ERRORS).about(say(CLI_CMD_SYNTAX_ERRORS)?);
    project_and_output(command, say, false)
}

fn db_sizes_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = Command::new(COMMAND_DB_SIZES).about(say(CLI_CMD_DB_SIZES)?);
    project_and_output(command, say, false)
}

fn compact_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = Command::new(COMMAND_COMPACT).about(say(CLI_CMD_COMPACT)?);
    project_and_output(command, say, false)
}

fn bridges_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = Command::new(COMMAND_BRIDGES).about(say(CLI_CMD_BRIDGES)?);
    project_and_output(command, say, false)
}

fn two_scans(command: Command, say: Say<'_>) -> Result<Command, CliError> {
    Ok(command
        .arg(base_arg(say(CLI_ARG_COMPARE_BASE)?))
        .arg(scan_id(ARG_SCAN_TARGET, say(CLI_ARG_COMPARE_TARGET)?).action(ArgAction::Append)))
}

/// The options of `compare --metrics`; all but the flag itself need it.
fn metrics_options(command: Command, say: Say<'_>) -> Result<Command, CliError> {
    let flag = |name: &'static str, help: &str| {
        Arg::new(name)
            .long(name)
            .action(ArgAction::SetTrue)
            .help(help.to_owned())
    };
    let needs_metrics = |arg: Arg| arg.requires(ARG_METRICS);
    Ok(command
        .arg(flag(ARG_METRICS, &say(CLI_ARG_COMPARE_METRICS)?))
        .arg(
            needs_metrics(flag(ARG_WORSE, &say(CLI_ARG_METRICS_WORSE)?)).conflicts_with(ARG_BETTER),
        )
        .arg(needs_metrics(flag(
            ARG_BETTER,
            &say(CLI_ARG_METRICS_BETTER)?,
        )))
        .arg(needs_metrics(
            Arg::new(ARG_METRIC)
                .long(ARG_METRIC)
                .value_name(VALUE_METRICS)
                .action(ArgAction::Append)
                .value_delimiter(METRIC_LIST_DELIMITER)
                .help(say(CLI_ARG_METRICS_METRIC)?),
        ))
        .arg(needs_metrics(
            Arg::new(ARG_LEVEL)
                .long(ARG_LEVEL)
                .value_name(VALUE_LEVEL)
                .help(say(CLI_ARG_METRICS_LEVEL)?),
        ))
        .arg(needs_metrics(flag(
            ARG_INCLUDE_TESTS,
            &say(CLI_ARG_INCLUDE_TESTS)?,
        )))
        .arg(needs_metrics(flag(ARG_MARKDOWN, &say(CLI_ARG_MARKDOWN)?)).conflicts_with(ARG_JSON)))
}

/// The filter of `compare` and `change`: which symbols of the difference to list (#826).
fn filter_options(command: Command, say: Say<'_>) -> Result<Command, CliError> {
    let toggle = |name: &'static str, help: String| {
        Arg::new(name)
            .long(name)
            .action(ArgAction::SetTrue)
            .help(help)
    };
    Ok(command
        .arg(
            Arg::new(ARG_MATCH)
                .long(ARG_MATCH)
                .value_name(VALUE_QUERY_TEXT)
                .help(say(CLI_ARG_CHANGE_MATCH)?),
        )
        .arg(
            Arg::new(ARG_CAUSE)
                .long(ARG_CAUSE)
                .value_name(VALUE_CAUSE)
                .value_parser(CAUSES)
                .help(say(CLI_ARG_CHANGE_CAUSE)?),
        )
        .arg(
            Arg::new(ARG_KIND)
                .long(ARG_KIND)
                .value_name(VALUE_KIND)
                .help(say(CLI_ARG_CHANGE_KIND)?),
        )
        .arg(toggle(ARG_PUBLIC, say(CLI_ARG_CHANGE_PUBLIC)?))
        .arg(toggle(ARG_ONLY_OPEN, say(CLI_ARG_CHANGE_ONLY_OPEN)?))
        .arg(toggle(ARG_IN_BETWEEN, say(CLI_ARG_CHANGE_IN_BETWEEN)?)))
}

fn compare_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = two_scans(
        Command::new(COMMAND_COMPARE).about(say(CLI_CMD_COMPARE)?),
        say,
    )?;
    let command = filter_options(command, say)?;
    metrics_options(project_and_output(command, say, false)?, say)
}

fn change_command(say: Say<'_>) -> Result<Command, CliError> {
    let command = two_scans(
        Command::new(COMMAND_CHANGE).about(say(CLI_CMD_CHANGE)?),
        say,
    )?;
    project_and_output(filter_options(command, say)?, say, true)
}

/// The query commands.
///
/// # Errors
/// `I18N-201` if a help text is missing.
pub fn commands(say: Say<'_>) -> Result<Vec<Command>, CliError> {
    Ok(vec![
        symbols_command(say)?,
        usages_command(say)?,
        crate::path_text::path_command(say)?,
        impact_command(say)?,
        context_command(say)?,
        unused_command(say)?,
        crate::tests_query::tests_command(say)?,
        rules_command(say)?,
        rename_command(say)?,
        modules_command(say)?,
        crate::layers_suggest::layers_command(say)?,
        constants_command(say)?,
        similar_command(say)?,
        patterns_command(say)?,
        coupling_command(say)?,
        scans_command(say)?,
        snapshots_command(say)?,
        crate::drift::drift_command(say)?,
        syntax_errors_command(say)?,
        db_sizes_command(say)?,
        compact_command(say)?,
        crate::retention::retention_command(say)?,
        bridges_command(say)?,
        compare_command(say)?,
        change_command(say)?,
        crate::symbol_compare::compare_symbols_command(say)?,
        crate::symbol_explain::explain_command(say)?,
        crate::trace_text::trace_command(say)?,
    ])
}

/// Whether `name` is one of the query commands.
pub fn is_query(name: &str) -> bool {
    [
        COMMAND_SYMBOLS,
        COMMAND_USAGES,
        COMMAND_PATH,
        COMMAND_IMPACT,
        COMMAND_CONTEXT,
        COMMAND_UNUSED,
        COMMAND_TESTS,
        COMMAND_RULES,
        COMMAND_PREVIEW_RENAME,
        COMMAND_MODULES,
        COMMAND_LAYERS,
        COMMAND_CONSTANTS,
        COMMAND_SIMILAR,
        COMMAND_PATTERNS,
        COMMAND_COUPLING,
        COMMAND_SCANS,
        COMMAND_SNAPSHOTS,
        COMMAND_DRIFT,
        COMMAND_SYNTAX_ERRORS,
        COMMAND_DB_SIZES,
        COMMAND_COMPACT,
        COMMAND_RETENTION,
        COMMAND_BRIDGES,
        COMMAND_COMPARE,
        COMMAND_CHANGE,
        COMMAND_COMPARE_SYMBOLS,
        COMMAND_EXPLAIN,
        COMMAND_TRACE,
    ]
    .contains(&name)
}

fn unused_action(matches: &ArgMatches) -> QueryAction {
    QueryAction::Unused(UnusedQuery {
        kind: matches.get_one::<String>(ARG_KIND).cloned(),
        language: matches.get_one::<String>(ARG_LANGUAGE).cloned(),
        assessment: matches.get_one::<String>(ARG_ASSESSMENT).cloned(),
        reason: matches.get_one::<String>(ARG_REASON).cloned(),
        include_tests: matches.get_flag(ARG_INCLUDE_TESTS),
        limit: matches.get_one::<u32>(ARG_ROWS).copied(),
        offset: matches.get_one::<u32>(ARG_OFFSET).copied(),
        target: target(matches),
    })
}

fn modules_action(matches: &ArgMatches) -> QueryAction {
    QueryAction::Modules(ModulesQuery {
        depth: matches.get_one::<u32>(ARG_DEPTH).copied(),
        limit: matches.get_one::<u32>(ARG_ROWS).copied(),
        offset: matches.get_one::<u32>(ARG_OFFSET).copied(),
        from: matches.get_one::<String>(ARG_MODULE_FROM).cloned(),
        to: matches.get_one::<String>(ARG_MODULE_TO).cloned(),
        target: target(matches),
    })
}

/// The `--limit` and `--offset` of a list command.
fn page(matches: &ArgMatches) -> (Option<u32>, Option<u32>) {
    (
        matches.get_one::<u32>(ARG_ROWS).copied(),
        matches.get_one::<u32>(ARG_OFFSET).copied(),
    )
}

fn rename_action(matches: &ArgMatches) -> QueryAction {
    QueryAction::Rename(RenameQuery {
        symbol: text_of(matches, ARG_QUERY_SYMBOL),
        new_name: text_of(matches, ARG_QUERY_NEW_NAME),
        limit: page(matches).0,
        offset: page(matches).1,
        target: target(matches),
    })
}

/// The flag `name` of a command that may not have it.
fn flag(matches: &ArgMatches, name: &str) -> bool {
    matches.try_get_one::<bool>(name).ok().flatten().copied() == Some(true)
}

/// The options of `compare --metrics`, `None` without the flag.
fn metrics_query(matches: &ArgMatches) -> Option<MetricsOptions> {
    if !flag(matches, ARG_METRICS) {
        return None;
    }
    let side = match (flag(matches, ARG_WORSE), flag(matches, ARG_BETTER)) {
        (true, _) => MetricsSide::Worse,
        (_, true) => MetricsSide::Better,
        _ => MetricsSide::Both,
    };
    Some(MetricsOptions {
        side,
        only: matches
            .get_many::<String>(ARG_METRIC)
            .map(|values| values.cloned().collect())
            .unwrap_or_default(),
        level: matches.get_one::<String>(ARG_LEVEL).cloned(),
        include_tests: flag(matches, ARG_INCLUDE_TESTS),
    })
}

/// The filter of `compare` and `change`.
fn filter_query(matches: &ArgMatches) -> ChangeFilterArgs {
    let text = |name: &str| matches.get_one::<String>(name).cloned();
    ChangeFilterArgs {
        name: text(ARG_MATCH),
        cause: text(ARG_CAUSE),
        kind: text(ARG_KIND),
        public_only: flag(matches, ARG_PUBLIC),
        only_open: flag(matches, ARG_ONLY_OPEN),
        in_between: flag(matches, ARG_IN_BETWEEN),
    }
}

/// The snapshots named with `--target`, in the order of the command line (ADR 0278).
fn newer_scans(matches: &ArgMatches) -> Vec<u64> {
    matches
        .get_many::<u64>(ARG_SCAN_TARGET)
        .map(|values| values.copied().collect())
        .unwrap_or_default()
}

fn compare_query(matches: &ArgMatches) -> CompareQuery {
    CompareQuery {
        filter: filter_query(matches),
        metrics: metrics_query(matches),
        base: matches.get_one::<BaseArg>(ARG_BASE).cloned(),
        newer: newer_scans(matches).first().copied(),
        more_newer: newer_scans(matches).into_iter().skip(1).collect(),
        markdown: matches
            .try_get_one::<bool>(ARG_MARKDOWN)
            .ok()
            .flatten()
            .copied()
            == Some(true),
        target: target(matches),
    }
}

/// The request of `scans`, `syntax-errors` or `db-sizes`, which take nothing but the project and
/// the output.
fn project_only_action(name: &str, matches: &ArgMatches) -> QueryAction {
    let target = target(matches);
    match name {
        COMMAND_SCANS => QueryAction::Scans(ScansQuery { target }),
        COMMAND_SNAPSHOTS => QueryAction::Snapshots(SnapshotsQuery { target }),
        COMMAND_DB_SIZES => QueryAction::DbSizes(DbSizesQuery { target }),
        COMMAND_COMPACT => QueryAction::Compact(CompactQuery { target }),
        COMMAND_BRIDGES => QueryAction::Bridges(BridgesQuery { target }),
        _ => QueryAction::SyntaxErrors(SyntaxErrorsQuery { target }),
    }
}

fn impact_action(matches: &ArgMatches) -> QueryAction {
    QueryAction::Impact(ImpactQuery {
        symbol: text_of(matches, ARG_QUERY_SYMBOL),
        limit: page(matches).0,
        offset: page(matches).1,
        target: target(matches),
    })
}

/// `layers`, whose one command `suggest` clap makes sure of.
fn layers_action(matches: &ArgMatches) -> QueryAction {
    crate::layers_suggest::layers_action(matches)
        .map_or_else(|| modules_action(matches), QueryAction::LayersSuggest)
}

fn rules_action(matches: &ArgMatches) -> QueryAction {
    QueryAction::Rules(RulesQuery {
        limit: matches.get_one::<u32>(ARG_ROWS).copied(),
        offset: matches.get_one::<u32>(ARG_OFFSET).copied(),
        hold: matches.get_flag(ARG_HOLD),
        explain: matches.get_flag(ARG_EXPLAIN),
        target: target(matches),
    })
}

fn coupling_action(matches: &ArgMatches) -> QueryAction {
    QueryAction::Coupling(CouplingQuery {
        min_shared: matches.get_one::<u32>(ARG_MIN_SHARED).copied(),
        hidden: matches.get_flag(ARG_HIDDEN),
        limit: matches.get_one::<u32>(ARG_ROWS).copied(),
        offset: matches.get_one::<u32>(ARG_OFFSET).copied(),
        target: target(matches),
    })
}

fn patterns_action(matches: &ArgMatches) -> QueryAction {
    let (sort, descending) = sort_of(matches);
    QueryAction::Patterns(PatternsQuery {
        pattern: matches.get_one::<String>(ARG_PATTERN).cloned(),
        certainty: matches.get_one::<String>(ARG_CERTAINTY).cloned(),
        sort,
        descending,
        limit: matches.get_one::<u32>(ARG_ROWS).copied(),
        offset: matches.get_one::<u32>(ARG_OFFSET).copied(),
        target: target(matches),
    })
}

/// The request of `compare`, `change` or `compare-symbols`.
fn compare_action(name: &str, matches: &ArgMatches) -> QueryAction {
    match name {
        COMMAND_COMPARE => QueryAction::Compare(compare_query(matches)),
        COMMAND_CHANGE => QueryAction::Change(compare_query(matches)),
        _ => QueryAction::CompareSymbols(crate::symbol_compare::compare_symbols_action(matches)),
    }
}

/// The most rows a query may return, if the user set a cap.
fn row_limit(matches: &ArgMatches) -> Option<u32> {
    matches.get_one::<u32>(ARG_ROWS).copied()
}

/// The query of `symbols`.
fn symbols_action(matches: &ArgMatches) -> QueryAction {
    QueryAction::Symbols(SymbolsQuery {
        query: text_of(matches, ARG_QUERY_TEXT),
        kind: matches.get_one::<String>(ARG_KIND).cloned(),
        limit: row_limit(matches),
        offset: matches.get_one::<u32>(ARG_OFFSET).copied(),
        target: target(matches),
    })
}

/// The query of `usages`.
fn usages_action(matches: &ArgMatches) -> QueryAction {
    QueryAction::Usages(UsagesQuery {
        symbol: text_of(matches, ARG_QUERY_SYMBOL),
        direction: matches.get_one::<String>(ARG_DIRECTION).cloned(),
        depth: matches.get_one::<u32>(ARG_DEPTH).copied(),
        include_tests: matches.get_flag(ARG_INCLUDE_TESTS),
        limit: row_limit(matches),
        offset: matches.get_one::<u32>(ARG_OFFSET).copied(),
        target: target(matches),
    })
}

/// The request of the query command `name`; `name` is one for which [`is_query`] is true.
pub fn action(name: &str, matches: &ArgMatches) -> QueryAction {
    match name {
        COMMAND_SYMBOLS => symbols_action(matches),
        COMMAND_USAGES => usages_action(matches),
        COMMAND_PATH => QueryAction::Path(crate::path_text::path_query(matches)),
        COMMAND_EXPLAIN => QueryAction::Explain(crate::symbol_explain::explain_query(matches)),
        COMMAND_TRACE => QueryAction::Trace(crate::trace_text::trace_query(matches)),
        COMMAND_DRIFT => QueryAction::Drift(crate::drift::drift_query(matches)),
        COMMAND_IMPACT => impact_action(matches),
        COMMAND_UNUSED => unused_action(matches),
        COMMAND_TESTS => QueryAction::Tests(crate::tests_query::tests_action(matches)),
        COMMAND_PATTERNS => patterns_action(matches),
        COMMAND_COUPLING => coupling_action(matches),
        COMMAND_RULES => rules_action(matches),
        COMMAND_PREVIEW_RENAME => rename_action(matches),
        COMMAND_MODULES => modules_action(matches),
        COMMAND_LAYERS => layers_action(matches),
        COMMAND_CONSTANTS | COMMAND_SIMILAR => find_action(name, matches),
        COMMAND_SCANS
        | COMMAND_SNAPSHOTS
        | COMMAND_SYNTAX_ERRORS
        | COMMAND_DB_SIZES
        | COMMAND_COMPACT
        | COMMAND_BRIDGES => project_only_action(name, matches),
        COMMAND_RETENTION => QueryAction::Retention(crate::retention::retention_action(matches)),
        COMMAND_COMPARE | COMMAND_CHANGE | COMMAND_COMPARE_SYMBOLS => compare_action(name, matches),
        _ => QueryAction::Context(ContextQuery {
            symbol: text_of(matches, ARG_QUERY_SYMBOL),
            budget: matches.get_one::<String>(ARG_BUDGET).cloned(),
            target: target(matches),
        }),
    }
}
