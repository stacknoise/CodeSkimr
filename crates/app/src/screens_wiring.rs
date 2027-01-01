//! Builds the ports of the pages that live in `codeskimr_screens` (ADR 0213) and registers their
//! commands.

use std::sync::Arc;

use crate::architecture_service::ProjectFiles;
use crate::clock::SystemClock;
use crate::locations::Locations;
use crate::project_roots::ProjectRoots;
use crate::shared_keystore::Secrets;
use crate::source_arg::classify;
use crate::wiring::{folder_browser, git_browser};
use codeskimr_application::compare::{CompareLimits, ScanComparer};
use codeskimr_application::config::{Config, Work};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{ProjectGroups, ProjectRepository};
use codeskimr_application::registry::Registry;
use codeskimr_application::review::levels_cache::LevelsCache;
use codeskimr_application::test_reach::TestReach;
use codeskimr_application::work_copy::CopyLimits;
use codeskimr_domain::{Author, ProjectId, ProjectSource};
use codeskimr_parsing::Blake3Digest;
use codeskimr_screens::agent_setup::AgentSetupGet;
use codeskimr_screens::ambiguous::ScansAmbiguousPlaces;
use codeskimr_screens::browse::{BrowseProject, BrowseSource, CancelBrowse};
use codeskimr_screens::change_coupling::StatsChangeCoupling;
use codeskimr_screens::git_history::{GitHistoryClear, GitHistoryGet, GitHistorySet};
use codeskimr_screens::git_history_blame::GitHistoryBlame;
use codeskimr_screens::git_history_coupling::GitHistoryCoupling;
use codeskimr_screens::git_history_file::GitHistoryFile;
use codeskimr_screens::git_history_hotspots::GitHistoryHotspots;
use codeskimr_screens::git_history_import::GitHistoryImport;
use codeskimr_screens::git_history_knowledge::{GitHistoryKnowledge, GitHistoryKnowledgeRead};
use codeskimr_screens::git_history_symbols::GitHistorySymbols;
use codeskimr_screens::git_history_ticket_symbols::GitHistoryTicketSymbols;
use codeskimr_screens::git_history_tickets::{GitHistoryTicket, GitHistoryTickets};
use codeskimr_screens::groups::{AddGroup, AddSubProjects, MainSources, ProjectsGroups};
use codeskimr_screens::instructions_decided::InstructionsDecided;
use codeskimr_screens::instructions_inherited::InstructionsInherited;
use codeskimr_screens::instructions_waiting::InstructionsWaiting;
use codeskimr_screens::mcp_usage::McpLogStats;
use codeskimr_screens::repo_file::AdoptRepoFile;
use codeskimr_screens::review::{
    ReviewCreate, ReviewDelete, ReviewGet, ReviewList, ReviewPorts, ReviewSetState,
    register_review as register_review_commands,
};
use codeskimr_screens::review_code::{ReviewCodeDiff, register_code};
use codeskimr_screens::review_levels::{ReviewLevels, register_levels};
use codeskimr_screens::review_object::{
    ReviewCopy, ReviewObject, ReviewWithdraw, register_objections,
};
use codeskimr_screens::review_scope::{ReviewChangeScope, register_scope};
use codeskimr_screens::snapshot_base::SnapshotsResolveBase;
use codeskimr_screens::symbol_trace::SymbolsTrace;
use codeskimr_screens::test_reach::{TestsForSymbol, TestsUntested};
use codeskimr_screens::work_review::{WorkReview, WorkReviewPorts, register_work_review};
use codeskimr_server::CommandApi;
use codeskimr_storage::SqliteStore;

/// Registers the command that shows what a sub project inherits (ADR 0269).
fn register_inherited(registry: &mut Registry, store: &Arc<SqliteStore>) -> Result<(), CodedError> {
    codeskimr_screens::register_instructions_inherited(
        registry,
        crate::instruction_service::instruction_service(store),
        store.clone(),
    )?;
    codeskimr_screens::register_instructions_decided(
        registry,
        crate::instruction_service::instruction_service(store),
        store.clone(),
    )?;
    codeskimr_screens::register_instructions_waiting(
        registry,
        crate::instruction_service::instruction_service(store),
        store.clone(),
    )
}

/// The roots of the projects that know where the sub projects lie, so a sub path is checked at
/// every read (ADR 0256, B2).
fn grouped_roots(locations: &Locations, store: &Arc<SqliteStore>) -> ProjectRoots {
    ProjectRoots::new(locations).with_groups(store.clone())
}

/// Registers the commands of all pages of `codeskimr_screens` over the store.
///
/// # Errors
///
/// A coded error if the registry refuses a command.
pub(crate) fn register(
    registry: &mut Registry,
    store: &Arc<SqliteStore>,
    (config, locations): (&Config, &Locations),
    person: String,
) -> Result<(), CodedError> {
    let files = ProjectFiles::new(store.clone(), grouped_roots(locations, store));
    codeskimr_screens::register_repo_file(registry, Arc::new(files))?;
    codeskimr_screens::register_pages(
        registry,
        store,
        config.metrics.clone(),
        (
            Arc::new(SystemClock),
            Arc::new(TestReach::new(store.clone(), config)),
        ),
    )?;
    codeskimr_screens::register_agent_setup(registry)?;
    register_work(registry, store, (config, locations))?;
    register_inherited(registry, store)?;
    let groups: Arc<dyn ProjectGroups> = store.clone();
    codeskimr_screens::register_groups(
        registry,
        &groups,
        (Arc::new(StoreSources(store.clone())), Arc::new(TypedSource)),
    )?;
    codeskimr_screens::register_project_login(
        registry,
        codeskimr_screens::project_login::LoginPorts {
            logins: store.clone(),
            groups: store.clone(),
            locks: Arc::new(crate::scan_lock::FileScanLocks::new(locations)),
            reserved: crate::consts::is_reserved_credential,
        },
    )?;
    register_mcp_log(registry, store, (config, locations))?;
    register_review(registry, store, (config, locations), person)
}

/// The commands of the MCP log that live in `crates/screens`: its answers, its settings and its
/// usage figures (ADR 0239, ADR 0273).
fn register_mcp_log(
    registry: &mut Registry,
    store: &Arc<SqliteStore>,
    (config, locations): (&Config, &Locations),
) -> Result<(), CodedError> {
    codeskimr_screens::register_mcp_answer(registry, store.clone())?;
    codeskimr_screens::register_mcp_settings(
        registry,
        store.clone(),
        crate::mcp_log_keep::keep_source(locations, config),
    )?;
    codeskimr_screens::register_mcp_usage(
        registry,
        store.clone(),
        codeskimr_mcp::tool_overview_standard()?,
    )
}

/// Makes `tests.untested`, `tests.for_symbol`, `stats.change_coupling`, `mcp_log.stats`,
/// `agent_setup.get` and `projects.browse` reachable over REST.
///
/// # Errors
///
/// A coded error if the API refuses a command.
pub(crate) fn expose(api: &mut CommandApi) -> Result<(), CodedError> {
    expose_tests(api)?;
    api.expose::<BrowseProject>()?;
    api.expose::<CancelBrowse>()?;
    api.expose::<AdoptRepoFile>()?;
    api.expose::<InstructionsInherited>()?;
    api.expose::<InstructionsDecided>()?;
    api.expose::<InstructionsWaiting>()?;
    api.expose::<codeskimr_screens::project_login::SetProjectCredential>()?;
    expose_base(api)?;
    api.expose::<GitHistoryGet>()?;
    api.expose::<GitHistorySet>()?;
    api.expose::<GitHistoryClear>()?;
    api.expose::<GitHistoryFile>()?;
    api.expose::<GitHistorySymbols>()?;
    api.expose::<GitHistoryHotspots>()?;
    api.expose::<GitHistoryCoupling>()?;
    api.expose::<codeskimr_screens::rules_possible::RulesPossible>()?;
    api.expose::<codeskimr_screens::graph_possible_cycles::GraphPossibleCycles>()?;
    api.expose::<GitHistoryTicketSymbols>()?;
    api.expose::<GitHistoryTickets>()?;
    api.expose::<GitHistoryTicket>()?;
    api.expose::<GitHistoryImport>()?;
    api.expose::<GitHistoryBlame>()?;
    api.expose::<GitHistoryKnowledge>()?;
    api.expose::<GitHistoryKnowledgeRead>()?;
    api.expose::<ProjectsGroups>()?;
    api.expose::<AddGroup>()?;
    api.expose::<AddSubProjects>()?;
    api.expose::<AgentSetupGet>()?;
    api.expose::<codeskimr_screens::mcp_answer::McpLogAnswer>()?;
    api.expose::<codeskimr_screens::mcp_settings::McpLogSettings>()?;
    api.expose::<codeskimr_screens::mcp_settings::McpLogSettingsSet>()?;
    api.expose::<McpLogStats>()?;
    expose_review(api)
}

/// Registers the commands of the area "Work in progress" (ADR 0315).
///
/// # Errors
/// A coded error if the registry refuses a command.
fn register_work(
    registry: &mut Registry,
    store: &Arc<SqliteStore>,
    (config, locations): (&Config, &Locations),
) -> Result<(), CodedError> {
    let ports = Arc::new(codeskimr_screens::work::WorkPorts {
        store: store.clone(),
        signals: store.clone(),
        clock: Arc::new(crate::clock::SystemClock),
        reviews: store.clone(),
        enabled: config.work.enabled,
    });
    codeskimr_screens::work::register_work(registry, &ports)?;
    let changes = Arc::new(codeskimr_screens::work_changes::WorkChangesPorts {
        store: store.clone(),
        comparer: Arc::new(crate::scan_compare::comparer(
            store,
            config,
            grouped_roots(locations, store),
        )),
        signals: store.clone(),
    });
    let task = Arc::new(codeskimr_screens::work_task::WorkTaskPorts {
        changes: changes.clone(),
        projects: store.clone(),
        roots: Arc::new(grouped_roots(locations, store)),
        at_commit: Arc::new(codeskimr_source::CommitText),
        task_file_bytes: config.work.task_file_bytes,
    });
    codeskimr_screens::work::register_work_reads(registry, &changes, &task)?;
    let desk = crate::work_plan_desk::plan_desk(store, config);
    codeskimr_screens::work_plan::register_plan(registry, &desk)
}

/// The commands of the base of "change since": resolving it and scanning it (ADR 0263, ADR 0305).
fn expose_base(api: &mut CommandApi) -> Result<(), CodedError> {
    api.expose::<SnapshotsResolveBase>()?;
    api.expose::<codeskimr_screens::base_scan::SnapshotsScanBase>()?;
    api.expose::<codeskimr_screens::base_scan::SnapshotsDeleteBase>()?;
    api.expose::<codeskimr_screens::work::WorkList>()?;
    api.expose::<codeskimr_screens::work::WorkResume>()?;
    api.expose::<codeskimr_screens::work::WorkDrop>()?;
    api.expose::<codeskimr_screens::work_changes::WorkChanges>()?;
    api.expose::<codeskimr_screens::work_states::WorkStates>()?;
    api.expose::<codeskimr_screens::work_task::WorkTask>()?;
    api.expose::<codeskimr_screens::work_since::WorkMarkSeen>()?;
    api.expose::<codeskimr_screens::work_since::WorkSince>()?;
    api.expose::<codeskimr_screens::work_plan::WorkPlanRead>()?;
    api.expose::<codeskimr_screens::work_plan::WorkPlanDecide>()?;
    api.expose::<codeskimr_screens::work::WorkFollowGet>()?;
    api.expose::<codeskimr_screens::work::WorkFollowSet>()
}

/// The commands of the reviews (ADR 0291).
fn expose_review(api: &mut CommandApi) -> Result<(), CodedError> {
    api.expose::<ReviewList>()?;
    api.expose::<ReviewGet>()?;
    api.expose::<ReviewCreate>()?;
    api.expose::<ReviewSetState>()?;
    api.expose::<ReviewDelete>()?;
    api.expose::<ReviewLevels>()?;
    api.expose::<ReviewCodeDiff>()?;
    api.expose::<ReviewChangeScope>()?;
    api.expose::<ReviewObject>()?;
    api.expose::<ReviewWithdraw>()?;
    api.expose::<ReviewCopy>()?;
    api.expose::<WorkReview>()
}

/// Registers the commands of the reviews, which start from the comparison.
///
/// # Errors
///
/// A coded error if the registry refuses a command.
fn register_review(
    registry: &mut Registry,
    catalog: &Arc<SqliteStore>,
    (config, locations): (&Config, &Locations),
    person: String,
) -> Result<(), CodedError> {
    let comparer = Arc::new(crate::scan_compare::comparer(
        catalog,
        config,
        grouped_roots(locations, catalog),
    ));
    let ports = Arc::new(ReviewPorts {
        projects: catalog.clone(),
        index: catalog.clone(),
        store: catalog.clone(),
        annotations: catalog.clone(),
        states: catalog.clone(),
        files: catalog.clone(),
        digest: Arc::new(Blake3Digest),
        comparer: comparer.clone(),
        scans: comparer.clone(),
        roots: Arc::new(grouped_roots(locations, catalog)),
        at_commit: Arc::new(codeskimr_source::CommitText),
        clock: Arc::new(SystemClock),
        author: Author::new(person).map_err(CodedError::caused_by)?,
        window: CompareLimits::from(&config.compare).first_window(),
        levels: LevelsCache::default(),
        objections: catalog.clone(),
        copy: copy_limits(&config.work),
        works: catalog.clone(),
        usages: catalog.clone(),
        env_depth: config.work.env_depth,
    });
    register_review_commands(registry, &ports)?;
    register_levels(registry, ports.clone())?;
    register_code(registry, ports.clone())?;
    register_objections(registry, &ports)?;
    register_work_review_of(registry, catalog, comparer, &ports)?;
    register_scope(registry, ports)
}

/// Registers the command that starts the review of a work.
fn register_work_review_of(
    registry: &mut Registry,
    catalog: &Arc<SqliteStore>,
    comparer: Arc<ScanComparer>,
    ports: &Arc<ReviewPorts>,
) -> Result<(), CodedError> {
    let work_review = Arc::new(WorkReviewPorts {
        works: catalog.clone(),
        comparer,
        review: ports.clone(),
    });
    register_work_review(registry, &work_review)
}

/// The limits of the text to copy for an agent.
pub(crate) fn copy_limits(work: &Work) -> CopyLimits {
    let size = |value: u32| usize::try_from(value).unwrap_or(usize::MAX);
    CopyLimits {
        name_chars: size(work.copy_name_chars),
        items: size(work.copy_items),
        chars: size(work.copy_chars),
    }
}

/// The commands of the views over the tests and the change coupling.
fn expose_tests(api: &mut CommandApi) -> Result<(), CodedError> {
    api.expose::<StatsChangeCoupling>()?;
    api.expose::<TestsUntested>()?;
    api.expose::<ScansAmbiguousPlaces>()?;
    api.expose::<SymbolsTrace>()?;
    api.expose::<TestsForSymbol>()
}

/// Tells the source of a main project from the catalog.
struct StoreSources(Arc<SqliteStore>);

impl MainSources for StoreSources {
    fn source_of(&self, project: ProjectId) -> Result<ProjectSource, CodedError> {
        Ok(self.0.project(project)?.source)
    }
}

/// Tells the folder of the text of the dialog "Add project" with the rules of `projects.add`.
struct TypedSource;

impl BrowseSource for TypedSource {
    fn source(
        &self,
        text: &str,
        branch: Option<&str>,
        credential: Option<&str>,
    ) -> Result<ProjectSource, CodedError> {
        let spec = classify(text, branch)?;
        let spec = match credential {
            Some(name) => spec.with_credential(name)?,
            None => spec,
        };
        Ok(spec.source)
    }
}

/// Registers `projects.browse`, the look into a folder for sub projects (ADR 0256).
///
/// # Errors
///
/// `PRS` failures if the language packs cannot be loaded, or a coded error if the registry refuses
/// the command.
pub(crate) fn register_browse(
    registry: &mut Registry,
    config: &Config,
    (locations, secrets, catalog): (&Locations, &Arc<Secrets>, &Arc<SqliteStore>),
) -> Result<(), CodedError> {
    codeskimr_screens::register_browse(
        registry,
        (
            folder_browser(config, locations)?,
            git_browser(config, locations, secrets)?,
            (
                Arc::new(TypedSource),
                Arc::new(StoreSources(catalog.clone())),
            ),
        ),
        config.scan.max_scope_entries,
    )
}
