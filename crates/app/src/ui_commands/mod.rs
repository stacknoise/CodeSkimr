//! The commands the browser UI calls over REST, registered once in the registry and exposed in
//! the server (blueprint 10.1). The scan runs on the thread of the call; the server runs every
//! command on its blocking pool, and progress reaches the UI through the event bus.

mod alerts;
mod annotation_wire;
mod annotations;
#[cfg(test)]
mod annotations_tests;
mod bridges;
mod bridges_edit;
#[cfg(test)]
mod bridges_edit_tests;
mod bridges_suggest;
#[cfg(test)]
mod bridges_suggest_tests;
#[cfg(test)]
mod bridges_tests;
mod consts;
mod conventions;
mod conventions_baseline;
mod conventions_baseline_edit;
mod conventions_export;
mod conventions_rules;
#[cfg(test)]
mod conventions_rules_tests;
mod conventions_specs;
#[cfg(test)]
mod conventions_tests;
mod credential_login;
#[cfg(test)]
mod credential_login_tests;
mod credentials;
#[cfg(test)]
mod credentials_tests;
mod database_sizes;
#[cfg(test)]
mod database_sizes_tests;
mod explain_ai_cache;
mod explain_ai_inflight;
mod explain_ai_settings;
#[cfg(test)]
mod explain_ai_settings_tests;
mod explorer;
#[cfg(test)]
mod explorer_tests;
mod export;
#[cfg(test)]
mod export_tests;
mod graph;
mod graph_files;
mod graph_focus;
mod graph_module_places;
mod graph_modules;
mod graph_types;
mod graph_wrap;
mod highlight;
mod indexers;
mod instructions;
mod instructions_files;
#[cfg(test)]
mod instructions_files_tests;
mod instructions_limits;
mod instructions_place;
#[cfg(test)]
mod instructions_tests;
mod instructions_transfer;
mod instructions_wire;
mod jobs;
mod layers;
mod layers_suggest;
#[cfg(test)]
mod layers_tests;
mod level2;
mod level2_revoke;
mod locate;
#[cfg(test)]
mod locate_tests;
mod log;
mod lookup;
#[cfg(test)]
mod lookup_tests;
mod mcp_log;
mod patterns;
#[cfg(test)]
mod patterns_tests;
mod person;
use person::AuthMe;
pub(crate) use person::current_person;
#[cfg(test)]
pub(crate) use person::person_name;
mod code_map;
mod hotspots;
#[cfg(test)]
mod person_tests;
mod preferences;
mod project_file_open;
#[cfg(test)]
mod project_file_open_tests;
mod projects;
mod projects_compact;
mod projects_pick;
#[cfg(test)]
mod projects_pick_tests;
mod projects_remove;
#[cfg(test)]
mod projects_remove_tests;
mod projects_rename;
#[cfg(test)]
mod projects_rename_tests;
#[cfg(test)]
mod projects_tests;
mod rating;
mod rename_preview;
mod retention;
#[cfg(test)]
mod retention_tests;
mod rules;
mod rules_baseline;
#[cfg(test)]
mod rules_baseline_tests;
mod rules_coverage;
mod rules_edit;
#[cfg(test)]
mod rules_edit_tests;
mod rules_symbols;
#[cfg(test)]
mod rules_tests;
mod scans;
#[cfg(test)]
mod scans_compare_tests;
#[cfg(test)]
mod scans_tests;
mod scope;
#[cfg(test)]
mod scope_tests;
mod search;
mod settings;
mod settings_preview;
#[cfg(test)]
mod settings_preview_tests;
#[cfg(test)]
mod settings_tests;
mod snapshots;
#[cfg(test)]
mod snapshots_tests;
mod source;
mod stats;
mod stats_sort;
#[cfg(test)]
mod stats_sort_tests;
#[cfg(test)]
mod stats_tests;
mod status;
mod symbol;
mod symbol_compare;
#[cfg(test)]
mod symbol_compare_tests;
mod symbol_explain;
mod symbol_explain_ai;
#[cfg(test)]
mod symbol_explain_ai_tests;
#[cfg(test)]
mod symbol_explain_tests;
mod symbol_sequence;
#[cfg(test)]
mod symbol_sequence_tests;
mod syntax_errors;
#[cfg(test)]
mod syntax_errors_tests;
mod temp_file;
mod test_reach;
#[cfg(test)]
mod test_reach_tests;
#[cfg(test)]
pub(crate) mod tests;
mod tracked;
mod ui_settings;
mod unused_keep;
#[cfg(test)]
mod unused_keep_tests;
mod usages;
mod usages_code;
#[cfg(test)]
mod xaml_tests;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use codeskimr_application::annotations::AnnotationWrites;
use codeskimr_application::config::{Config, Graph, MetricThresholds};
use codeskimr_application::error::CodedError;
use codeskimr_application::events::EventBus;
use codeskimr_application::level2::ConfirmationDesk;
use codeskimr_application::ports::{IndexRunner, ProjectToolCheck};
use codeskimr_application::registry::{Command, Registry};
use codeskimr_application::test_reach::TestReach;
use codeskimr_cli::GlobalOptions;
use codeskimr_domain::{Author, LanguageId, Principal};
use codeskimr_explain_ai::AiProviders;
use codeskimr_i18n::Messages;
use codeskimr_parsing::{
    Blake3Digest, LanguagePacks, PackPatternLanguages, TreeSitterFlowReader, TreeSitterHighlighter,
};
use codeskimr_server::CommandApi;
use codeskimr_source::{FolderMentions, FolderText};

pub(crate) use status::{mark_ready, mark_started};

use crate::bridge_links::StoredBridges;
use crate::clock::SystemClock;
use crate::file_opener::SystemOpener;
use crate::folder_dialog::{FolderPicker, SystemPicker};
use crate::job_mirror::now_ms;
use crate::level2_runs::Level2Runs;
use crate::locations::Locations;
use crate::login_jobs::LoginJobs;
use crate::running::RunningScans;
use crate::scan::BrowserRun;
use crate::scan_compare;
use crate::ui_settings::UiSettingsFile;
use crate::wiring::{Secrets, index_runner, indexer_check, tool_checker};
pub(crate) use alerts::{
    AlertListInput, AlertListOut, AlertsDismiss, AlertsDismissAll, AlertsList, DismissAllInput,
    DismissInput, Dismissed,
};
pub(crate) use annotation_wire::{AlertOut, AnnotationOut, Nullable, PageOut, TargetIn};
pub(crate) use annotations::{
    AnnotationPorts, AnnotationsDelete, AnnotationsList, AnnotationsUpdate, AnyKind, Create,
    CreateInput, DeleteInput, ListInput, UpdateInput,
};
use annotations::{AnnotationsSummary, CriticalMark, NoteKind, TaskKind};
use bridges::BridgesShow;
pub(crate) use bridges::bridges_answer;
use bridges_edit::{BridgesPreview, BridgesSet};
use bridges_suggest::BridgesSuggest;
use code_map::StatsCodeMap;
use codeskimr_application::activity::Activity;
use codeskimr_application::bridge_uses::ProjectBridges;
use codeskimr_storage::SqliteStore;
#[cfg(test)]
pub(crate) use consts::PREFERENCES_FILE;
use conventions::{ConventionsCheck, ConventionsPorts, Runs};
use conventions_baseline::ConventionsBaseline;
use conventions_baseline_edit::{ConventionsBaselineEdit, ConventionsBaselineEntries};
use conventions_export::{ConventionsMarkdown, ConventionsSarif, ExportPorts};
use conventions_rules::{ConventionsPreview, ConventionsRules, ConventionsSet};
use credential_login::{CancelLogin, ListLogins, StartLogin};
use credentials::{DeleteCredential, ListCredentials, SetCredential};
use database_sizes::ProjectsDatabaseSizes;
pub(crate) use database_sizes::database_sizes_answer;
use explain_ai_cache::AiCache;
use explain_ai_inflight::AiInflight;
use explain_ai_settings::{
    AiSettingsFile, AiSetup, ExplainAiCacheClear, ExplainAiKeyDelete, ExplainAiKeySet,
    ExplainAiSave, ExplainAiStatus,
};
use explorer::{ExplorerOutline, ExplorerPorts};
pub(crate) use export::{ExportInput, HtmlExport};
use graph::{GraphLayers, GraphPorts};
use graph_files::GraphFiles;
use graph_module_places::GraphModulePlaces;
use graph_modules::GraphModules;
use highlight::CodeHighlight;
use hotspots::{HotspotPorts, StatsHotspotSeries, StatsHotspots};
use indexers::ListIndexers;
pub(crate) use instructions::{
    GetInput, GetOut, InstructionPorts, InstructionsGet, InstructionsList,
    ListInput as InstructionListInput, ListOut as InstructionListOut,
};
use instructions::{
    InstructionsApprove, InstructionsDelete, InstructionsReject, InstructionsSettingsGet,
    InstructionsSettingsSet, InstructionsWrite,
};
use instructions_limits::InstructionsLimits;
use instructions_place::InstructionsForPlace;
use instructions_transfer::{InstructionsExport, InstructionsFiles, InstructionsImport};
pub(crate) use instructions_wire::InstructionOut;
use jobs::{JobsCancel, JobsClear, JobsList};
use layers::{LayersGet, LayersSet};
use layers_suggest::LayersSuggest;
pub(crate) use layers_suggest::{ConsoleSuggest, suggest_in_console};
use level2::Level2StatusCommand;
pub(crate) use level2::{Window, confirmation_desk};
use level2_revoke::Level2Revoke;
use locate::ExplorerLocate;
use log::{LogClear, LogOpenFolder, LogPorts, LogSetLevel, LogStatusCommand, LogTail};
use lookup::{LookupTools, SearchConstants, SearchSimilar};
use mcp_log::{McpLogClear, McpLogExport, McpLogList, McpLogSettings, McpLogSettingsSet};
use patterns::PatternsFind;
use preferences::{GetPreferences, PreferencesFile, SetPreferences};
use project_file_open::ProjectFileOpen;
use projects::{AddProject, CancelScan, CheckTools, ListProjects, RescanProject};
use projects_compact::ProjectsCompact;
pub(crate) use projects_compact::compact_in_console;
use projects_pick::{FolderDialogInfo, PickFolder};
use projects_remove::RemoveProject;
use projects_rename::{RenameProject, SuggestName};
use rename_preview::{RenamePreviewCommand, RenamePreviewPorts};
use retention::{RetentionGet, RetentionSet, RetentionSetRecent};
pub(crate) use retention::{RetentionLimits, RetentionPorts, console_retention};
pub(crate) use rules::hold;
use rules::{RulesHold, RulesShow};
use rules_baseline::{RulesBaselineEdit, RulesBaselineEntries};
use rules_coverage::RulesCoverage;
use rules_edit::{RulesPreview, RulesSet};
use scans::{
    ComparePorts, MarkdownPorts, ScanListPorts, ScansCompare, ScansImpact, ScansImpactMarkdown,
    ScansList, ScansMetrics, ScansMetricsMarkdown,
};
pub(crate) use scope::{
    GetInput as ScopeGetInput, ScopeAnswer, ScopeGet, ScopeInspect, ScopeSet,
    SetInput as ScopeSetInput,
};
use search::{SearchPorts, SearchQuery};
use settings::EffectiveSettings;
use settings_preview::SettingsListPreview;
use snapshots::{SnapshotListPorts, SnapshotsList};
use source::ExplorerSource;
use stats::{StatsOverview, StatsPorts, StatsRanking};
use status::{BudgetTargets, StatusInfo};
use symbol::ExplorerSymbol;
pub(crate) use symbol_compare::{CompareSymbolsInput, SideInput};
use symbol_compare::{SymbolCompare, SymbolComparePorts};
pub(crate) use symbol_explain::{ExplainInput, ExplainMode};
use symbol_explain::{SymbolExplain, SymbolExplainPorts};
use symbol_explain_ai::{SymbolExplainAi, SymbolExplainAiPorts};
use symbol_sequence::SymbolSequence;
use syntax_errors::ScansSyntaxErrors;
pub(crate) use syntax_errors::syntax_errors_answer;
use test_reach::{TestReachPorts, TestsForSymbol, TestsUntested};
use ui_settings::{GetUiSettings, SetIndexerMemory, SetSettingValue};
use unused_keep::{UnusedKeep, UnusedLift};
use usages::{UsagesPorts, UsagesQuery};
use usages_code::UsagesCode;

/// What every command of the UI needs to scan: the command line, the folders and the event bus.
pub struct Context {
    global: GlobalOptions,
    locations: Locations,
    events: EventBus,
    secrets: Arc<Secrets>,
    logins: Arc<LoginJobs>,
    tools: Arc<dyn ProjectToolCheck>,
    running: RunningScans,
    level2_runs: Level2Runs,
    registration: Mutex<()>,
    tiers: OnceLock<BTreeMap<String, &'static str>>,
}

impl Context {
    /// What a scan from the browser needs: the mark that the project is being scanned, the
    /// registry of level 2 runs and whether the caller wants level 2 (it does unless it said
    /// `false`).
    ///
    /// # Errors
    /// `PRJ-302` or `PRJ-501` as [`RunningScans::start`].
    fn browser_run(
        &self,
        id: codeskimr_domain::ProjectId,
        (level2, language): (Option<bool>, Option<LanguageId>),
    ) -> Result<BrowserRun, CodedError> {
        let guard = self.running.start_scan(id)?;
        let running = self.running.clone();
        Ok(BrowserRun {
            level2: level2.unwrap_or(true),
            language,
            on_token: Box::new(move |token| running.attach(id, token)),
            guard,
            runs: self.level2_runs.clone(),
        })
    }

    /// The tier of a language pack, `full` or `basic`; `None` if no installed pack has that id (or
    /// the packs cannot be read, which the scan reports on its own).
    fn tier_of(&self, language: &str) -> Option<&'static str> {
        if self.tiers.get().is_none() {
            // Only a table that was read is kept: a folder that is not there yet is tried again
            // at the next call, not for the lifetime of the server.
            let found = codeskimr_parsing::tiers(&self.locations.languages_dir).ok()?;
            let table = found
                .into_iter()
                .map(|(id, tier)| (id, tier.label()))
                .collect();
            return self.tiers.get_or_init(|| table).get(language).copied();
        }
        self.tiers.get()?.get(language).copied()
    }

    /// Held while a source is registered, so two adds of the same new source cannot both pick
    /// the next project id.
    fn registering(&self) -> MutexGuard<'_, ()> {
        self.registration
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

/// Registers the commands and exposes them over REST.
///
/// # Errors
/// A coded failure of the configuration or of opening the database; `APP-901` if the wiring is
/// wrong (a command registered twice).
#[cfg(test)]
pub fn command_api(
    global: &GlobalOptions,
    locations: &Locations,
    events: EventBus,
    secrets: Arc<Secrets>,
) -> Result<CommandApi, CodedError> {
    command_api_probing(
        global,
        locations,
        (events, secrets),
        (None, RunningScans::default()),
    )
}

/// A window that never opens anything and says the system has none: what the tests use in place
/// of the real adapter, so that no test can open a window.
#[cfg(test)]
pub(crate) struct NoWindow;

#[cfg(test)]
impl codeskimr_application::ports::ConfirmationWindow for NoWindow {
    fn open(
        &self,
        _project: codeskimr_domain::ProjectId,
    ) -> Result<codeskimr_application::ports::WindowOutcome, CodedError> {
        Ok(codeskimr_application::ports::WindowOutcome::Unavailable)
    }
}

/// Like [`command_api`], but the tools are started through `runner` instead of as real processes
/// (tests use this to say which tools exist).
///
/// # Errors
/// The same as [`command_api`].
#[cfg(test)]
pub fn command_api_probing(
    global: &GlobalOptions,
    locations: &Locations,
    secrets: (EventBus, Arc<Secrets>),
    run: (Option<Arc<dyn IndexRunner>>, RunningScans),
) -> Result<CommandApi, CodedError> {
    command_api_with_catalog(global, locations, secrets, run).map(|(api, _catalog)| api)
}

/// [`command_api_probing`] that also gives back the catalog it opened, for a test server that
/// changes the data besides the commands (the end-to-end server removes the projects between two
/// screens).
#[cfg(test)]
pub fn command_api_with_catalog(
    global: &GlobalOptions,
    locations: &Locations,
    (events, secrets): (EventBus, Arc<Secrets>),
    run: (Option<Arc<dyn IndexRunner>>, RunningScans),
) -> Result<(CommandApi, Arc<SqliteStore>), CodedError> {
    let config = crate::config_files::load(locations, global, None)?;
    let catalog = crate::wiring::open_store(locations, &config)?;
    let window = Window {
        port: Arc::new(NoWindow),
        launch: codeskimr_application::level2::Launch::Copy,
    };
    command_api_over(
        &catalog,
        &config,
        (global, locations),
        (events, secrets),
        (run, window),
    )
    .map(|(api, _desk)| (api, catalog))
}

/// Like [`command_api_probing`], but over a `catalog` that the caller opened, so that the MCP
/// service can use the same store (#358). Besides the commands it returns the desk of the level 2
/// confirmation, which the server needs for the route that opens the window; `window` is the
/// adapter of that window and what its system can do.
///
/// # Errors
/// The same as [`command_api`], without the opening of the database.
pub fn command_api_over(
    catalog: &Arc<SqliteStore>,
    config: &Config,
    (global, locations): (&GlobalOptions, &Locations),
    (events, secrets): (EventBus, Arc<Secrets>),
    ((runner, running), window): ((Option<Arc<dyn IndexRunner>>, RunningScans), Window),
) -> Result<(CommandApi, Arc<ConfirmationDesk>), CodedError> {
    let runner = runner.unwrap_or_else(|| index_runner(locations, &config.level2));
    let indexers = indexer_check(locations, runner.clone())?;
    let tools = tool_checker(catalog, (locations, runner))?;
    let context = Arc::new(Context {
        global: global.clone(),
        locations: locations.clone(),
        events,
        secrets,
        logins: LoginJobs::new(),
        tools: tools.clone(),
        running,
        level2_runs: Level2Runs::default(),
        registration: Mutex::new(()),
        tiers: OnceLock::new(),
    });
    let mut registry = Registry::new();
    register_projects(&mut registry, catalog, (&context, config))?;
    add(&mut registry, CheckTools { tools })?;
    add(&mut registry, ListIndexers { indexers })?;
    register_credentials(&mut registry, catalog, &context)?;
    register_lookup(
        &mut registry,
        (catalog, config),
        (locations, &context.secrets),
    )?;
    register_notes(&mut registry, (catalog, config), &context.events)?;
    register_views(
        &mut registry,
        (catalog, &context),
        config,
        (global, locations),
    )?;
    let desk = confirmation_desk(catalog, config, (global, locations), window);
    register_level2(&mut registry, catalog, &desk)?;
    let mut api = CommandApi::new(Arc::new(registry));
    expose_all(&mut api)?;
    Ok((api, desk))
}

/// The list of the retained scans and the commands of the number of scans a project keeps
/// (ADR 0133).
fn register_retention(
    registry: &mut Registry,
    catalog: &Arc<SqliteStore>,
    config: &Config,
) -> Result<(), CodedError> {
    let retention = Arc::new(RetentionPorts {
        projects: catalog.clone(),
        store: catalog.clone(),
        index: catalog.clone(),
        limits: RetentionLimits::of(config),
    });
    add(
        registry,
        ScansList {
            ports: Arc::new(ScanListPorts {
                projects: catalog.clone(),
                index: catalog.clone(),
                retention: retention.clone(),
            }),
        },
    )?;
    add(
        registry,
        SnapshotsList {
            ports: Arc::new(SnapshotListPorts {
                projects: catalog.clone(),
                index: catalog.clone(),
            }),
        },
    )?;
    add(
        registry,
        RetentionGet {
            ports: retention.clone(),
        },
    )?;
    add(
        registry,
        RetentionSet {
            ports: retention.clone(),
        },
    )?;
    add(registry, RetentionSetRecent { ports: retention })
}

/// Registers the commands that read the index and the settings: search, usages, graph, status,
/// explorer, preferences and export.
fn register_views(
    registry: &mut Registry,
    (catalog, context): (&Arc<SqliteStore>, &Context),
    config: &Config,
    (global, locations): (&GlobalOptions, &Locations),
) -> Result<(), CodedError> {
    let activity = &job_list(context);
    crate::sweep_jobs::show_sweeps(catalog, activity.clone());
    register_search(registry, catalog)?;
    register_usages(registry, catalog, config.mcp.max_depth)?;
    add(
        registry,
        RenamePreviewCommand {
            ports: rename_preview_ports(catalog, config),
        },
    )?;
    register_graph(registry, catalog, config.graph.clone())?;
    register_stats(registry, catalog, config, activity)?;
    register_retention(registry, catalog, config)?;
    register_compare(registry, catalog, (config, locations))?;
    register_status(registry, (catalog, activity), config)?;
    register_mcp_log(registry, catalog)?;
    register_explorer(
        registry,
        catalog,
        (config.metrics.clone(), config.scan.excluded_folders.clone()),
        (locations, activity),
    )?;
    register_symbol_tools(registry, (catalog, context), (config, locations), activity)?;
    register_preferences(registry, locations)?;
    register_ui_settings(registry, (locations, global))?;
    register_log(registry, locations)?;
    register_conventions(registry, catalog, (global, locations))?;
    add(registry, effective_settings(locations, global)?)?;
    add(
        registry,
        export_command(catalog, config, locations).shown_in(activity.clone()),
    )
}

/// Registers the commands that compare and explain a symbol (with or without the AI).
fn register_symbol_tools(
    registry: &mut Registry,
    (catalog, context): (&Arc<SqliteStore>, &Context),
    (config, locations): (&Config, &Locations),
    activity: &Activity,
) -> Result<(), CodedError> {
    register_symbol_compare(registry, catalog, config, locations)?;
    register_symbol_explain(registry, catalog, config, locations)?;
    register_symbol_explain_ai(
        registry,
        catalog,
        (config, locations),
        (&context.secrets, activity),
    )
}

/// Registers the two commands that give the result of the check as Markdown and as SARIF.
fn register_exports(
    registry: &mut Registry,
    checks: &Arc<ConventionsPorts>,
    locations: &Locations,
) -> Result<(), CodedError> {
    let export = Arc::new(ExportPorts {
        checks: Arc::clone(checks),
        messages: Messages::load().map_err(CodedError::caused_by)?,
        preferences: PreferencesFile::in_dir(&locations.data_dir),
    });
    add(
        registry,
        ConventionsMarkdown {
            ports: Arc::clone(&export),
        },
    )?;
    add(registry, ConventionsSarif { ports: export })
}

/// Registers the check of the conventions of a project.
fn register_conventions(
    registry: &mut Registry,
    catalog: &Arc<SqliteStore>,
    (global, locations): (&GlobalOptions, &Locations),
) -> Result<(), CodedError> {
    let ports = Arc::new(ConventionsPorts {
        projects: catalog.clone(),
        index: catalog.clone(),
        global: global.clone(),
        locations: locations.clone(),
        running: Runs::default(),
    });
    add(
        registry,
        ConventionsCheck {
            ports: Arc::clone(&ports),
        },
    )?;
    register_exports(registry, &ports, locations)?;
    add(
        registry,
        ConventionsRules {
            ports: Arc::clone(&ports),
        },
    )?;
    add(
        registry,
        ConventionsSet {
            ports: Arc::clone(&ports),
        },
    )?;
    register_baseline(registry, &ports)?;
    add(registry, ConventionsPreview { ports })
}

/// Registers the commands of the baseline of known findings (ADR 0142, ADR 0176).
fn register_baseline(
    registry: &mut Registry,
    ports: &Arc<ConventionsPorts>,
) -> Result<(), CodedError> {
    add(
        registry,
        ConventionsBaseline {
            ports: Arc::clone(ports),
        },
    )?;
    add(
        registry,
        ConventionsBaselineEntries {
            ports: Arc::clone(ports),
        },
    )?;
    add(
        registry,
        ConventionsBaselineEdit {
            ports: Arc::clone(ports),
        },
    )
}

/// The list of the jobs of this process: it follows the events of the scans and shows them.
fn job_list(context: &Context) -> Activity {
    let activity = Activity::new(context.events.clone(), now_ms);
    activity.follow(&context.events);
    context.running.show_in(activity.clone());
    activity
}

/// Registers the commands of the MCP log and the MCP switch (ADR 0131).
fn register_mcp_log(registry: &mut Registry, catalog: &Arc<SqliteStore>) -> Result<(), CodedError> {
    add(
        registry,
        McpLogList {
            log: catalog.clone(),
        },
    )?;
    add(
        registry,
        McpLogExport {
            log: catalog.clone(),
        },
    )?;
    add(
        registry,
        McpLogClear {
            log: catalog.clone(),
        },
    )?;
    add(
        registry,
        McpLogSettings {
            log: catalog.clone(),
        },
    )?;
    add(
        registry,
        McpLogSettingsSet {
            log: catalog.clone(),
        },
    )
}

/// Registers the command of the status bar and the three of the list of jobs.
fn register_status(
    registry: &mut Registry,
    (catalog, activity): (&Arc<SqliteStore>, &Activity),
    config: &Config,
) -> Result<(), CodedError> {
    add(registry, status_info(config))?;
    add(registry, AuthMe)?;
    add(
        registry,
        JobsList {
            register: catalog.clone(),
            activity: activity.clone(),
        },
    )?;
    add(
        registry,
        JobsCancel {
            register: catalog.clone(),
            activity: activity.clone(),
        },
    )?;
    add(
        registry,
        JobsClear {
            activity: activity.clone(),
        },
    )
}

/// Registers the commands that compare two scans: the plain comparison, the impact and the impact
/// as Markdown.
fn register_compare(
    registry: &mut Registry,
    catalog: &Arc<SqliteStore>,
    (config, locations): (&Config, &Locations),
) -> Result<(), CodedError> {
    let ports = Arc::new(ComparePorts {
        projects: catalog.clone(),
        comparer: Arc::new(scan_compare::comparer(catalog, config)),
    });
    add(
        registry,
        ScansCompare {
            ports: Arc::clone(&ports),
        },
    )?;
    add(
        registry,
        ScansImpact {
            ports: Arc::clone(&ports),
        },
    )?;
    add(
        registry,
        ScansMetrics {
            ports: Arc::clone(&ports),
        },
    )?;
    let markdown = Arc::new(MarkdownPorts {
        compare: ports,
        messages: Messages::load().map_err(CodedError::caused_by)?,
        preferences: PreferencesFile::in_dir(&locations.data_dir),
    });
    add(
        registry,
        ScansImpactMarkdown {
            ports: Arc::clone(&markdown),
        },
    )?;
    add(registry, ScansMetricsMarkdown { ports: markdown })
}

/// Registers the two commands of the level 2 switch (ADR 0071). Neither is an MCP tool.
fn register_level2(
    registry: &mut Registry,
    catalog: &Arc<SqliteStore>,
    desk: &Arc<ConfirmationDesk>,
) -> Result<(), CodedError> {
    add(
        registry,
        Level2StatusCommand {
            desk: Arc::clone(desk),
        },
    )?;
    add(
        registry,
        Level2Revoke {
            projects: catalog.clone(),
            store: catalog.clone(),
            desk: Arc::clone(desk),
        },
    )
}

/// What the commands of annotations and alerts work through: the store, the checks of the texts
/// against `config`, and the bus on which `AlertsChanged` goes out.
pub(crate) fn annotation_ports(
    store: &Arc<SqliteStore>,
    config: &Config,
    events: &EventBus,
) -> Result<Arc<AnnotationPorts>, CodedError> {
    let author = Author::new(current_person()).map_err(CodedError::caused_by)?;
    Ok(Arc::new(AnnotationPorts {
        store: store.clone(),
        projects: store.clone(),
        writes: AnnotationWrites {
            store: store.clone(),
            index: store.clone(),
            states: store.clone(),
            digest: Arc::new(Blake3Digest),
            clock: Arc::new(SystemClock),
            events: events.clone(),
            config: config.annotations.clone(),
            author,
        },
        config: config.annotations.clone(),
    }))
}

/// Registers the commands of annotations and alerts.
pub(crate) fn register_annotations(
    registry: &mut Registry,
    ports: &Arc<AnnotationPorts>,
) -> Result<(), CodedError> {
    let shared = || Arc::clone(ports);
    add(registry, AnnotationsList { ports: shared() })?;
    add(registry, AnnotationsSummary { ports: shared() })?;
    add(registry, Create::<AnyKind>::new(shared()))?;
    add(registry, Create::<CriticalMark>::new(shared()))?;
    add(registry, Create::<NoteKind>::new(shared()))?;
    add(registry, Create::<TaskKind>::new(shared()))?;
    add(registry, AnnotationsUpdate { ports: shared() })?;
    add(registry, AnnotationsDelete { ports: shared() })?;
    add(registry, AlertsList { ports: shared() })?;
    add(registry, AlertsDismiss { ports: shared() })?;
    add(registry, AlertsDismissAll { ports: shared() })
}

/// The commands of annotations, alerts and instructions.
fn register_notes(
    registry: &mut Registry,
    (catalog, config): (&Arc<SqliteStore>, &Config),
    events: &EventBus,
) -> Result<(), CodedError> {
    register_annotations(registry, &annotation_ports(catalog, config, events)?)?;
    register_instructions(registry, &instruction_ports(catalog))
}

/// What the commands of the instructions work through: the service that the MCP tools share, and
/// the catalog that knows the projects.
pub(crate) fn instruction_ports(store: &Arc<SqliteStore>) -> Arc<InstructionPorts> {
    Arc::new(InstructionPorts {
        service: crate::instruction_service::instruction_service(store),
        projects: store.clone(),
        person: current_person(),
    })
}

/// Registers the commands of the instructions for agents (ADR 0153).
pub(crate) fn register_instructions(
    registry: &mut Registry,
    ports: &Arc<InstructionPorts>,
) -> Result<(), CodedError> {
    let shared = || Arc::clone(ports);
    add(registry, InstructionsList { ports: shared() })?;
    add(registry, InstructionsGet { ports: shared() })?;
    add(registry, InstructionsWrite { ports: shared() })?;
    add(registry, InstructionsApprove { ports: shared() })?;
    add(registry, InstructionsReject { ports: shared() })?;
    add(registry, InstructionsDelete { ports: shared() })?;
    add(registry, InstructionsSettingsGet { ports: shared() })?;
    add(registry, InstructionsSettingsSet { ports: shared() })?;
    add(registry, InstructionsForPlace { ports: shared() })?;
    add(registry, InstructionsFiles { ports: shared() })?;
    add(registry, InstructionsLimits { ports: shared() })?;
    add(registry, InstructionsImport { ports: shared() })?;
    add(registry, InstructionsExport { ports: shared() })
}

/// The command behind the status bar, with the budgets and the worker limit of `config`.
fn status_info(config: &Config) -> StatusInfo {
    StatusInfo {
        budgets: BudgetTargets::from(&config.budgets),
        max_workers: config.scan.max_workers,
    }
}

/// The command that shows the settings in effect: read once from the same files and flags that the
/// configuration of this run came from.
fn effective_settings(
    locations: &Locations,
    global: &GlobalOptions,
) -> Result<EffectiveSettings, CodedError> {
    let layers = crate::config_files::layers(locations, global, None)?;
    EffectiveSettings::new(&layers, locations, global)
}

/// The two commands that keep theme and language in the data folder.
fn register_preferences(registry: &mut Registry, locations: &Locations) -> Result<(), CodedError> {
    let file = PreferencesFile::in_dir(&locations.data_dir);
    add(registry, GetPreferences { file: file.clone() })?;
    add(registry, SetPreferences { file })
}

/// The commands that keep the settings the UI saves in the data folder (ADR 0103, ADR 0118).
fn register_ui_settings(
    registry: &mut Registry,
    (locations, global): (&Locations, &GlobalOptions),
) -> Result<(), CodedError> {
    let file = UiSettingsFile::in_dir(&locations.data_dir);
    add(registry, GetUiSettings { file: file.clone() })?;
    add(registry, SetIndexerMemory { file: file.clone() })?;
    add(
        registry,
        SetSettingValue {
            file,
            locations: locations.clone(),
            global: global.clone(),
        },
    )
}

/// The commands of the tab Diagnosis: the log level and the log file in the data folder (ADR 0115).
fn register_log(registry: &mut Registry, locations: &Locations) -> Result<(), CodedError> {
    crate::log_control::attach_file(&locations.data_dir);
    let ports = Arc::new(LogPorts {
        opener: Arc::new(SystemOpener),
    });
    add(
        registry,
        LogStatusCommand {
            ports: ports.clone(),
        },
    )?;
    add(
        registry,
        LogSetLevel {
            ports: ports.clone(),
        },
    )?;
    add(registry, LogTail)?;
    add(
        registry,
        LogClear {
            ports: ports.clone(),
        },
    )?;
    add(registry, LogOpenFolder { ports })
}

/// Registers one command, with the registry's refusal as a coded failure.
fn add<C: Command>(registry: &mut Registry, command: C) -> Result<(), CodedError> {
    registry.register(command).map_err(CodedError::caused_by)
}

/// The commands that read or write the project file: layers, rules and the exception list.
fn expose_project_file(api: &mut CommandApi) -> Result<(), CodedError> {
    api.expose::<LayersGet>()?;
    api.expose::<LayersSet>()?;
    api.expose::<LayersSuggest>()?;
    api.expose::<RulesShow>()?;
    api.expose::<RulesCoverage>()?;
    api.expose::<RulesHold>()?;
    api.expose::<RulesBaselineEntries>()?;
    api.expose::<RulesBaselineEdit>()?;
    api.expose::<RulesSet>()?;
    api.expose::<ConventionsCheck>()?;
    api.expose::<ConventionsMarkdown>()?;
    api.expose::<ConventionsSarif>()?;
    api.expose::<ConventionsRules>()?;
    api.expose::<ConventionsSet>()?;
    api.expose::<ConventionsBaseline>()?;
    api.expose::<ConventionsBaselineEntries>()?;
    api.expose::<ConventionsBaselineEdit>()?;
    api.expose::<ConventionsPreview>()?;
    api.expose::<RulesPreview>()?;
    api.expose::<ProjectFileOpen>()?;
    api.expose::<UnusedKeep>()?;
    api.expose::<UnusedLift>()?;
    Ok(())
}

/// The commands of the log.
fn expose_log(api: &mut CommandApi) -> Result<(), CodedError> {
    api.expose::<LogStatusCommand>()?;
    api.expose::<LogSetLevel>()?;
    api.expose::<LogTail>()?;
    api.expose::<LogClear>()?;
    api.expose::<LogOpenFolder>()?;
    Ok(())
}

/// Makes the commands of the saved preferences and settings reachable over REST.
/// The credential commands, with the sign-in with a device code.
fn expose_credentials(api: &mut CommandApi) -> Result<(), CodedError> {
    api.expose::<ListCredentials>()?;
    api.expose::<SetCredential>()?;
    api.expose::<DeleteCredential>()?;
    api.expose::<StartLogin>()?;
    api.expose::<ListLogins>()?;
    api.expose::<CancelLogin>()
}

fn expose_settings(api: &mut CommandApi) -> Result<(), CodedError> {
    api.expose::<GetPreferences>()?;
    api.expose::<SetPreferences>()?;
    api.expose::<GetUiSettings>()?;
    api.expose::<SetIndexerMemory>()?;
    api.expose::<SetSettingValue>()?;
    api.expose::<EffectiveSettings>()?;
    Ok(())
}

/// Makes the commands of the bridge rules reachable over REST.
fn expose_bridges(api: &mut CommandApi) -> Result<(), CodedError> {
    api.expose::<BridgesShow>()?;
    api.expose::<BridgesSet>()?;
    api.expose::<BridgesPreview>()?;
    api.expose::<BridgesSuggest>()
}

/// The commands about the file of a project: shrinking it and the number of scans it keeps.
fn expose_database(api: &mut CommandApi) -> Result<(), CodedError> {
    api.expose::<ProjectsCompact>()?;
    api.expose::<RetentionGet>()?;
    api.expose::<RetentionSet>()?;
    api.expose::<RetentionSetRecent>()?;
    Ok(())
}

/// Makes every registered command of the UI reachable over REST.
fn expose_all(api: &mut CommandApi) -> Result<(), CodedError> {
    api.expose::<ListProjects>()?;
    api.expose::<ScansSyntaxErrors>()?;
    api.expose::<PatternsFind>()?;
    api.expose::<ProjectsDatabaseSizes>()?;
    expose_database(api)?;
    expose_bridges(api)?;
    api.expose::<AddProject>()?;
    api.expose::<RescanProject>()?;
    api.expose::<RemoveProject>()?;
    api.expose::<RenameProject>()?;
    api.expose::<SuggestName>()?;
    api.expose::<ScopeGet>()?;
    api.expose::<SettingsListPreview>()?;
    api.expose::<ScopeInspect>()?;
    api.expose::<ScopeSet>()?;
    api.expose::<FolderDialogInfo>()?;
    api.expose::<PickFolder>()?;
    api.expose::<CheckTools>()?;
    api.expose::<ListIndexers>()?;
    api.expose::<Level2StatusCommand>()?;
    api.expose::<Level2Revoke>()?;
    api.expose::<CancelScan>()?;
    expose_credentials(api)?;
    expose_index_views(api)?;
    expose_graph(api)?;
    expose_project_file(api)?;
    api.expose::<StatusInfo>()?;
    api.expose::<AuthMe>()?;
    expose_jobs(api)?;
    expose_mcp_log(api)?;
    expose_scans(api)?;
    expose_settings(api)?;
    expose_log(api)?;
    api.expose::<HtmlExport>()?;
    expose_instructions(api)?;
    expose_annotations(api)
}

/// Makes the layers and the module map reachable over REST.
fn expose_graph(api: &mut CommandApi) -> Result<(), CodedError> {
    api.expose::<GraphLayers>()?;
    api.expose::<GraphModules>()?;
    api.expose::<GraphFiles>()?;
    api.expose::<GraphModulePlaces>()
}

/// Makes the statistics and the comparison of scans reachable over REST.
fn expose_scans(api: &mut CommandApi) -> Result<(), CodedError> {
    api.expose::<StatsOverview>()?;
    api.expose::<StatsRanking>()?;
    api.expose::<StatsHotspots>()?;
    api.expose::<StatsHotspotSeries>()?;
    api.expose::<TestsUntested>()?;
    api.expose::<TestsForSymbol>()?;
    api.expose::<StatsCodeMap>()?;
    api.expose::<ScansList>()?;
    api.expose::<SnapshotsList>()?;
    api.expose::<ScansCompare>()?;
    api.expose::<ScansMetrics>()?;
    api.expose::<ScansImpact>()?;
    api.expose::<ScansImpactMarkdown>()?;
    api.expose::<ScansMetricsMarkdown>()
}

/// Makes the commands of the MCP log reachable over REST.
fn expose_mcp_log(api: &mut CommandApi) -> Result<(), CodedError> {
    api.expose::<McpLogList>()?;
    api.expose::<McpLogExport>()?;
    api.expose::<McpLogClear>()?;
    api.expose::<McpLogSettings>()?;
    api.expose::<McpLogSettingsSet>()
}

/// Makes the commands of the list of jobs reachable over REST.
fn expose_jobs(api: &mut CommandApi) -> Result<(), CodedError> {
    api.expose::<JobsList>()?;
    api.expose::<JobsCancel>()?;
    api.expose::<JobsClear>()
}

/// Makes the commands that read the index reachable over REST: explorer, search, usages and the
/// check of a rename.
fn expose_index_views(api: &mut CommandApi) -> Result<(), CodedError> {
    api.expose::<ExplorerOutline>()?;
    api.expose::<ExplorerSymbol>()?;
    api.expose::<ExplorerLocate>()?;
    api.expose::<ExplorerSource>()?;
    api.expose::<SymbolCompare>()?;
    api.expose::<SymbolExplain>()?;
    api.expose::<SymbolExplainAi>()?;
    api.expose::<ExplainAiStatus>()?;
    api.expose::<ExplainAiSave>()?;
    api.expose::<ExplainAiKeySet>()?;
    api.expose::<ExplainAiKeyDelete>()?;
    api.expose::<ExplainAiCacheClear>()?;
    api.expose::<CodeHighlight>()?;
    api.expose::<SearchQuery>()?;
    api.expose::<SearchConstants>()?;
    api.expose::<SearchSimilar>()?;
    api.expose::<UsagesQuery>()?;
    api.expose::<SymbolSequence>()?;
    api.expose::<UsagesCode>()?;
    api.expose::<RenamePreviewCommand>()?;
    Ok(())
}

/// Makes the commands of the instructions reachable over REST.
fn expose_instructions(api: &mut CommandApi) -> Result<(), CodedError> {
    api.expose::<InstructionsList>()?;
    api.expose::<InstructionsGet>()?;
    api.expose::<InstructionsWrite>()?;
    api.expose::<InstructionsApprove>()?;
    api.expose::<InstructionsReject>()?;
    api.expose::<InstructionsDelete>()?;
    api.expose::<InstructionsSettingsGet>()?;
    api.expose::<InstructionsSettingsSet>()?;
    api.expose::<InstructionsForPlace>()?;
    api.expose::<InstructionsFiles>()?;
    api.expose::<InstructionsLimits>()?;
    api.expose::<InstructionsImport>()?;
    api.expose::<InstructionsExport>()?;
    Ok(())
}

/// Makes the commands of annotations and alerts reachable over REST.
fn expose_annotations(api: &mut CommandApi) -> Result<(), CodedError> {
    api.expose::<AnnotationsList>()?;
    api.expose::<AnnotationsSummary>()?;
    api.expose::<Create<AnyKind>>()?;
    api.expose::<Create<CriticalMark>>()?;
    api.expose::<Create<NoteKind>>()?;
    api.expose::<Create<TaskKind>>()?;
    api.expose::<AnnotationsUpdate>()?;
    api.expose::<AnnotationsDelete>()?;
    api.expose::<AlertsList>()?;
    api.expose::<AlertsDismiss>()?;
    api.expose::<AlertsDismissAll>()?;
    Ok(())
}

/// The commands about the database file of a project: its room (ADR 0125) and shrinking it
/// (ADR 0133).
fn register_database(
    registry: &mut Registry,
    catalog: &Arc<SqliteStore>,
    context: &Arc<Context>,
) -> Result<(), CodedError> {
    add(
        registry,
        ProjectsDatabaseSizes {
            catalog: catalog.clone(),
        },
    )?;
    add(
        registry,
        ProjectsCompact {
            catalog: catalog.clone(),
            context: Arc::clone(context),
        },
    )
}

// codeskimr: allow CHK-102 lists the commands of one area, one entry per command
fn register_projects(
    registry: &mut Registry,
    catalog: &Arc<SqliteStore>,
    (context, config): (&Arc<Context>, &Config),
) -> Result<(), CodedError> {
    add(
        registry,
        ListProjects {
            catalog: catalog.clone(),
            tools: Arc::clone(&context.tools),
            reports: catalog.clone(),
            context: Arc::clone(context),
        },
    )?;
    add(
        registry,
        ScansSyntaxErrors {
            catalog: catalog.clone(),
            test_names: config.conventions.test_folders.clone(),
        },
    )?;
    register_database(registry, catalog, context)?;
    add(
        registry,
        RemoveProject {
            projects: catalog.clone(),
            removal: catalog.clone(),
            context: Arc::clone(context),
        },
    )?;
    add(
        registry,
        RenameProject {
            store: catalog.clone(),
        },
    )?;
    add(registry, SuggestName)?;
    register_scope(
        registry,
        catalog,
        (config, &context.locations, &context.global),
    )?;
    register_folder_dialog(registry)?;
    register_scans(registry, catalog, context)
}

/// The command that finds the design patterns and the one that previews a list setting.
fn register_pattern_tools(
    registry: &mut Registry,
    catalog: &Arc<SqliteStore>,
    locations: &Locations,
) -> Result<(), CodedError> {
    add(
        registry,
        PatternsFind {
            projects: catalog.clone(),
            languages: Arc::new(PackPatternLanguages::new(&locations.languages_dir)),
        },
    )?;
    add(
        registry,
        SettingsListPreview {
            projects: catalog.clone(),
        },
    )
}

/// The commands of the scope of a project (ADR 0102), the one that inspects a folder before it is
/// a project (ADR 0113) and the one that finds the design patterns of a project (ADR 0152).
pub(crate) fn register_scope(
    registry: &mut Registry,
    catalog: &Arc<SqliteStore>,
    (config, locations, global): (&Config, &Locations, &GlobalOptions),
) -> Result<(), CodedError> {
    register_pattern_tools(registry, catalog, locations)?;
    add(
        registry,
        ScopeGet {
            store: catalog.clone(),
            config: config.clone(),
            locations: locations.clone(),
            global: global.clone(),
        },
    )?;
    add(
        registry,
        ScopeInspect {
            config: config.clone(),
            locations: locations.clone(),
        },
    )?;
    add(
        registry,
        ScopeSet {
            store: catalog.clone(),
            max_entries: config.scan.max_scope_entries,
        },
    )
}

// codeskimr: allow CHK-102 lists the commands of one area, one entry per command
fn register_scans(
    registry: &mut Registry,
    catalog: &Arc<SqliteStore>,
    context: &Arc<Context>,
) -> Result<(), CodedError> {
    add(
        registry,
        AddProject {
            context: Arc::clone(context),
        },
    )?;
    add(
        registry,
        RescanProject {
            catalog: catalog.clone(),
            context: Arc::clone(context),
        },
    )?;
    add(
        registry,
        CancelScan {
            context: Arc::clone(context),
        },
    )
}

/// The two commands of the "Browse" button, on the dialog of the operating system.
fn register_folder_dialog(registry: &mut Registry) -> Result<(), CodedError> {
    let picker: Arc<dyn FolderPicker> = Arc::new(SystemPicker::default());
    add(
        registry,
        FolderDialogInfo {
            picker: Arc::clone(&picker),
        },
    )?;
    add(registry, PickFolder { picker })
}

fn register_credentials(
    registry: &mut Registry,
    catalog: &Arc<SqliteStore>,
    context: &Context,
) -> Result<(), CodedError> {
    let secrets = &context.secrets;
    let list = ListCredentials {
        catalog: catalog.clone(),
        secrets: Arc::clone(secrets),
    };
    add(registry, list)?;
    add(
        registry,
        SetCredential {
            secrets: Arc::clone(secrets),
        },
    )?;
    add(
        registry,
        DeleteCredential {
            secrets: Arc::clone(secrets),
        },
    )?;
    add(
        registry,
        StartLogin {
            secrets: Arc::clone(secrets),
            logins: Arc::clone(&context.logins),
        },
    )?;
    add(
        registry,
        ListLogins {
            logins: Arc::clone(&context.logins),
        },
    )?;
    add(
        registry,
        CancelLogin {
            logins: Arc::clone(&context.logins),
        },
    )
}

/// The questions "does this exist already?" (issue #892).
fn register_lookup(
    registry: &mut Registry,
    (store, config): (&Arc<SqliteStore>, &Config),
    around: (&Locations, &Arc<Secrets>),
) -> Result<(), CodedError> {
    let tools = LookupTools::new(store, config, around);
    add(
        registry,
        SearchConstants {
            tools: Arc::clone(&tools),
        },
    )?;
    add(registry, SearchSimilar { tools })
}

fn register_search(registry: &mut Registry, store: &Arc<SqliteStore>) -> Result<(), CodedError> {
    let ports = Arc::new(SearchPorts {
        projects: store.clone(),
        index: store.clone(),
        catalog: store.clone(),
    });
    add(registry, SearchQuery { ports })
}

fn register_usages(
    registry: &mut Registry,
    store: &Arc<SqliteStore>,
    max_depth: u32,
) -> Result<(), CodedError> {
    let ports = usages_ports(store, max_depth);
    add(
        registry,
        UsagesQuery {
            ports: Arc::clone(&ports),
        },
    )?;
    add(
        registry,
        SymbolSequence {
            ports: Arc::clone(&ports),
        },
    )?;
    add(registry, UsagesCode { ports })
}

/// The command that opens the project file with the program of the system (ADR 0111).
fn register_project_file_open(
    registry: &mut Registry,
    ports: &Arc<ExplorerPorts>,
) -> Result<(), CodedError> {
    add(
        registry,
        ProjectFileOpen {
            ports: Arc::clone(ports),
            opener: Arc::new(SystemOpener),
        },
    )
}

/// The commands that change the rules of the project file (ADR 0112), count what the rules judge
/// and hold their state.
fn register_rules_edit(
    registry: &mut Registry,
    ports: &Arc<ExplorerPorts>,
) -> Result<(), CodedError> {
    add(
        registry,
        RulesSet {
            ports: Arc::clone(ports),
        },
    )?;
    add(
        registry,
        RulesPreview {
            ports: Arc::clone(ports),
        },
    )?;
    add(
        registry,
        RulesCoverage {
            ports: Arc::clone(ports),
        },
    )?;
    add(
        registry,
        RulesHold {
            ports: Arc::clone(ports),
        },
    )
}

/// The commands that change the bridge rules of the project file (ADR 0126).
fn register_bridges_edit(
    registry: &mut Registry,
    ports: &Arc<ExplorerPorts>,
) -> Result<(), CodedError> {
    add(
        registry,
        BridgesSet {
            ports: Arc::clone(ports),
        },
    )?;
    add(
        registry,
        BridgesPreview {
            ports: Arc::clone(ports),
        },
    )?;
    add(
        registry,
        BridgesSuggest {
            ports: Arc::clone(ports),
        },
    )
}

/// Registers the commands of the entries of the held state of the rules (ADR 0176).
// codeskimr: allow CHK-102 lists the commands of one area, one entry per command
fn register_held_state(
    registry: &mut Registry,
    ports: &Arc<ExplorerPorts>,
) -> Result<(), CodedError> {
    add(
        registry,
        RulesBaselineEntries {
            ports: Arc::clone(ports),
        },
    )?;
    add(
        registry,
        RulesBaselineEdit {
            ports: Arc::clone(ports),
        },
    )
}

/// The commands of the project file, see [`expose_project_file`].
fn register_project_file(
    registry: &mut Registry,
    ports: &Arc<ExplorerPorts>,
    activity: &Activity,
) -> Result<(), CodedError> {
    add(
        registry,
        LayersGet {
            ports: Arc::clone(ports),
        },
    )?;
    add(
        registry,
        LayersSet {
            ports: Arc::clone(ports),
        },
    )?;
    add(
        registry,
        RulesShow {
            ports: Arc::clone(ports),
            activity: Some(activity.clone()),
        },
    )?;
    register_held_state(registry, ports)?;
    add(
        registry,
        BridgesShow {
            ports: Arc::clone(ports),
        },
    )?;
    register_bridges_edit(registry, ports)?;
    register_project_file_open(registry, ports)?;
    register_unused_marks(registry, ports)
}

/// The commands that keep an unused symbol out of the lists or lift that again.
fn register_unused_marks(
    registry: &mut Registry,
    ports: &Arc<ExplorerPorts>,
) -> Result<(), CodedError> {
    add(
        registry,
        UnusedKeep {
            ports: Arc::clone(ports),
        },
    )?;
    add(
        registry,
        UnusedLift {
            ports: Arc::clone(ports),
        },
    )
}

fn register_graph(
    registry: &mut Registry,
    store: &Arc<SqliteStore>,
    look: Graph,
) -> Result<(), CodedError> {
    let ports = graph_ports(store, look);
    add(
        registry,
        GraphLayers {
            ports: Arc::clone(&ports),
        },
    )?;
    add(
        registry,
        GraphModules {
            ports: Arc::clone(&ports),
        },
    )?;
    add(
        registry,
        LayersSuggest {
            ports: Arc::clone(&ports),
        },
    )?;
    add(
        registry,
        GraphFiles {
            ports: Arc::clone(&ports),
        },
    )?;
    add(registry, GraphModulePlaces { ports })
}

fn register_explorer(
    registry: &mut Registry,
    store: &Arc<SqliteStore>,
    settings: (MetricThresholds, Vec<String>),
    (locations, activity): (&Locations, &Activity),
) -> Result<(), CodedError> {
    let ports = explorer_ports(store, settings, locations);
    add(
        registry,
        ExplorerOutline {
            ports: Arc::clone(&ports),
        },
    )?;
    register_project_file(registry, &ports, activity)?;
    register_rules_edit(registry, &ports)?;
    add(
        registry,
        ExplorerSource {
            ports: Arc::clone(&ports),
        },
    )?;
    add(
        registry,
        CodeHighlight {
            ports: Arc::clone(&ports),
        },
    )?;
    add(
        registry,
        ExplorerLocate {
            ports: Arc::clone(&ports),
        },
    )?;
    add(registry, ExplorerSymbol { ports })
}

/// What the comparison of two symbols reads (ADR 0154); the command and the console share it.
fn symbol_compare_ports(
    store: &Arc<SqliteStore>,
    config: &Config,
    locations: &Locations,
) -> Arc<SymbolComparePorts> {
    Arc::new(SymbolComparePorts {
        explorer: explorer_ports(
            store,
            (config.metrics.clone(), config.scan.excluded_folders.clone()),
            locations,
        ),
        similarity: store.clone(),
        max_lines: config.compare.max_lines,
    })
}

/// The answer of `codeskimr compare-symbols`: the command of the registry, asked without a
/// request (ADR 0154, console = UI).
///
/// # Errors
/// The codes of `symbols.compare`.
pub(crate) fn compare_in_console(
    (store, config, locations): (&Arc<SqliteStore>, &Config, &Locations),
    principal: Principal,
    input: &CompareSymbolsInput,
) -> Result<symbol_compare::CompareSymbolsOut, CodedError> {
    SymbolCompare {
        ports: symbol_compare_ports(store, config, locations),
    }
    .answer(principal, input)
}

/// The command that compares two symbols or places side by side (ADR 0154).
fn register_symbol_compare(
    registry: &mut Registry,
    store: &Arc<SqliteStore>,
    config: &Config,
    locations: &Locations,
) -> Result<(), CodedError> {
    add(
        registry,
        SymbolCompare {
            ports: symbol_compare_ports(store, config, locations),
        },
    )
}

/// What the explanation of a symbol reads (ADR 0158); the command and the console share it.
fn symbol_explain_ports(
    store: &Arc<SqliteStore>,
    config: &Config,
    locations: &Locations,
) -> Arc<SymbolExplainPorts> {
    Arc::new(SymbolExplainPorts {
        explorer: explorer_ports(
            store,
            (config.metrics.clone(), config.scan.excluded_folders.clone()),
            locations,
        ),
        flow: Arc::new(TreeSitterFlowReader::new(&locations.languages_dir)),
        max_nodes: config.explain.flow.max_nodes,
    })
}

/// The answer of `codeskimr explain`: the command of the registry, asked without a request
/// (ADR 0158, console = UI).
///
/// # Errors
/// The codes of `symbols.explain`.
// codeskimr: allow CHK-102 asks one command of the registry without a request, as its sibling for another command does
pub(crate) fn explain_in_console(
    (store, config, locations): (&Arc<SqliteStore>, &Config, &Locations),
    principal: Principal,
    input: &ExplainInput,
) -> Result<symbol_explain::ExplainOut, CodedError> {
    SymbolExplain {
        ports: symbol_explain_ports(store, config, locations),
    }
    .answer(principal, input)
}

/// The command that shows the flow diagram of a function (ADR 0158).
// codeskimr: allow CHK-102 registers the one command of its area, as the sibling for another command does
fn register_symbol_explain(
    registry: &mut Registry,
    store: &Arc<SqliteStore>,
    config: &Config,
    locations: &Locations,
) -> Result<(), CodedError> {
    add(
        registry,
        SymbolExplain {
            ports: symbol_explain_ports(store, config, locations),
        },
    )
}

/// The command that explains a symbol with an AI provider (ADR 0187).
// codeskimr: allow CHK-102 registers the one command of its area, as the sibling for another command does
fn register_symbol_explain_ai(
    registry: &mut Registry,
    store: &Arc<SqliteStore>,
    (config, locations): (&Config, &Locations),
    (secrets, activity): (&Arc<Secrets>, &Activity),
) -> Result<(), CodedError> {
    let cache = Arc::new(AiCache::in_dir(&locations.data_dir));
    add(
        registry,
        SymbolExplainAi {
            ports: Arc::new(SymbolExplainAiPorts {
                cache: Arc::clone(&cache),
                inflight: Arc::new(AiInflight::default()),
                activity: Some(activity.clone()),
                explain: symbol_explain_ports(store, config, locations),
                provider: Arc::new(AiProviders::new(Arc::clone(secrets))),
                settings: {
                    let file =
                        AiSettingsFile::in_dir(&locations.data_dir, config.explain.ai.clone());
                    Arc::new(move || file.current())
                },
                digest: Arc::new(Blake3Digest),
            }),
        },
    )?;
    register_explain_ai_settings(registry, (config, locations), (secrets, cache))
}

/// The commands of the screen that sets up the AI explanation (ADR 0187).
fn register_explain_ai_settings(
    registry: &mut Registry,
    (config, locations): (&Config, &Locations),
    (secrets, cache): (&Arc<Secrets>, Arc<AiCache>),
) -> Result<(), CodedError> {
    let setup = Arc::new(AiSetup {
        file: AiSettingsFile::in_dir(&locations.data_dir, config.explain.ai.clone()),
        secrets: Arc::clone(secrets),
        cache,
    });
    add(
        registry,
        ExplainAiStatus {
            setup: Arc::clone(&setup),
        },
    )?;
    add(
        registry,
        ExplainAiSave {
            setup: Arc::clone(&setup),
        },
    )?;
    add(
        registry,
        ExplainAiKeySet {
            setup: Arc::clone(&setup),
        },
    )?;
    add(
        registry,
        ExplainAiKeyDelete {
            setup: Arc::clone(&setup),
        },
    )?;
    add(registry, ExplainAiCacheClear { setup })
}

fn register_stats(
    registry: &mut Registry,
    store: &Arc<SqliteStore>,
    config: &Config,
    activity: &Activity,
) -> Result<(), CodedError> {
    let ports = Arc::new(StatsPorts {
        projects: store.clone(),
        index: store.clone(),
        statistics: store.clone(),
        thresholds: config.metrics.clone(),
        test_names: config.conventions.test_folders.clone(),
        approximate: config.ui.approximate_languages.clone(),
    });
    add(
        registry,
        StatsOverview {
            ports: Arc::clone(&ports),
            activity: Some(activity.clone()),
        },
    )?;
    add(registry, StatsRanking { ports })?;
    register_test_reach(registry, store, config)?;
    register_hotspots(registry, store, config)
}

/// The commands of the view "Tests and code" (ADR 0218).
fn register_test_reach(
    registry: &mut Registry,
    store: &Arc<SqliteStore>,
    config: &Config,
) -> Result<(), CodedError> {
    let ports = Arc::new(TestReachPorts {
        projects: store.clone(),
        index: store.clone(),
        reach: Arc::new(TestReach::new(store.clone(), config)),
    });
    add(
        registry,
        TestsUntested {
            ports: Arc::clone(&ports),
        },
    )?;
    add(registry, TestsForSymbol { ports })
}

/// The commands of the hotspots, the series of a file and the code map.
fn register_hotspots(
    registry: &mut Registry,
    store: &Arc<SqliteStore>,
    config: &Config,
) -> Result<(), CodedError> {
    let hotspots = Arc::new(HotspotPorts {
        projects: store.clone(),
        history: store.clone(),
        code_map: store.clone(),
        thresholds: config.metrics.clone(),
    });
    add(
        registry,
        StatsHotspots {
            ports: Arc::clone(&hotspots),
        },
    )?;
    add(
        registry,
        StatsHotspotSeries {
            ports: Arc::clone(&hotspots),
        },
    )?;
    add(registry, StatsCodeMap { ports: hotspots })
}

fn usages_ports(store: &Arc<SqliteStore>, max_depth: u32) -> Arc<UsagesPorts> {
    Arc::new(UsagesPorts {
        projects: store.clone(),
        index: store.clone(),
        usages: store.clone(),
        text: Arc::new(FolderText),
        reports: store.clone(),
        bridges: Arc::new(ProjectBridges::new(
            store.clone(),
            Arc::new(StoredBridges::new(store.clone())),
        )),
        max_depth,
    })
}

fn rename_preview_ports(store: &Arc<SqliteStore>, config: &Config) -> Arc<RenamePreviewPorts> {
    Arc::new(RenamePreviewPorts {
        projects: store.clone(),
        index: store.clone(),
        usages: store.clone(),
        mentions: Arc::new(FolderMentions::new(config.scan.excluded_folders.clone())),
        source: Arc::new(FolderText),
    })
}

fn graph_ports(store: &Arc<SqliteStore>, look: Graph) -> Arc<GraphPorts> {
    Arc::new(GraphPorts {
        projects: store.clone(),
        index: store.clone(),
        references: store.clone(),
        look,
    })
}

fn explorer_ports(
    store: &Arc<SqliteStore>,
    (thresholds, excluded_folders): (MetricThresholds, Vec<String>),
    locations: &Locations,
) -> Arc<ExplorerPorts> {
    Arc::new(ExplorerPorts {
        projects: store.clone(),
        index: store.clone(),
        outline: store.clone(),
        text: Arc::new(FolderText),
        highlighter: Arc::new(TreeSitterHighlighter::new(&locations.languages_dir)),
        thresholds,
        references: store.clone(),
        bridges: Arc::new(StoredBridges::new(store.clone())),
        folder_languages: folder_languages(&locations.languages_dir),
        excluded_folders,
    })
}

/// The languages whose packs show the folder of a file as the namespace of its symbols. A folder
/// of packs that cannot be read gives none: the tree then shows the namespaces of the code.
pub(super) fn folder_languages(languages_dir: &std::path::Path) -> Vec<LanguageId> {
    LanguagePacks::load(languages_dir)
        .map(|packs| {
            packs
                .iter()
                .filter(|pack| pack.namespace_from_folder())
                .map(|pack| pack.id().clone())
                .collect()
        })
        .unwrap_or_default()
}

/// The HTML export: it reads through the commands of the explorer, the usages and the map, so its
/// pages show exactly what the browser UI shows.
pub(crate) fn export_command(
    store: &Arc<SqliteStore>,
    config: &Config,
    locations: &Locations,
) -> HtmlExport {
    let explorer = explorer_ports(
        store,
        (config.metrics.clone(), config.scan.excluded_folders.clone()),
        locations,
    );
    HtmlExport::new(
        export::ExportParts {
            projects: store.clone(),
            index: store.clone(),
            outline: ExplorerOutline {
                ports: Arc::clone(&explorer),
            },
            symbol: ExplorerSymbol { ports: explorer },
            usages: UsagesQuery {
                ports: usages_ports(store, config.mcp.max_depth),
            },
            graph: GraphLayers {
                ports: graph_ports(store, config.graph.clone()),
            },
            max_references: config.export.max_references,
        },
        locations.existing_dir(&config.ui.dir),
        crate::embedded_ui::FILES,
    )
}
