//! The registration of the commands of the pages.

use std::sync::Arc;

use codeskimr_application::config::MetricThresholds;
use codeskimr_application::drift::DriftHistory;
use codeskimr_application::error::CodedError;
use codeskimr_application::instructions::InstructionService;
use codeskimr_application::mcp_usage::ToolOverview;
use codeskimr_application::ports::McpLogKeepSource;
use codeskimr_application::ports::{
    Clock, CodeIndex, CodeMapRead, FolderBrowser, GitBrowser, ReferencePlaces, UsageIndex,
};
use codeskimr_application::ports::{
    FileHistory, GitHistoryStore, McpLog, ProjectCatalog, ProjectGroups, ProjectRepository,
    RepoFileAdoption,
};
use codeskimr_application::registry::{Command, Registry};
use codeskimr_application::test_reach::TestReach;

use crate::agent_setup::AgentSetupGet;
use crate::ambiguous::ScansAmbiguousPlaces;
use crate::architecture::{ArchitecturePorts, ArchitectureSettingsGet, ArchitectureSettingsSet};
use crate::browse::{BrowseJobs, BrowseProject, BrowseSource, CancelBrowse};
use crate::change_coupling::{CouplingPorts, StatsChangeCoupling};
use crate::code_map::StatsCodeMap;
use crate::conventions_findings::{ConventionsFindings, KeptFindings};
use crate::drift::StatsDrift;
use crate::editor_queries::EditorQueryPorts;
use crate::editor_queries::findings::EditorFileFindings;
use crate::editor_queries::overview::EditorFileOverview;
use crate::editor_queries::projects::EditorProjects;
use crate::editor_queries::symbol_at::EditorSymbolAt;
use crate::editors::{EditorPorts, EditorsList, EditorsPairingStart, EditorsRevoke};
use crate::explain_agents::{
    ExplainAgentDelete, ExplainAgentGet, ExplainAgentPorts, ExplainAgentSettingsGet,
    ExplainAgentSettingsSet,
};
use crate::git_history::{GitHistoryClear, GitHistoryGet, GitHistorySet};
use crate::git_history_blame::{GitBlamePorts, GitHistoryBlame};
use crate::git_history_coupling::{GitCouplingPorts, GitHistoryCoupling};
use crate::git_history_file::GitHistoryFile;
use crate::git_history_hotspots::GitHistoryHotspots;
use crate::git_history_import::{GitHistoryImport, GitImportPorts};
use crate::git_history_knowledge::{
    GitHistoryKnowledge, GitHistoryKnowledgeRead, GitKnowledgePorts,
};
use crate::git_history_symbols::GitHistorySymbols;
use crate::git_history_ticket_symbols::GitHistoryTicketSymbols;
use crate::git_history_tickets::{GitHistoryTicket, GitHistoryTickets};
use crate::graph_possible_cycles::{GraphPossibleCycles, PossibleCyclesPorts};
use crate::groups::{AddGroup, AddSubProjects, ProjectsGroups};
use crate::hotspots::{StatsHotspotSeries, StatsHotspots};
use crate::instructions_decided::InstructionsDecided;
use crate::instructions_inherited::InstructionsInherited;
use crate::instructions_waiting::InstructionsWaiting;
use crate::mcp_answer::McpLogAnswer;
use crate::mcp_settings::{McpLogSettings, McpLogSettingsSet};
use crate::mcp_tools::{McpToolPorts, McpToolsAppGet, McpToolsAppSet};
use crate::mcp_tools_project::{McpToolsProjectGet, McpToolsProjectReset, McpToolsProjectSet};
use crate::mcp_usage::McpLogStats;
use crate::ports::{
    AmbiguousPorts, BasePorts, DriftPorts, GitHistoryPorts, HotspotPorts, PathPorts,
    TestReachPorts, TracePorts,
};
use crate::project_login::{LoginPorts, SetProjectCredential};
use crate::repo_file::AdoptRepoFile;
use crate::rules_possible::{RulesPossible, RulesPossiblePorts};
use crate::snapshot_base::SnapshotsResolveBase;
use crate::sources::MainSources;
use crate::symbol_path::SymbolPath;
use crate::symbol_path_reach::SymbolPathReach;
use crate::symbol_trace::SymbolsTrace;
use crate::test_reach::{TestsForSymbol, TestsUntested};

/// Registers the command that lists a window of the convention findings (ADR 0244).
///
/// # Errors
///
/// A coded error if the registry refuses the command (registered twice).
pub fn register_conventions_findings(
    registry: &mut Registry,
    source: Arc<dyn KeptFindings>,
    index: Arc<dyn CodeIndex>,
) -> Result<(), CodedError> {
    registry
        .register(ConventionsFindings { source, index })
        .map_err(CodedError::caused_by)
}

/// Registers the commands of the hotspots, the series of a file and the code map.
///
/// # Errors
///
/// A coded error if the registry refuses a command (one registered twice).
pub fn register_hotspots(registry: &mut Registry, ports: HotspotPorts) -> Result<(), CodedError> {
    let ports = Arc::new(ports);
    registry
        .register(StatsHotspots {
            ports: Arc::clone(&ports),
        })
        .map_err(CodedError::caused_by)?;
    registry
        .register(StatsHotspotSeries {
            ports: Arc::clone(&ports),
        })
        .map_err(CodedError::caused_by)?;
    registry
        .register(StatsCodeMap { ports })
        .map_err(CodedError::caused_by)
}

/// Registers the command of the change coupling (ADR 0220) over one store.
///
/// # Errors
///
/// A coded error if the registry refuses the command (registered twice).
pub fn register_change_coupling<S>(
    registry: &mut Registry,
    store: &Arc<S>,
) -> Result<(), CodedError>
where
    S: ProjectRepository + FileHistory + CodeIndex + ReferencePlaces + 'static,
{
    let ports = CouplingPorts {
        projects: store.clone(),
        history: store.clone(),
        index: store.clone(),
        references: store.clone(),
    };
    registry
        .register(StatsChangeCoupling {
            ports: Arc::new(ports),
        })
        .map_err(CodedError::caused_by)
}

/// Registers the command of the architecture drift (ADR 0219).
///
/// # Errors
///
/// A coded error if the registry refuses the command (registered twice).
pub fn register_drift(registry: &mut Registry, ports: DriftPorts) -> Result<(), CodedError> {
    registry
        .register(StatsDrift {
            ports: Arc::new(ports),
        })
        .map_err(CodedError::caused_by)
}

/// Registers the commands of the view "Tests and code" (ADR 0218).
///
/// # Errors
///
/// A coded error if the registry refuses a command (one registered twice).
pub fn register_test_reach(
    registry: &mut Registry,
    ports: TestReachPorts,
) -> Result<(), CodedError> {
    let ports = Arc::new(ports);
    registry
        .register(TestsUntested {
            ports: Arc::clone(&ports),
        })
        .map_err(CodedError::caused_by)?;
    registry
        .register(TestsForSymbol { ports })
        .map_err(CodedError::caused_by)
}

/// Registers the commands of the shortest call path between two symbols and of the symbols a path
/// can start from or lead to (ADR 0217), reading everything from one store.
///
/// # Errors
///
/// A coded error if the registry refuses the command (one registered twice).
pub fn register_symbol_path<S>(registry: &mut Registry, store: &Arc<S>) -> Result<(), CodedError>
where
    S: ProjectRepository + CodeIndex + UsageIndex + 'static,
{
    let ports = Arc::new(PathPorts {
        projects: store.clone(),
        index: store.clone(),
        usages: store.clone(),
    });
    registry
        .register(SymbolPath {
            ports: ports.clone(),
        })
        .map_err(CodedError::caused_by)?;
    registry
        .register(SymbolPathReach { ports })
        .map_err(CodedError::caused_by)
}

/// The ports of the hotspot commands, all read from one store.
fn hotspot_ports<S>(store: &Arc<S>, thresholds: MetricThresholds) -> HotspotPorts
where
    S: ProjectRepository + FileHistory + CodeMapRead + 'static,
{
    HotspotPorts {
        projects: store.clone(),
        history: store.clone(),
        code_map: store.clone(),
        thresholds,
    }
}

/// Registers the command that resolves the base of "change since" (ADR 0263).
fn register_snapshot_base<S>(registry: &mut Registry, store: &Arc<S>) -> Result<(), CodedError>
where
    S: ProjectRepository + CodeIndex + 'static,
{
    add(
        registry,
        SnapshotsResolveBase {
            ports: Arc::new(BasePorts {
                projects: store.clone(),
                index: store.clone(),
            }),
        },
    )
}

/// Registers the commands of the Git history, each over the same ports.
macro_rules! add_git_commands {
    ($registry:expr, $ports:expr, $($command:ident),+) => {
        $( add($registry, $command { ports: $ports.clone() })?; )+
    };
}

/// Registers the command of the change coupling from the Git history (ADR 0263, package 4).
fn register_git_coupling<S>(
    registry: &mut Registry,
    store: &Arc<S>,
    clock: Arc<dyn Clock>,
) -> Result<(), CodedError>
where
    S: ProjectRepository + GitHistoryStore + CodeIndex + FileHistory + ReferencePlaces + 'static,
{
    let ports = GitCouplingPorts {
        projects: store.clone(),
        store: store.clone(),
        index: store.clone(),
        history: store.clone(),
        references: store.clone(),
        clock,
    };
    add(
        registry,
        GitHistoryCoupling {
            ports: Arc::new(ports),
        },
    )
}

/// Registers the commands of the Git history settings (ADR 0263).
fn register_git_history<S>(
    registry: &mut Registry,
    store: &Arc<S>,
    (clock, thresholds): (Arc<dyn Clock>, MetricThresholds),
) -> Result<(), CodedError>
where
    S: ProjectRepository + GitHistoryStore + CodeIndex + FileHistory + ReferencePlaces + 'static,
{
    register_git_coupling(registry, store, clock.clone())?;
    let ports = Arc::new(GitHistoryPorts {
        projects: store.clone(),
        store: store.clone(),
        index: store.clone(),
        clock,
        thresholds,
    });
    add_git_commands!(
        registry,
        ports,
        GitHistoryGet,
        GitHistorySet,
        GitHistoryFile,
        GitHistorySymbols,
        GitHistoryHotspots,
        GitHistoryTickets,
        GitHistoryTicket,
        GitHistoryTicketSymbols,
        GitHistoryClear
    );
    Ok(())
}

/// What one store has to give for all pages of this crate.
pub trait PageStore:
    ProjectRepository
    + FileHistory
    + CodeMapRead
    + DriftHistory
    + CodeIndex
    + GitHistoryStore
    + ReferencePlaces
    + UsageIndex
    + 'static
{
}

impl<S> PageStore for S where
    S: ProjectRepository
        + FileHistory
        + CodeMapRead
        + DriftHistory
        + CodeIndex
        + GitHistoryStore
        + ReferencePlaces
        + UsageIndex
        + 'static
{
}

/// Registers the commands of all pages of this crate over one store that implements their ports.
///
/// # Errors
///
/// A coded error if the registry refuses a command (one registered twice).
pub fn register_pages<S>(
    registry: &mut Registry,
    store: &Arc<S>,
    thresholds: MetricThresholds,
    (clock, reach): (Arc<dyn Clock>, Arc<TestReach>),
) -> Result<(), CodedError>
where
    S: PageStore,
{
    register_symbol_path(registry, store)?;
    register_hotspots(registry, hotspot_ports(store, thresholds.clone()))?;
    register_change_coupling(registry, store)?;
    register_drift(
        registry,
        DriftPorts {
            projects: store.clone(),
            history: store.clone(),
            clock: clock.clone(),
        },
    )?;
    register_history_pages(registry, store, (clock, thresholds))?;
    register_test_reach(
        registry,
        TestReachPorts {
            projects: store.clone(),
            index: store.clone(),
            reach,
        },
    )?;
    register_scan_reads(registry, store)
}

/// Registers the commands that read a snapshot for a question of the user: the places that level
/// 1 left ambiguous and a pasted stack trace (ADR 0311).
fn register_scan_reads<S>(registry: &mut Registry, store: &Arc<S>) -> Result<(), CodedError>
where
    S: PageStore,
{
    add(
        registry,
        ScansAmbiguousPlaces {
            ports: Arc::new(AmbiguousPorts {
                projects: store.clone(),
                index: store.clone(),
                places: store.clone(),
            }),
        },
    )?;
    add(
        registry,
        SymbolsTrace {
            ports: Arc::new(TracePorts {
                projects: store.clone(),
                index: store.clone(),
            }),
        },
    )
}

/// Registers the commands about snapshot bases and the Git history settings.
fn register_history_pages<S>(
    registry: &mut Registry,
    store: &Arc<S>,
    (clock, thresholds): (Arc<dyn Clock>, MetricThresholds),
) -> Result<(), CodedError>
where
    S: PageStore,
{
    register_snapshot_base(registry, store)?;
    register_git_history(registry, store, (clock, thresholds))
}

/// Registers the command that reads the Git history of a project (ADR 0263).
///
/// # Errors
///
/// A coded error if the registry refuses the command (one registered twice).
pub fn register_git_import(
    registry: &mut Registry,
    ports: Arc<GitImportPorts>,
) -> Result<(), CodedError> {
    add(registry, GitHistoryImport { ports })
}

/// Registers the command that lists the possible cycles among the modules (issue 1856).
///
/// # Errors
///
/// A coded error if the registry refuses the command (one registered twice).
pub fn register_graph_possible_cycles(
    registry: &mut Registry,
    ports: Arc<PossibleCyclesPorts>,
) -> Result<(), CodedError> {
    add(registry, GraphPossibleCycles { ports })
}

/// Registers the command that lists the possible violations of the rules (issue 1889).
///
/// # Errors
///
/// A coded error if the registry refuses the command (one registered twice).
pub fn register_rules_possible(
    registry: &mut Registry,
    ports: Arc<RulesPossiblePorts>,
) -> Result<(), CodedError> {
    add(registry, RulesPossible { ports })
}

/// Registers the command that names the main author of a file (ADR 0263, package 3d).
///
/// # Errors
///
/// A coded error if the registry refuses the command (one registered twice).
pub fn register_git_blame(
    registry: &mut Registry,
    ports: Arc<GitBlamePorts>,
) -> Result<(), CodedError> {
    add(registry, GitHistoryBlame { ports })
}

/// Registers the two commands of the knowledge distribution per module (ADR 0263, package 5).
///
/// # Errors
///
/// A coded error if the registry refuses a command (one registered twice).
pub fn register_git_knowledge(
    registry: &mut Registry,
    ports: Arc<GitKnowledgePorts>,
) -> Result<(), CodedError> {
    add(
        registry,
        GitHistoryKnowledgeRead {
            ports: Arc::clone(&ports),
        },
    )?;
    add(registry, GitHistoryKnowledge { ports })
}

/// Registers the two commands of the setting that lets agents write layers and rules (ADR 0188).
///
/// # Errors
///
/// A coded error if the registry refuses a command (one registered twice).
pub fn register_architecture(
    registry: &mut Registry,
    ports: ArchitecturePorts,
) -> Result<(), CodedError> {
    let ports = Arc::new(ports);
    add(
        registry,
        ArchitectureSettingsGet {
            ports: Arc::clone(&ports),
        },
    )?;
    add(registry, ArchitectureSettingsSet { ports })
}

/// Registers the four commands of the explanations that agents write (ADR 0292).
///
/// # Errors
///
/// A coded error if the registry refuses a command (one registered twice).
pub fn register_explain_agents(
    registry: &mut Registry,
    ports: ExplainAgentPorts,
) -> Result<(), CodedError> {
    let ports = Arc::new(ports);
    let shared = || Arc::clone(&ports);
    add(registry, ExplainAgentSettingsGet { ports: shared() })?;
    add(registry, ExplainAgentSettingsSet { ports: shared() })?;
    add(registry, ExplainAgentGet { ports: shared() })?;
    add(registry, ExplainAgentDelete { ports: shared() })
}

/// Registers the commands of the switches of the MCP tools (ADR 0295).
///
/// # Errors
///
/// A coded error if the registry refuses a command (one registered twice).
pub fn register_mcp_tools(registry: &mut Registry, ports: McpToolPorts) -> Result<(), CodedError> {
    let ports = Arc::new(ports);
    let shared = || Arc::clone(&ports);
    add(registry, McpToolsAppGet { ports: shared() })?;
    add(registry, McpToolsAppSet { ports: shared() })?;
    add(registry, McpToolsProjectGet { ports: shared() })?;
    add(registry, McpToolsProjectSet { ports: shared() })?;
    add(registry, McpToolsProjectReset { ports: shared() })
}

/// Registers one command; a command registered twice is a coded error.
fn add<C: Command>(registry: &mut Registry, command: C) -> Result<(), CodedError> {
    registry.register(command).map_err(CodedError::caused_by)
}

/// Registers the three commands of the editor keys (ADR 0261). None of them is an MCP tool.
///
/// # Errors
///
/// A coded error if the registry refuses a command (one registered twice).
pub fn register_editors(registry: &mut Registry, ports: EditorPorts) -> Result<(), CodedError> {
    let ports = Arc::new(ports);
    add(
        registry,
        EditorsPairingStart {
            ports: Arc::clone(&ports),
        },
    )?;
    add(
        registry,
        EditorsList {
            ports: Arc::clone(&ports),
        },
    )?;
    add(registry, EditorsRevoke { ports })
}

/// Registers the four read commands of the editor extension (ADR 0261). None of them is an MCP
/// tool or a CLI command.
///
/// # Errors
///
/// A coded error if the registry refuses a command (one registered twice).
pub fn register_editor_queries(
    registry: &mut Registry,
    ports: EditorQueryPorts,
) -> Result<(), CodedError> {
    let ports = Arc::new(ports);
    add(
        registry,
        EditorProjects {
            ports: Arc::clone(&ports),
        },
    )?;
    add(
        registry,
        EditorFileOverview {
            ports: Arc::clone(&ports),
        },
    )?;
    add(
        registry,
        EditorSymbolAt {
            ports: Arc::clone(&ports),
        },
    )?;
    add(registry, EditorFileFindings { ports })
}

/// Registers the command of the usage figures of the MCP log (ADR 0239).
///
/// # Errors
///
/// A coded error if the registry refuses the command (registered twice).
pub fn register_mcp_usage(
    registry: &mut Registry,
    log: Arc<dyn McpLog>,
    overview: ToolOverview,
) -> Result<(), CodedError> {
    registry
        .register(McpLogStats { log, overview })
        .map_err(CodedError::caused_by)
}

/// Registers the commands of the MCP switch and the log settings (ADR 0131, ADR 0273).
///
/// # Errors
///
/// A coded error if the registry refuses a command (registered twice).
pub fn register_mcp_settings(
    registry: &mut Registry,
    log: Arc<dyn McpLog>,
    keep: McpLogKeepSource,
) -> Result<(), CodedError> {
    registry
        .register(McpLogSettings {
            log: log.clone(),
            keep: keep.clone(),
        })
        .map_err(CodedError::caused_by)?;
    registry
        .register(McpLogSettingsSet { log, keep })
        .map_err(CodedError::caused_by)
}

/// Registers the command of the stored answer of a call of the MCP log (ADR 0273).
///
/// # Errors
///
/// A coded error if the registry refuses the command (registered twice).
pub fn register_mcp_answer(
    registry: &mut Registry,
    log: Arc<dyn McpLog>,
) -> Result<(), CodedError> {
    registry
        .register(McpLogAnswer { log })
        .map_err(CodedError::caused_by)
}

/// Registers the command of the setup help for agents (ADR 0248).
///
/// # Errors
///
/// A coded error if the registry refuses the command (registered twice).
pub fn register_agent_setup(registry: &mut Registry) -> Result<(), CodedError> {
    add(registry, AgentSetupGet)
}

/// How `projects.browse` turns a typed source into a real one, and how it finds the source of a
/// main project that is browsed again.
pub type BrowseSources = (Arc<dyn BrowseSource>, Arc<dyn MainSources>);

/// Registers the command that looks into a folder for sub projects (ADR 0256). `max_entries` is
/// the most sub paths of one call (`scan.max_scope_entries`).
///
/// # Errors
///
/// A coded error if the registry refuses the command (registered twice).
pub fn register_browse(
    registry: &mut Registry,
    (browser, git, sources): (Arc<dyn FolderBrowser>, Arc<dyn GitBrowser>, BrowseSources),
    max_entries: u32,
) -> Result<(), CodedError> {
    let jobs = Arc::new(BrowseJobs::default());
    registry
        .register(BrowseProject {
            browser,
            git,
            source: sources.0,
            mains: sources.1,
            max_entries,
            jobs: Arc::clone(&jobs),
        })
        .map_err(CodedError::caused_by)?;
    registry
        .register(CancelBrowse { jobs })
        .map_err(CodedError::caused_by)
}

/// Registers the command that takes the project file of a repository over (ADR 0255).
///
/// # Errors
///
/// A coded error if the registry refuses the command (registered twice).
pub fn register_repo_file(
    registry: &mut Registry,
    adoption: Arc<dyn RepoFileAdoption>,
) -> Result<(), CodedError> {
    add(registry, AdoptRepoFile { adoption })
}

/// Registers the commands of main projects with sub projects (ADR 0256): the list, the creation
/// with the tree of the dialog and the later addition.
///
/// # Errors
///
/// A coded error if the registry refuses a command (registered twice).
pub fn register_groups(
    registry: &mut Registry,
    groups: &Arc<dyn ProjectGroups>,
    (sources, source): (Arc<dyn MainSources>, Arc<dyn BrowseSource>),
) -> Result<(), CodedError> {
    add(
        registry,
        ProjectsGroups {
            groups: Arc::clone(groups),
        },
    )?;
    add(
        registry,
        AddGroup {
            groups: Arc::clone(groups),
            source,
        },
    )?;
    add(
        registry,
        AddSubProjects {
            groups: Arc::clone(groups),
            sources,
        },
    )
}

/// Registers the command that lists what a sub project inherits from its main project (ADR 0269).
///
/// # Errors
///
/// A coded error if the registry refuses the command (registered twice).
pub fn register_instructions_inherited(
    registry: &mut Registry,
    service: Arc<InstructionService>,
    projects: Arc<dyn ProjectRepository>,
) -> Result<(), CodedError> {
    add(registry, InstructionsInherited { service, projects })
}

/// Registers the command that lists the decisions of people on proposals for instructions.
///
/// # Errors
///
/// A coded error if the registry refuses the command (registered twice).
pub fn register_instructions_decided(
    registry: &mut Registry,
    service: Arc<InstructionService>,
    projects: Arc<dyn ProjectRepository>,
) -> Result<(), CodedError> {
    add(registry, InstructionsDecided { service, projects })
}

/// Registers the command that counts the instructions that wait for a decision in every project.
///
/// # Errors
///
/// A coded error if the registry refuses the command (registered twice).
pub fn register_instructions_waiting(
    registry: &mut Registry,
    service: Arc<InstructionService>,
    catalog: Arc<dyn ProjectCatalog>,
) -> Result<(), CodedError> {
    add(registry, InstructionsWaiting { service, catalog })
}

/// Registers the command that gives a Git project another login (ADR 0267).
///
/// # Errors
///
/// A coded error if the registry refuses the command (registered twice).
pub fn register_project_login(
    registry: &mut Registry,
    ports: LoginPorts,
) -> Result<(), CodedError> {
    add(registry, SetProjectCredential::new(ports))
}
