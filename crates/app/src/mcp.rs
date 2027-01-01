//! `codeskimr mcp`: serves the MCP tools for one scanned project over standard input and output.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use codeskimr_application::config::Config;
use codeskimr_application::conventions::ConventionChecker;
use codeskimr_application::error::CodedError;
use codeskimr_application::events::EventBus;
use codeskimr_application::level2::LimitSource;
use codeskimr_application::ports::{
    CodeIndex, IndexRunner, JobRegister, McpTransport, ProjectScanner,
};
use codeskimr_cli::{GlobalOptions, McpArgs};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::ProjectId;
use codeskimr_i18n::Messages;
use codeskimr_mcp::{HttpService, McpServer, Ports, ToolProfile, Tools, serve_stdio};
use codeskimr_parsing::PackPatternLanguages;
use codeskimr_source::{FolderKeys, FolderMentions, FolderText};
use codeskimr_storage::SqliteStore;

use crate::architecture_service::architecture_edits;
use crate::bridge_links::StoredBridges;
use crate::clock::SystemClock;
use crate::config_files;
use crate::fresh_layers::FreshLayers;
use crate::freshness::FolderFreshness;
use crate::instruction_service::instruction_service;
use crate::job_mirror::RegisteredScans;
use crate::locations::Locations;
use crate::mcp_log_keep::keep_source;
use crate::mcp_recorder::McpRecorder;
use crate::principal;
use crate::project_ref::resolve;
use crate::project_roots::ProjectRoots;
use crate::rules_check::StoredRules;
use crate::running::{ExclusiveScans, RunningScans};
use crate::scan_compare;
use crate::source_arg::folder_spec;
use crate::unused_symbols::JudgedUnused;
use crate::wiring::{
    Analysis, Secrets, build_analysis, index_runner, open_store, os_secrets, scanner_over,
    tool_checker,
};
use codeskimr_application::review::ReviewReaders;
use codeskimr_application::test_reach::TestReach;
use codeskimr_parsing::Blake3Digest;

/// Serves MCP until the client disconnects.
///
/// The project is the folder given with `--project`, or the current folder; a Git project is
/// named by its number, URL or name instead. It must have been scanned before. Nothing but the protocol is written to standard output.
///
/// # Errors
/// - `PRJ-201` if the folder is not a registered project, `MCP-203` if it has no snapshot yet.
/// - `APP-901` if the runtime or the protocol fails.
/// - Any coded failure of the configuration, the storage or the message texts.
pub fn run(
    args: &McpArgs,
    global: &GlobalOptions,
    locations: &Locations,
    current_dir: &Path,
) -> Result<(), CodedError> {
    let folder: PathBuf = args
        .project
        .clone()
        .unwrap_or_else(|| current_dir.to_path_buf());
    let in_folder = folder.is_dir();
    let config = config_files::load(locations, global, in_folder.then_some(folder.as_path()))?;
    // Nothing was ever scanned if there is no database; opening the store would create it.
    if !locations.database().exists() {
        return Err(CodedError::new(ErrorCode::ProjectNotFound));
    }
    let store = open_store(locations, &config)?;
    let project = ProjectId::new(project_number(&folder, in_folder, &store)?);
    if store.latest_snapshot(project)?.is_none() {
        return Err(CodedError::new(ErrorCode::ProjectNotScanned));
    }
    let messages = Arc::new(Messages::load().map_err(CodedError::caused_by)?);
    let recorder = McpRecorder::start(store.clone(), keep_source(locations, &config));
    let tools = project_tools(store, &config, (locations, &messages), project)?;
    let server = McpServer::new(tools, &messages, principal::remote_client())?
        .with_profile(profile_of(args))
        .with_observer(recorder.clone(), McpTransport::Stdio);
    let outcome = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| CodedError::new(ErrorCode::UnexpectedInternalError))
        .and_then(|runtime| runtime.block_on(serve_stdio(server)));
    // The process ends now: the last calls must reach the log first (ADR 0131).
    recorder.close();
    outcome
}

/// The number of the project `--project` names: a folder that was scanned, or, for a Git project
/// that has no folder of its own, its number, its URL or its name (the notation of `export`).
pub(crate) fn project_number(
    given: &Path,
    in_folder: bool,
    store: &SqliteStore,
) -> Result<u64, CodedError> {
    if !in_folder {
        return resolve(&given.to_string_lossy(), store);
    }
    let spec = folder_spec(given)?;
    store
        .project_by_source(&spec.source)?
        .map(|project| project.id.get())
        .ok_or_else(|| CodedError::new(ErrorCode::ProjectNotFound))
}

/// The tool profile the arguments ask for (ADR 0241).
fn profile_of(args: &McpArgs) -> ToolProfile {
    if args.core_tools {
        ToolProfile::Core
    } else {
        ToolProfile::All
    }
}

/// The MCP tools for one project over `store`, as `codeskimr mcp` serves them. The commands that
/// ask what agents ask (`symbols`, `usages`, `impact`, `context`) use them too, so the answers
/// are the same.
///
/// # Errors
/// Any coded failure of loading the language packs or wiring the ports.
pub(crate) fn project_tools(
    store: Arc<SqliteStore>,
    config: &Config,
    (locations, messages): (&Locations, &Arc<Messages>),
    project: ProjectId,
) -> Result<Tools, CodedError> {
    let wiring = Wiring {
        locations,
        messages: Arc::clone(messages),
        runner: index_runner(locations, &config.level2),
        running: RunningScans::default(),
        limits: None,
    };
    let events = EventBus::new();
    let register: Arc<dyn JobRegister> = store.clone();
    let mut ports = build_ports(store, config, wiring, (events.clone(), &os_secrets()))?;
    // The scans of this process are visible in the UI of another one (ADR 0120).
    ports.scanner = Arc::new(RegisteredScans::new(ports.scanner, register, events));
    Ok(Tools::new(
        ports,
        (config.mcp.clone(), config.graph.risk_limits()),
        project,
    ))
}

/// The MCP tools over streamable HTTP for the running app (blueprint 10.4): every registered
/// project, no default one, the same store file as the UI and the same event bus, so a `rescan`
/// of an agent shows up in the UI like a scan from the UI. The caller is the local owner; the web
/// server lets only requests with the installation token reach the service.
///
/// # Errors
/// Any coded failure of opening the store, loading the language packs or the message texts.
#[cfg(test)]
pub fn http_service(
    config: &Config,
    locations: &Locations,
    (events, secrets): (EventBus, &Arc<Secrets>),
) -> Result<HttpService, CodedError> {
    http_service_probing(
        config,
        locations,
        (events, secrets),
        (None, RunningScans::default()),
    )
}

/// Like [`http_service`], but over the `store` the UI uses too, and a `rescan` and the scans of
/// the UI share `running`, so a second scan of the same project is refused with `PRJ-302`
/// whichever side started the first. One store means one usages index: a level 2 import through
/// either side is seen by the other (#358).
///
/// # Errors
/// The same as [`http_service`], without the opening of the store.
pub fn http_service_sharing(
    store: Arc<SqliteStore>,
    config: &Config,
    locations: &Locations,
    (events, secrets): (EventBus, &Arc<Secrets>),
    (running, limits): (RunningScans, Arc<dyn LimitSource>),
) -> Result<HttpService, CodedError> {
    http_service_over(
        store,
        config,
        locations,
        (events, secrets),
        (None, running, Some(limits)),
    )
}

/// Like [`http_service`], but the tools are started through `runner` instead of as real processes
/// (tests use this to say which tools exist).
///
/// # Errors
/// The same as [`http_service`].
#[cfg(test)]
pub fn http_service_probing(
    config: &Config,
    locations: &Locations,
    (events, secrets): (EventBus, &Arc<Secrets>),
    (runner, running): (Option<Arc<dyn IndexRunner>>, RunningScans),
) -> Result<HttpService, CodedError> {
    let store = crate::wiring::open_store(locations, config)?;
    http_service_over(
        store,
        config,
        locations,
        (events, secrets),
        (runner, running, None),
    )
}

fn http_service_over(
    store: Arc<SqliteStore>,
    config: &Config,
    locations: &Locations,
    (events, secrets): (EventBus, &Arc<Secrets>),
    (runner, running, limits): RunParts,
) -> Result<HttpService, CodedError> {
    let messages = Arc::new(Messages::load().map_err(CodedError::caused_by)?);
    let wiring = Wiring {
        locations,
        messages: Arc::clone(&messages),
        runner: runner.unwrap_or_else(|| index_runner(locations, &config.level2)),
        running,
        limits,
    };
    let recorder = McpRecorder::start(store.clone(), keep_source(locations, config));
    let tools = unscoped_tools(store, config, wiring, (events, secrets))?;
    let server = McpServer::new(tools, &messages, principal::remote_client())?
        .with_observer(recorder, McpTransport::Http);
    Ok(codeskimr_mcp::http_service(&server))
}

/// The tools without a default project: the caller names the project of every question.
fn unscoped_tools(
    store: Arc<SqliteStore>,
    config: &Config,
    wiring: Wiring<'_>,
    (events, secrets): (EventBus, &Arc<Secrets>),
) -> Result<Tools, CodedError> {
    let ports = build_ports(store, config, wiring, (events, secrets))?;
    Ok(Tools::unscoped(
        ports,
        (config.mcp.clone(), config.graph.risk_limits()),
    ))
}

/// The tools behind the questions "does this exist already?" of the UI (`search.constants` and
/// `search.similar`): the same code as the MCP tools, so a person and an agent get the same answer.
/// Nothing scans through them, so they get a bus and a mark of running scans of their own.
///
/// # Errors
/// Any coded failure of loading the language packs or the message texts.
pub(crate) fn lookup_tools(
    store: Arc<SqliteStore>,
    config: &Config,
    (locations, secrets): (&Locations, &Arc<Secrets>),
) -> Result<Tools, CodedError> {
    let wiring = Wiring {
        locations,
        messages: Arc::new(Messages::load().map_err(CodedError::caused_by)?),
        runner: index_runner(locations, &config.level2),
        running: RunningScans::default(),
        limits: None,
    };
    unscoped_tools(store, config, wiring, (EventBus::new(), secrets))
}

/// How the scans of the tools run: the runner of the indexers (`None`: real processes), the mark of
/// the running scans and where the limits of an indexer come from.
type RunParts = (
    Option<Arc<dyn IndexRunner>>,
    RunningScans,
    Option<Arc<dyn LimitSource>>,
);

/// What the ports of the tools are built with besides the store and the configuration.
struct Wiring<'a> {
    locations: &'a Locations,
    messages: Arc<Messages>,
    runner: Arc<dyn IndexRunner>,
    running: RunningScans,
    limits: Option<Arc<dyn LimitSource>>,
}

/// The convention check over the files and language packs of `analysis`.
fn convention_checker(analysis: &Analysis, config: &Config) -> Arc<ConventionChecker> {
    Arc::new(ConventionChecker::new(
        Arc::clone(&analysis.discovery),
        Arc::clone(&analysis.analyzer),
        Arc::new(FolderText),
        config.conventions.clone(),
    ))
}

/// The scanner for `rescan`: it reads the layers of the project file again, and one scan per
/// project runs at a time.
fn exclusive_scanner(
    scanner: impl ProjectScanner + 'static,
    store: &Arc<SqliteStore>,
    locations: &Locations,
    running: RunningScans,
) -> Arc<dyn ProjectScanner> {
    Arc::new(ExclusiveScans::new(
        FreshLayers::new(scanner, store.clone(), locations),
        running,
    ))
}

/// The scanner of `rescan` over the analysis ports: one scan per project at a time.
fn rescan_scanner(
    analysis: &Analysis,
    context: (&Arc<SqliteStore>, &Config, &Locations),
    channels: (EventBus, &Arc<Secrets>),
    (limits, running): (Option<Arc<dyn LimitSource>>, RunningScans),
) -> Arc<dyn ProjectScanner> {
    let store = context.0;
    exclusive_scanner(
        scanner_over(analysis, context, channels, limits),
        store,
        context.2,
        running,
    )
}

/// The analysis ports and the scanner of `rescan` that works over them.
fn analysed(
    context: (&Arc<SqliteStore>, &Config, &Locations),
    channels: (EventBus, &Arc<Secrets>),
    sources: (Option<Arc<dyn LimitSource>>, RunningScans),
) -> Result<(Analysis, Arc<dyn ProjectScanner>), CodedError> {
    let analysis = build_analysis(context.1, context.2)?;
    let scanner = rescan_scanner(&analysis, context, channels, sources);
    Ok((analysis, scanner))
}

/// The ports of the tools: the store for everything it implements, the analysis ports the
/// convention check and the snippet fingerprints read files and language packs through, and the
/// scanner for `rescan`.
fn build_ports(
    store: Arc<SqliteStore>,
    config: &Config,
    wiring: Wiring<'_>,
    (events, secrets): (EventBus, &Arc<Secrets>),
) -> Result<Ports, CodedError> {
    let (locs, run) = (wiring.locations, (wiring.limits, wiring.running));
    let roots = ProjectRoots::new(locs).with_groups(store.clone());
    let (analysis, scanner) = analysed((&store, config, locs), (events, secrets), run)?;
    Ok(Ports {
        projects: store.clone(),
        usages: store.clone(),
        similarity: store.clone(),
        references: store.clone(),
        places: store.clone(),
        checker: convention_checker(&analysis, config),
        freshness: FolderFreshness::shared(&store, &analysis.discovery),
        explanations: store.clone(),
        tool_switches: store.clone(),
        reviews: ReviewReaders::over(&store, Arc::new(Blake3Digest)),
        work_plans: crate::work_plan_desk::plan_desk(&store, config),
        snippets: analysis.snippets,
        clock: Arc::new(SystemClock),
        scanner,
        catalog: store.clone(),
        tool_check: tool_checker(&store, (locs, wiring.runner))?,
        messages: wiring.messages,
        keys: Arc::new(FolderKeys),
        key_sources: config.keys.clone(),
        annotations: store.clone(),
        instructions: instruction_service(&store),
        architecture: architecture_edits(&store, locs),
        reports: store.clone(),
        history: store.clone(),
        unused: Arc::new(JudgedUnused::new(store.clone(), config, roots.clone())),
        test_reach: Arc::new(TestReach::new(store.clone(), config)),
        rules: Arc::new(StoredRules::new(store.clone(), roots.clone())),
        bridges: Arc::new(StoredBridges::over_projects(&store, roots.clone(), config)),
        compare: Arc::new(scan_compare::comparer(&store, config, roots.clone())),
        mentions: Arc::new(FolderMentions::new(config.scan.excluded_folders.clone())),
        text: Arc::new(FolderText),
        roots: Arc::new(roots),
        pattern_languages: Arc::new(PackPatternLanguages::new(&wiring.locations.languages_dir)),
        drift: store.clone(),
        index: store,
    })
}
