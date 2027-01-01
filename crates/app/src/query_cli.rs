//! `codeskimr symbols`, `usages`, `impact`, `context`, `unused` and `preview-rename`: the
//! questions of the MCP tools
//! of the same names, asked from the command line; and `scans`, `compare` and `change`, which ask
//! the history and the comparison of scans (ADR 0097). The tools answer; this module adds what a
//! script needs around the answer: the version of the format, whether the scan is out of date,
//! and a failure as JSON with its registered code.

use std::path::Path;
use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::compare::{
    BaseKind, ComparisonAnswer, ComparisonRequest, FilterWanted, MetricsAnswer, MetricsWanted,
    ScanListAnswer, change_filter, metrics_request, resolve_base, snapshot_list,
};
use codeskimr_application::drift::{DriftReport, DriftRequest, Grouping, drift_report};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{Clock, CodeIndex, FileDiscovery, ProjectRepository};
use codeskimr_cli::{
    BaseArg, CompareQuery, CompareSymbolsQuery, ConstantsQuery, ContextQuery, CouplingQuery,
    DriftQuery, ExplainQuery, ImpactQuery, LayersSuggestQuery, MetricsOptions, ModulesQuery,
    PathQuery, PatternsQuery, QueryAction, QueryKind, RenameQuery, RetentionQuery, RulesQuery,
    SideArg, SimilarQuery, SymbolsQuery, TestsQuery, UnusedQuery, UsagesQuery, change_markdown,
    metrics_markdown, query_code_report, query_error_json, query_json, query_text,
};
use codeskimr_codes::i18n::COMPARE_DIRECT_ONLY_NOTE;
use codeskimr_codes::{Coded, ErrorCode, ErrorDetail};
use codeskimr_domain::{Permission, Principal, ProjectId, SnapshotId};
use codeskimr_i18n::{I18nError, Messages};
use codeskimr_mcp::{
    ConstantsArgs, ContextArgs, CouplingArgs, DependenciesArgs, ImpactArgs, LEVEL_MODULE, McpError,
    PathArgs, PatternsArgs, RenameArgs, RulesArgs, SearchArgs, SimilarArgs, TestsArgs, Tools,
    UnusedArgs, UsagesArgs,
};
use codeskimr_storage::SqliteStore;
use serde_json::Value;

use crate::annotations_cli::Surroundings;
use crate::bridge_links::StoredBridges;
use crate::clock::SystemClock;
use crate::compact_console::compact_in_console;
use crate::consts::{ARG_SIMILAR_FILE, NEW_VIOLATIONS, QUERY_CLI_CLIENT};
use crate::freshness::changed_in_folder;
use crate::mcp::project_tools;
use crate::project_roots::ProjectRoots;
use crate::running::RunningScans;
use crate::scan_lock::FileScanLocks;
use crate::ui_commands::{
    CompareSymbolsInput, ConsoleSuggest, ExplainInput, ExplainMode, RetentionLimits,
    RetentionPorts, SideInput, bridges_answer, compare_in_console, console_retention,
    database_sizes_answer, explain_in_console, hold, suggest_in_console, syntax_errors_answer,
};
use crate::wiring::{build_analysis, open_store};
use crate::{config_files, export, principal, scan_compare};

/// Why a query did not give an answer: the error as the MCP tools report it, which has the
/// registered code and the parameters that explain it.
#[derive(Debug)]
pub struct QueryFailure(pub McpError);

impl QueryFailure {
    /// The registered code.
    pub fn code(&self) -> ErrorCode {
        self.0.code()
    }

    /// The details that the failing port gave (ADR 0296), none for an error of a tool itself.
    pub fn details(&self) -> Vec<ErrorDetail> {
        match &self.0 {
            McpError::Port(error) => error.details(),
            _ => Vec::new(),
        }
    }

    /// The failure as the JSON of the commands (`schema` and `error`).
    pub fn json(&self) -> String {
        let report = serde_json::to_value(self.0.report())
            .unwrap_or_else(|_| query_code_report(self.code().id()));
        query_error_json(&report)
    }
}

impl From<CodedError> for QueryFailure {
    fn from(error: CodedError) -> Self {
        Self(McpError::from(error))
    }
}

impl From<McpError> for QueryFailure {
    fn from(error: McpError) -> Self {
        Self(error)
    }
}

/// What the commands ask over: the tools of the project and the store they read.
struct Session {
    tools: Tools,
    store: Arc<SqliteStore>,
    project: u64,
    config: codeskimr_application::config::Config,
    roots: ProjectRoots,
}

fn open(
    action: &QueryAction,
    around: &Surroundings<'_>,
    current_dir: &Path,
) -> Result<Session, QueryFailure> {
    let project = action.target().project.as_deref();
    let folder = project.is_none().then_some(current_dir);
    let config = config_files::load(around.locations, around.global, folder)?;
    // Nothing was ever scanned if there is no database; opening the store would create it.
    if !around.locations.database().exists() {
        return Err(CodedError::new(ErrorCode::ProjectNotFound).into());
    }
    let store = open_store(around.locations, &config)?;
    let named = project.map_or_else(|| current_dir.to_string_lossy().into_owned(), str::to_owned);
    let project = export::resolve(&named, &store)?;
    let messages = Arc::new(Messages::load().map_err(CodedError::caused_by)?);
    let id = ProjectId::new(project);
    let tools = project_tools(
        Arc::clone(&store),
        &config,
        (around.locations, &messages),
        id,
    )?;
    let roots = ProjectRoots::new(around.locations).with_groups(store.clone());
    Ok(Session {
        tools,
        store,
        project,
        config,
        roots,
    })
}

/// The answer of `drift`, in the shape of `stats.drift`.
fn drift_answer(
    session: &Session,
    project: ProjectId,
    query: &DriftQuery,
) -> Result<DriftReport, CodedError> {
    let grouping = query
        .grouping
        .as_deref()
        .and_then(Grouping::from_label)
        .unwrap_or_default();
    let request = DriftRequest {
        window_days: query.window_days,
        grouping,
        now: SystemClock.now().0,
    };
    drift_report(session.store.as_ref(), project, &request)
}

/// Shrinks the file of the project for `codeskimr compact`.
fn compact_answer_of(
    session: &Session,
    around: &Surroundings<'_>,
    project: ProjectId,
) -> Result<Value, QueryFailure> {
    // The console has no list of running scans of its own; the job register tells it about the
    // scans of other processes (ADR 0120), the scan lock about the scans that write right now.
    let running = RunningScans::default();
    running.read_register_on_start(session.store.clone());
    let locks = FileScanLocks::new(around.locations);
    as_json(&compact_in_console(
        &session.store,
        (&running, &locks),
        project,
    )?)
}

/// The answer of `scans`, `compare` and `change`, in the shape of `scans.list`, `scans.compare` and
/// `scans.impact`; the note about what the comparison does not see is in the language of the user.
fn ask_scans(
    session: &Session,
    around: &Surroundings<'_>,
    action: &QueryAction,
) -> Result<Value, QueryFailure> {
    let project = ProjectId::new(session.project);
    match action {
        QueryAction::Scans(_) => {
            let history = session.store.scan_history(project)?;
            let ports = retention_ports(session);
            as_json(&ScanListAnswer::new(&history, ports.recent_of(project)?))
        }
        QueryAction::Snapshots(_) => as_json(&snapshot_list(session.store.as_ref(), project)?),
        QueryAction::Drift(query) => as_json(&drift_answer(session, project, query)?),
        QueryAction::SyntaxErrors(_) => as_json(&syntax_errors_answer(
            session.store.as_ref(),
            project,
            &session.config.conventions.test_folders,
        )?),
        QueryAction::DbSizes(_) => {
            as_json(&database_sizes_answer(session.store.as_ref(), project)?)
        }
        QueryAction::Compact(_) => compact_answer_of(session, around, project),
        QueryAction::Retention(query) => retention_answer(session, project, query),
        QueryAction::LayersSuggest(query) => layers_answer(session, project, query),
        QueryAction::Bridges(_) => {
            let store = session.store.as_ref();
            let bridges = StoredBridges::over_projects(
                &session.store,
                session.roots.clone(),
                &session.config,
            );
            as_json(&bridges_answer((store, store, &bridges), project)?)
        }
        QueryAction::Compare(query) => compare_answer(session, around, (project, query), false),
        QueryAction::Change(query) => compare_answer(session, around, (project, query), true),
        _ => Err(CodedError::new(ErrorCode::UnexpectedInternalError).into()),
    }
}

/// The answer of `layers suggest` (ADR 0145).
fn layers_answer(
    session: &Session,
    project: ProjectId,
    query: &LayersSuggestQuery,
) -> Result<Value, QueryFailure> {
    let ask = ConsoleSuggest {
        max_layers: query.max_layers,
        write: query.write,
        confirmed: query.confirmed,
    };
    let given = (
        &principal::resolve(),
        project,
        session.config.graph.suggest_max_layers,
    );
    as_json(&suggest_in_console(
        session.store.as_ref(),
        &session.roots,
        given,
        ask,
    )?)
}

/// The answer of `retention`: the number of the project, changed if the request says so.
fn retention_answer(
    session: &Session,
    project: ProjectId,
    query: &RetentionQuery,
) -> Result<Value, QueryFailure> {
    as_json(&console_retention(
        &retention_ports(session),
        project,
        query,
    )?)
}

/// What the scan list and `retention` read and write.
fn retention_ports(session: &Session) -> RetentionPorts {
    RetentionPorts {
        projects: session.store.clone(),
        store: session.store.clone(),
        limits: RetentionLimits::of(&session.config),
    }
}

fn compare_answer(
    session: &Session,
    around: &Surroundings<'_>,
    (project, query): (ProjectId, &CompareQuery),
    with_impact: bool,
) -> Result<Value, QueryFailure> {
    if let Some(options) = &query.metrics {
        return metrics_answer(session, (project, query, options));
    }
    let comparison = scan_compare::comparer(&session.store, &session.config, session.roots.clone())
        .compare(&ComparisonRequest {
            project,
            base: base_snapshot(session, project, query.base.as_ref())?,
            target: query.newer.map(SnapshotId::new),
            more_targets: query
                .more_newer
                .iter()
                .copied()
                .map(SnapshotId::new)
                .collect(),
            only_in_between: query.filter.in_between,
            only_from: None,
            with_impact,
            filter: change_filter(FilterWanted {
                name: query.filter.name.as_deref(),
                cause: query.filter.cause.as_deref(),
                kind: query.filter.kind.as_deref(),
                public_only: query.filter.public_only,
                only_open: query.filter.only_open,
            })?,
            window: None,
            sort: None,
        })?;
    let note = around
        .messages
        .format(around.language, COMPARE_DIRECT_ONLY_NOTE, None)
        .map_err(|error| QueryFailure::from(CodedError::caused_by(error)))?;
    as_json(&ComparisonAnswer::new(&comparison, Some(note)))
}

/// The snapshot a `--base` names: a snapshot id as it is, a tag, commit or branch through the scan
/// log (ADR 0263).
fn base_snapshot(
    session: &Session,
    project: ProjectId,
    base: Option<&BaseArg>,
) -> Result<Option<SnapshotId>, CodedError> {
    let named = match base {
        None => return Ok(None),
        Some(BaseArg::Snapshot(id)) => return Ok(Some(SnapshotId::new(*id))),
        Some(BaseArg::Tag(name)) => (BaseKind::Tag, name),
        Some(BaseArg::Commit(name)) => (BaseKind::Commit, name),
        Some(BaseArg::Branch(name)) => (BaseKind::Branch, name),
        Some(BaseArg::Release(name)) => (BaseKind::Release, name),
    };
    let found = resolve_base(&*session.store, project, (named.0, named.1))?;
    Ok(Some(SnapshotId::new(found.snapshot)))
}

/// `compare --metrics`: the objects that got worse and those that got better (ADR 0114).
fn metrics_answer(
    session: &Session,
    (project, query, options): (ProjectId, &CompareQuery, &MetricsOptions),
) -> Result<Value, QueryFailure> {
    let more_targets: Vec<SnapshotId> = query
        .more_newer
        .iter()
        .copied()
        .map(SnapshotId::new)
        .collect();
    let request = metrics_request(
        project,
        (
            base_snapshot(session, project, query.base.as_ref())?,
            query.newer.map(SnapshotId::new),
        ),
        MetricsWanted {
            level: options.level.as_deref(),
            only: &options.only,
            include_tests: options.include_tests,
            more_targets: &more_targets,
            ..MetricsWanted::default()
        },
    )?;
    let found = scan_compare::comparer(&session.store, &session.config, session.roots.clone())
        .compare_metrics(&request)?;
    as_json(&MetricsAnswer::new(&found))
}

/// An answer as JSON; serialising these plain types does not fail.
fn as_json<T: serde::Serialize>(answer: &T) -> Result<Value, QueryFailure> {
    serde_json::to_value(answer)
        .map_err(|_| CodedError::new(ErrorCode::UnexpectedInternalError).into())
}

/// A side of `compare-symbols` as the command takes it.
fn side_input(side: &SideArg) -> SideInput {
    match side {
        SideArg::Symbol(symbol) => SideInput::Symbol { symbol: *symbol },
        SideArg::Name(name) => SideInput::Name { name: name.clone() },
        SideArg::Place {
            path,
            first_line,
            last_line,
        } => SideInput::Place {
            path: path.clone(),
            first_line: *first_line,
            last_line: *last_line,
        },
    }
}

/// The answer of `compare-symbols`: the one of the command `symbols.compare` (ADR 0154).
fn compare_symbols_answer(
    session: &Session,
    around: &Surroundings<'_>,
    query: &CompareSymbolsQuery,
) -> Result<Value, QueryFailure> {
    let input = CompareSymbolsInput {
        project: session.project,
        left: side_input(&query.left),
        right: side_input(&query.right),
        ignore_whitespace: query.ignore_whitespace,
    };
    let given = (&session.store, &session.config, around.locations);
    as_json(&compare_in_console(given, principal::resolve(), &input)?)
}

/// The answer of `explain`: the one of the command `symbols.explain` (ADR 0158).
fn explain_answer(
    session: &Session,
    around: &Surroundings<'_>,
    query: &ExplainQuery,
) -> Result<Value, QueryFailure> {
    let (symbol, name) = match query.symbol.parse::<u64>() {
        Ok(id) => (Some(id), None),
        Err(_) => (None, Some(query.symbol.clone())),
    };
    let input = ExplainInput {
        project: session.project,
        symbol,
        name,
        mode: ExplainMode::from_label(&query.mode)
            .ok_or_else(|| CodedError::new(ErrorCode::ToolArgumentsInvalid))?,
    };
    let given = (&session.store, &session.config, around.locations);
    as_json(&explain_in_console(given, principal::resolve(), &input)?)
}

/// Asks the tool of the command.
fn ask(tools: &Tools, principal: Principal, action: &QueryAction) -> Result<Value, McpError> {
    match action {
        QueryAction::Scans(_)
        | QueryAction::Snapshots(_)
        | QueryAction::Drift(_)
        | QueryAction::SyntaxErrors(_)
        | QueryAction::DbSizes(_)
        | QueryAction::Compact(_)
        | QueryAction::LayersSuggest(_)
        | QueryAction::Retention(_)
        | QueryAction::Bridges(_)
        | QueryAction::Compare(_)
        | QueryAction::Change(_)
        | QueryAction::CompareSymbols(_)
        | QueryAction::Explain(_)
        | QueryAction::Trace(_) => Err(McpError::from(CodedError::new(
            ErrorCode::UnexpectedInternalError,
        ))),
        QueryAction::Symbols(query) => tools.search_symbols(&principal, &search_args(query)),
        QueryAction::Usages(query) => tools.find_usages(&principal, &usages_args(query)),
        QueryAction::Path(query) => tools.find_path(&principal, &path_args(query)),
        QueryAction::Impact(query) => tools.impact_of_change(&principal, &impact_args(query)),
        QueryAction::Context(query) => {
            tools.get_context(&principal, &context_args(query), QUERY_CLI_CLIENT)
        }
        QueryAction::Unused(query) => tools.find_unused(&principal, &unused_args(query)),
        QueryAction::Tests(query) => tools.find_tests(&principal, &tests_args(query)),
        QueryAction::Patterns(query) => tools.find_patterns(&principal, &patterns_args(query)),
        QueryAction::Coupling(query) => {
            tools.find_change_coupling(&principal, &coupling_args(query))
        }
        QueryAction::Rules(query) => tools.check_rules(&principal, &rules_args(query)),
        QueryAction::Rename(query) => tools.preview_rename(&principal, &rename_args(query)),
        QueryAction::Modules(query) => tools.get_dependencies(&principal, &modules_args(query)),
        QueryAction::Constants(query) => tools.find_constants(&principal, &constants_args(query)),
        QueryAction::Similar(query) => tools.find_similar_code(&principal, &similar_args(query)?),
    }
}

fn constants_args(query: &ConstantsQuery) -> ConstantsArgs {
    ConstantsArgs {
        query: query.query.clone(),
        project: None,
        limit: query.limit,
        offset: query.offset,
    }
}

/// The question of `similar`: the code of the file is read here, the tool only gets the text.
/// A file that cannot be read is an invalid argument.
fn similar_args(query: &SimilarQuery) -> Result<SimilarArgs, McpError> {
    let snippet = query
        .file
        .as_deref()
        .map(|file| {
            std::fs::read_to_string(file)
                .map_err(|_| McpError::ArgumentsInvalid(ARG_SIMILAR_FILE.to_owned()))
        })
        .transpose()?;
    Ok(SimilarArgs {
        symbol: query.symbol.clone(),
        snippet,
        language: query.language.clone(),
        min_similarity_percent: query.min_similarity,
        project: None,
        limit: query.limit,
        offset: query.offset,
    })
}

fn rename_args(query: &RenameQuery) -> RenameArgs {
    RenameArgs {
        symbol: query.symbol.clone(),
        new_name: query.new_name.clone(),
        project: None,
        limit: query.limit,
        offset: query.offset,
    }
}

/// The question of `modules`: the module level of `get_dependencies`.
fn modules_args(query: &ModulesQuery) -> DependenciesArgs {
    DependenciesArgs {
        symbol: None,
        layer: None,
        level: Some(LEVEL_MODULE.to_owned()),
        depth: query.depth,
        from_module: query.from.clone(),
        to_module: query.to.clone(),
        direction: None,
        include_tests: None,
        project: None,
        limit: query.limit,
        offset: query.offset,
    }
}

fn rules_args(query: &RulesQuery) -> RulesArgs {
    RulesArgs {
        project: None,
        limit: query.limit,
        offset: query.offset,
    }
}

fn coupling_args(query: &CouplingQuery) -> CouplingArgs {
    CouplingArgs {
        project: None,
        window: None,
        min_shared: query.min_shared,
        only_hidden: Some(query.hidden),
        limit: query.limit,
        offset: query.offset,
    }
}

fn patterns_args(query: &PatternsQuery) -> PatternsArgs {
    PatternsArgs {
        project: None,
        pattern: query.pattern.clone(),
        certainty: query.certainty.clone(),
        sort: query.sort.clone(),
        descending: Some(query.descending),
        limit: query.limit,
        offset: query.offset,
    }
}

fn tests_args(query: &TestsQuery) -> TestsArgs {
    TestsArgs {
        symbol: query.symbol.clone(),
        filter: query.filter.clone(),
        visibility: query.visibility.clone(),
        language: query.language.clone(),
        only_checked: Some(query.only_checked),
        sort: query.sort.clone(),
        descending: Some(query.descending),
        project: None,
        limit: query.limit,
        offset: query.offset,
    }
}

fn unused_args(query: &UnusedQuery) -> UnusedArgs {
    UnusedArgs {
        kind: query.kind.clone(),
        language: query.language.clone(),
        assessment: query.assessment.clone(),
        reason: query.reason.clone(),
        include_tests: Some(query.include_tests),
        project: None,
        limit: query.limit,
        offset: query.offset,
    }
}

fn search_args(query: &SymbolsQuery) -> SearchArgs {
    SearchArgs {
        query: query.query.clone(),
        kind: query.kind.clone(),
        path: None,
        project: None,
        limit: query.limit,
        offset: query.offset,
    }
}

fn usages_args(query: &UsagesQuery) -> UsagesArgs {
    UsagesArgs {
        symbol: query.symbol.clone(),
        direction: query.direction.clone(),
        depth: query.depth,
        include_tests: Some(query.include_tests),
        project: None,
        limit: query.limit,
        offset: query.offset,
    }
}

fn path_args(query: &PathQuery) -> PathArgs {
    PathArgs {
        from: query.from.clone(),
        to: query.to.clone(),
        depth: query.depth,
        paths: query.paths,
        include_tests: Some(query.include_tests),
        project: None,
    }
}

fn impact_args(query: &ImpactQuery) -> ImpactArgs {
    ImpactArgs {
        symbol: query.symbol.clone(),
        project: None,
        limit: query.limit,
        offset: query.offset,
    }
}

fn context_args(query: &ContextQuery) -> ContextArgs {
    ContextArgs {
        symbol: query.symbol.clone(),
        budget: query.budget.clone(),
        include_unreviewed: None,
        project: None,
    }
}

/// Whether files of the project changed since the newest scan: `None` if that cannot be told
/// (ADR 0232 holds the check).
fn stale(session: &Session, around: &Surroundings<'_>) -> Option<bool> {
    let discovery: Arc<dyn FileDiscovery> = build_analysis(&session.config, around.locations)
        .ok()?
        .discovery;
    let id = ProjectId::new(session.project);
    changed_in_folder(&session.store, discovery.as_ref(), id).map(|paths| !paths.is_empty())
}

const fn kind_of(action: &QueryAction) -> QueryKind {
    match action {
        QueryAction::Compare(CompareQuery {
            metrics: Some(options),
            ..
        }) => {
            let (worse, better) = options.side.lists();
            QueryKind::Metrics { worse, better }
        }
        QueryAction::Rules(RulesQuery { explain: true, .. }) => QueryKind::RulesExplain,
        other => plain_kind(other),
    }
}

/// The kind of every command whose output does not depend on its options.
const fn plain_kind(action: &QueryAction) -> QueryKind {
    match action {
        QueryAction::Symbols(_) => QueryKind::Symbols,
        QueryAction::Usages(_) => QueryKind::Usages,
        QueryAction::Path(_) => QueryKind::Path,
        QueryAction::Impact(_) => QueryKind::Impact,
        QueryAction::Context(_) => QueryKind::Context,
        QueryAction::Unused(_) => QueryKind::Unused,
        QueryAction::Tests(_) => QueryKind::Tests,
        QueryAction::Patterns(_) => QueryKind::Patterns,
        QueryAction::Coupling(_) => QueryKind::Coupling,
        QueryAction::Rules(_) => QueryKind::Rules,
        QueryAction::Rename(_) => QueryKind::Rename,
        QueryAction::Modules(_) => QueryKind::Modules,
        QueryAction::LayersSuggest(LayersSuggestQuery { write, .. }) => {
            QueryKind::LayersSuggest { write: *write }
        }
        QueryAction::Constants(_) => QueryKind::Constants,
        QueryAction::Similar(_) => QueryKind::Similar,
        QueryAction::Scans(_) => QueryKind::Scans,
        QueryAction::Snapshots(_) => QueryKind::Snapshots,
        QueryAction::Drift(_) => QueryKind::Drift,
        QueryAction::SyntaxErrors(_) => QueryKind::SyntaxErrors,
        QueryAction::DbSizes(_) => QueryKind::DbSizes,
        QueryAction::Compact(_) => QueryKind::Compact,
        QueryAction::Retention(_) => QueryKind::Retention,
        QueryAction::Bridges(_) => QueryKind::Bridges,
        QueryAction::Compare(_) => QueryKind::Compare,
        QueryAction::Change(_) => QueryKind::Change,
        QueryAction::CompareSymbols(_) => QueryKind::CompareSymbols,
        QueryAction::Explain(_) => QueryKind::Explain,
        QueryAction::Trace(_) => QueryKind::Trace,
    }
}

/// The Markdown a comment on a pull request holds, for `change --markdown` and
/// `compare --metrics --markdown`; `None` for any other command.
fn markdown_of(
    action: &QueryAction,
    around: &Surroundings<'_>,
    answer: &Value,
) -> Option<Result<String, I18nError>> {
    match action {
        QueryAction::Change(CompareQuery { markdown: true, .. }) => {
            Some(change_markdown(around.messages, around.language, answer))
        }
        QueryAction::Compare(CompareQuery {
            markdown: true,
            metrics: Some(options),
            ..
        }) => Some(metrics_markdown(
            around.messages,
            around.language,
            answer,
            options.side.lists(),
        )),
        _ => None,
    }
}

/// What a query command prints, and whether the answer is one that fails a check.
pub struct Answered {
    /// JSON with `--json`, text otherwise.
    pub text: String,
    /// Whether the answer holds findings that fail a CI run: new violations of `rules`.
    pub failing: bool,
}

/// Whether the answer of the command fails a check: only `rules` can, and only with new violations.
fn failing(action: &QueryAction, answer: &Value) -> bool {
    matches!(action, QueryAction::Rules(_))
        && answer
            .get(NEW_VIOLATIONS)
            .and_then(Value::as_u64)
            .unwrap_or_default()
            > 0
}

/// Whether the command asks the history of scans, not the tools.
const fn is_history(action: &QueryAction) -> bool {
    matches!(
        action,
        QueryAction::Compact(_)
            | QueryAction::LayersSuggest(_)
            | QueryAction::Retention(_)
            | QueryAction::Scans(_)
            | QueryAction::Snapshots(_)
            | QueryAction::Drift(_)
            | QueryAction::SyntaxErrors(_)
            | QueryAction::DbSizes(_)
            | QueryAction::Bridges(_)
            | QueryAction::Compare(_)
            | QueryAction::Change(_)
    )
}

/// Holds the state of the rules instead of judging them (`codeskimr rules --hold`): the answer
/// is the day and the number of violations the file now has.
fn held(session: &Session, principal: Principal) -> Result<Value, QueryFailure> {
    access::require(&principal, Permission::Manage)?;
    let id = ProjectId::new(session.project);
    let project = session.store.project(id)?;
    let snapshot = session
        .store
        .latest_snapshot(id)?
        .ok_or_else(|| CodedError::new(ErrorCode::ProjectNotScanned))?;
    let written = hold(
        session.store.as_ref(),
        (&project, &session.roots.writable_file_dir(&project)?),
        snapshot.id,
        SystemClock.now(),
    )?;
    serde_json::to_value(written)
        .map_err(|_| QueryFailure::from(CodedError::new(ErrorCode::UnexpectedInternalError)))
}

/// Whether the command holds the state of the rules instead of asking a tool.
const fn holds(action: &QueryAction) -> bool {
    matches!(action, QueryAction::Rules(RulesQuery { hold: true, .. }))
}

/// Asks the tool, the history of scans or the state of the rules, whatever the command is.
fn answer_of(
    session: &Session,
    around: &Surroundings<'_>,
    action: &QueryAction,
) -> Result<Value, QueryFailure> {
    if is_history(action) {
        ask_scans(session, around, action)
    } else if let QueryAction::CompareSymbols(query) = action {
        compare_symbols_answer(session, around, query)
    } else if let QueryAction::Explain(query) = action {
        explain_answer(session, around, query)
    } else if let QueryAction::Trace(query) = action {
        Ok(crate::trace_cli::trace_answer(
            session.store.as_ref(),
            session.project,
            query,
        )?)
    } else if holds(action) {
        held(session, principal::resolve())
    } else {
        Ok(ask(&session.tools, principal::resolve(), action)?)
    }
}

/// Runs the query command and returns what to print: JSON with `--json`, text otherwise.
///
/// # Errors
/// - `PRJ-201` if the project is not registered, `MCP-203` if it has not been scanned.
/// - `MCP-101`, `MCP-202` and the other codes of the tool.
/// - Any coded failure of the configuration, the storage or the message texts.
pub fn run(
    action: &QueryAction,
    around: &Surroundings<'_>,
    current_dir: &Path,
) -> Result<Answered, QueryFailure> {
    let session = open(action, around, current_dir)?;
    let answer = answer_of(&session, around, action)?;
    let stale = if is_history(action) || holds(action) {
        None
    } else {
        stale(&session, around)
    };
    let failing = failing(action, &answer);
    let kind = if holds(action) {
        QueryKind::RulesHeld
    } else {
        kind_of(action)
    };
    let text = if let Some(markdown) = markdown_of(action, around, &answer) {
        markdown.map_err(|error| QueryFailure::from(CodedError::caused_by(error)))?
    } else if action.target().json {
        query_json(answer, stale)
            .map_err(|_| QueryFailure::from(CodedError::new(ErrorCode::UnexpectedInternalError)))?
    } else {
        query_text(around.messages, around.language, kind, (&answer, stale))
            .map_err(|error| QueryFailure::from(CodedError::caused_by(error)))?
    };
    Ok(Answered { text, failing })
}
