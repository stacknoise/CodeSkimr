//! The tools and the context they share. Everything here is synchronous; `server` wraps it for
//! the protocol.

mod alerts;
mod annotations;
mod architecture;
mod architecture_edit;
mod bridges;
mod briefing;
mod constants;
mod context;
mod conventions;
mod coupling;
mod dependencies;
mod diff;
mod drift;
mod explanations;
mod hints;
mod hotspots;
mod instructions;
mod modules;
mod path;
mod patterns;
mod project;
mod reachable;
mod refresh;
mod reliability;
mod rename;
mod rescan;
mod resources;
mod review;
mod rules;
mod search;
mod similar;
mod switches;
pub(crate) use switches::nothing_but_the_rules;
pub use switches::older_switch_states;
mod snapshots;
mod symbol;
mod syntax_errors;
mod tests;
mod trace;
mod unused;
mod usages;
mod verify;
mod verify_attention;
mod work_plan;

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::agent_explanations::WriteRate as ExplainWriteRate;
use codeskimr_application::annotations::PageRequest;
use codeskimr_application::architecture_edit::ArchitectureEdits;
use codeskimr_application::bridges::BridgeLinks;
use codeskimr_application::compare::ScanDiffs;
use codeskimr_application::config::{KeySources, McpLimits};
use codeskimr_application::conventions::ConventionChecker;
use codeskimr_application::drift::DriftHistory;
use codeskimr_application::error::CodedError;
use codeskimr_application::instructions::InstructionService;
use codeskimr_application::ports::{
    AgentExplanationSettings, AgentExplanationStore, AgentExplanations, AnnotationStore, Clock,
    CodeIndex, FileHistory, McpToolSettings, NameMentions, PatternLanguages, ProjectCatalog,
    ProjectFreshness, ProjectKeys, ProjectRepository, ProjectScanner, ProjectToolCheck,
    ReferencePlaces, ReferenceSites, ScanReportStore, SimilarityIndex, SnippetFingerprinter,
    SourceRoots, SourceText, SymbolDetail, SymbolKey, UsageIndex,
};
use codeskimr_application::review::ReviewReaders;
use codeskimr_application::root_lookup::Layering;
use codeskimr_application::rules::RulesChecks;
use codeskimr_application::test_reach::TestReach;
use codeskimr_application::unused::UnusedSymbols;
use codeskimr_application::work_plan::WorkPlanDesk;
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{
    Principal, Project, ProjectId, QualifiedName, RiskLimits, Snapshot, SymbolId,
};
use codeskimr_i18n::Messages;
use serde::Serialize;
use serde_json::Value;

use crate::consts::{
    ARG_DEPTH, ARG_SYMBOL, CANDIDATES_MAX, MIN_LIMIT, NAME_PART_SEPARATORS, PARAM_PROJECT,
    READ_TOOL_PERMISSION,
};
use crate::error::{CodeReport, McpError};
pub use conventions::conventions_answer;
pub(crate) use refresh::{RefreshMode, RefreshReport};
pub use resources::ResourceProject;

/// Which snapshot an answer is based on and how old it is.
#[derive(Debug, Clone, Serialize)]
pub struct SnapshotInfo {
    /// Id of the snapshot.
    pub id: u64,
    /// Seconds since the snapshot was taken, zero if the clock went backwards.
    pub age_seconds: u64,
    /// Whether a file of the project folder changed, was added or went away since the scan
    /// (ADR 0232): `true` means the answer may describe code that no longer exists, `false` means
    /// the folder is as the scan saw it, `null` means that cannot be told (a Git source, a folder
    /// that cannot be read). `null` never means "current".
    pub stale: Option<bool>,
    /// The paths that differ from the snapshot, sorted and cut at a fixed number; left out if none.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub changed_files: Vec<String>,
    /// How many more paths differ than `changed_files` names; left out if none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_more: Option<u64>,
}

/// A project and its newest snapshot.
pub(crate) struct Scope {
    pub project: Project,
    pub snapshot: Snapshot,
    pub info: SnapshotInfo,
}

/// A limit after it was held to the configured range.
pub(crate) struct AppliedLimit {
    pub value: u32,
    /// The caller asked for more than the maximum.
    pub clamped: bool,
}

/// A depth after it was held to the configured range.
pub(crate) struct AppliedDepth {
    pub value: u32,
    /// The caller asked for more than the maximum.
    pub clamped: bool,
}

/// The ports the tools read through. A tool that needs a new port adds a field here, so the
/// constructor of [`Tools`] keeps its shape.
pub struct Ports {
    /// The registered projects.
    pub projects: Arc<dyn ProjectRepository>,
    /// Symbols, search and layers of the newest snapshots.
    pub index: Arc<dyn CodeIndex>,
    /// Usages and impact (the reverse index).
    pub usages: Arc<dyn UsageIndex>,
    /// The stored fingerprints, for `find_similar_code`.
    pub similarity: Arc<dyn SimilarityIndex>,
    /// The stored references, for the layer rule of `check_conventions`.
    pub references: Arc<dyn ReferenceSites>,
    /// The places of the references and the namespaces, for the places of a module dependency.
    pub places: Arc<dyn ReferencePlaces>,
    /// Fingerprints of a snippet, with the same normalisation as a scan.
    pub snippets: Arc<dyn SnippetFingerprinter>,
    /// The convention check, which reads the files of a project afresh.
    pub checker: Arc<ConventionChecker>,
    /// The time, for the age of a snapshot.
    pub clock: Arc<dyn Clock>,
    /// Scans a project again, for `rescan`.
    pub scanner: Arc<dyn ProjectScanner>,
    /// The languages of a project, for `get_project`.
    pub catalog: Arc<dyn ProjectCatalog>,
    /// Checks the tools that level 2 needs, for `get_project` and `rescan`.
    pub tool_check: Arc<dyn ProjectToolCheck>,
    /// The texts of the tools (what they are for, how to install them).
    pub messages: Arc<Messages>,
    /// The configuration and translation keys of a project folder, for `find_constants`.
    pub keys: Arc<dyn ProjectKeys>,
    /// Which folders hold those keys.
    pub key_sources: KeySources,
    /// The annotations and alerts, for `list_annotations` and `get_alerts` (ADR 0068).
    pub annotations: Arc<dyn AnnotationStore>,
    /// What the newest scan says about itself, for `get_project` (ADR 0072).
    pub reports: Arc<dyn ScanReportStore>,
    /// The instructions for agents and the rules for writing them (ADR 0153).
    pub instructions: Arc<InstructionService>,
    /// The edits of layers and rules by agents and the setting for them (ADR 0188).
    pub architecture: Arc<ArchitectureEdits>,
    /// The history of the files across the scans, for `find_change_coupling` (ADR 0220).
    pub history: Arc<dyn FileHistory>,
    /// The symbols without a usage under the exception list of a project, for `find_unused`.
    pub unused: Arc<dyn UnusedSymbols>,
    /// Which tests reach a symbol and which code no test reaches, for `find_tests` (ADR 0218).
    pub test_reach: Arc<TestReach>,
    /// The architecture rules of a project with their violations, for `check_rules`.
    pub rules: Arc<dyn RulesChecks>,
    /// The bridges of a project, for the usages across languages (ADR 0126).
    pub bridges: Arc<dyn BridgeLinks>,
    /// The comparison of two scans, for `impact_of_diff`.
    pub compare: Arc<dyn ScanDiffs>,
    /// The lines of a project folder that hold a name, for `preview_rename`.
    pub mentions: Arc<dyn NameMentions>,
    /// The lines of code of the places of a rename, read from the project folder.
    pub text: Arc<dyn SourceText>,
    /// Where the files of a project lie: its folder, or for a Git project its clone (ADR 0255).
    pub roots: Arc<dyn SourceRoots>,
    /// The languages whose packs the design pattern rules judge, for `find_patterns` (ADR 0185).
    pub pattern_languages: Arc<dyn PatternLanguages>,
    /// The points of the drift of the architecture, for `get_drift` (ADR 0219).
    pub drift: Arc<dyn DriftHistory>,
    /// Whether the files of a project changed since its newest scan, for `stale` (ADR 0232).
    pub freshness: Arc<dyn ProjectFreshness>,
    /// The explanations that agents write and the setting `explain.agent_write` of each project,
    /// for `sync_explanations` (ADR 0292).
    pub explanations: Arc<dyn AgentExplanations>,
    /// The switches of the tools of the app and of each project (ADR 0295).
    pub tool_switches: Arc<dyn McpToolSettings>,
    /// The reviews of changes and what is left to look at, for `get_review` (ADR 0291).
    pub reviews: ReviewReaders,
    /// The plans of agents and the answers of the person, for `submit_plan` and
    /// `get_work_feedback` (ADR 0317).
    pub work_plans: Arc<WorkPlanDesk>,
}

/// The tools of the server; all of them only read except `rescan`.
pub struct Tools {
    projects: Arc<dyn ProjectRepository>,
    index: Arc<dyn CodeIndex>,
    usages: Arc<dyn UsageIndex>,
    similarity: Arc<dyn SimilarityIndex>,
    references: Arc<dyn ReferenceSites>,
    places: Arc<dyn ReferencePlaces>,
    snippets: Arc<dyn SnippetFingerprinter>,
    checker: Arc<ConventionChecker>,
    clock: Arc<dyn Clock>,
    scanner: Arc<dyn ProjectScanner>,
    catalog: Arc<dyn ProjectCatalog>,
    tool_check: Arc<dyn ProjectToolCheck>,
    messages: Arc<Messages>,
    keys: Arc<dyn ProjectKeys>,
    key_sources: KeySources,
    annotations: Arc<dyn AnnotationStore>,
    instructions: Arc<InstructionService>,
    architecture: Arc<ArchitectureEdits>,
    reports: Arc<dyn ScanReportStore>,
    history: Arc<dyn FileHistory>,
    unused: Arc<dyn UnusedSymbols>,
    test_reach: Arc<TestReach>,
    rules: Arc<dyn RulesChecks>,
    bridges: Arc<dyn BridgeLinks>,
    compare: Arc<dyn ScanDiffs>,
    mentions: Arc<dyn NameMentions>,
    text: Arc<dyn SourceText>,
    roots: Arc<dyn SourceRoots>,
    pattern_languages: Arc<dyn PatternLanguages>,
    drift: Arc<dyn DriftHistory>,
    freshness: Arc<dyn ProjectFreshness>,
    /// The store of the explanations that agents write and the rate they write at.
    explaining: (Arc<dyn AgentExplanations>, ExplainWriteRate),
    reviews: ReviewReaders,
    work_plans: Arc<WorkPlanDesk>,
    tool_switches: Arc<dyn McpToolSettings>,
    /// The limits of the answers and the thresholds of the risks.
    bounds: (McpLimits, RiskLimits),
    default_project: Option<ProjectId>,
}

impl Tools {
    /// Builds the tools. `risks` says when a module stands out (`[graph]` of the configuration);
    /// `default_project` answers calls that name no project.
    #[must_use]
    pub fn new(
        ports: Ports,
        (limits, risks): (McpLimits, RiskLimits),
        default_project: ProjectId,
    ) -> Self {
        Self::build(ports, (limits, risks), Some(default_project))
    }

    /// Builds tools without a default project, for a server that serves every registered
    /// project (the app). A call that names no project is `MCP-101` with `params.detail =
    /// project`.
    #[must_use]
    pub fn unscoped(ports: Ports, (limits, risks): (McpLimits, RiskLimits)) -> Self {
        Self::build(ports, (limits, risks), None)
    }

    fn build(ports: Ports, set: (McpLimits, RiskLimits), default: Option<ProjectId>) -> Self {
        Self {
            projects: ports.projects,
            index: ports.index,
            usages: ports.usages,
            similarity: ports.similarity,
            references: ports.references,
            places: ports.places,
            snippets: ports.snippets,
            checker: ports.checker,
            clock: ports.clock,
            scanner: ports.scanner,
            catalog: ports.catalog,
            tool_check: ports.tool_check,
            messages: ports.messages,
            keys: ports.keys,
            key_sources: ports.key_sources,
            annotations: ports.annotations,
            instructions: ports.instructions,
            architecture: ports.architecture,
            reports: ports.reports,
            history: ports.history,
            unused: ports.unused,
            test_reach: ports.test_reach,
            rules: ports.rules,
            bridges: ports.bridges,
            compare: ports.compare,
            mentions: ports.mentions,
            text: ports.text,
            roots: ports.roots,
            pattern_languages: ports.pattern_languages,
            drift: ports.drift,
            freshness: ports.freshness,
            explaining: (ports.explanations, ExplainWriteRate::default()),
            reviews: ports.reviews,
            work_plans: ports.work_plans,
            tool_switches: ports.tool_switches,
            bounds: set,
            default_project: default,
        }
    }

    /// Holds a requested limit to `1..=max_limit`.
    pub(crate) fn apply_limit(&self, requested: Option<u32>) -> AppliedLimit {
        let wanted = requested.unwrap_or(self.bounds.0.default_limit);
        AppliedLimit {
            value: wanted.clamp(MIN_LIMIT, self.bounds.0.max_limit),
            clamped: wanted > self.bounds.0.max_limit,
        }
    }

    /// What a call that lists in pages needs, after the check of the permission `read`: the thing
    /// `find` looks up (a project or a scope) and the window the caller asks for.
    pub(crate) fn paged<T>(
        &self,
        principal: Principal,
        (offset, limit): (Option<u32>, Option<u32>),
        find: impl FnOnce(&Self) -> Result<T, McpError>,
    ) -> Result<(T, PageWindow), McpError> {
        access::require(&principal, READ_TOOL_PERMISSION)?;
        Ok((find(self)?, self.list_window(offset, limit)))
    }

    /// The project of a call that lists in pages and the window it asks for, after the check of
    /// the permission `read`.
    pub(crate) fn paged_project(
        &self,
        principal: Principal,
        (project, offset, limit): (Option<u64>, Option<u32>, Option<u32>),
    ) -> Result<(Project, PageWindow), McpError> {
        access::require(&principal, READ_TOOL_PERMISSION)?;
        Ok((self.project(project)?, self.list_window(offset, limit)))
    }

    /// The scope of a call that lists in pages and the window it asks for.
    pub(crate) fn paged_scope(
        &self,
        principal: Principal,
        args: (Option<u64>, Option<u32>, Option<u32>),
    ) -> Result<(Scope, PageWindow), McpError> {
        self.paged(principal, (args.1, args.2), |tools| tools.scope(args.0))
    }

    /// The window of a list that is read in pages: its limit as `apply_limit` holds it, and the
    /// entries to skip.
    pub(crate) fn list_window(&self, offset: Option<u32>, limit: Option<u32>) -> PageWindow {
        let applied = self.apply_limit(limit);
        PageWindow {
            offset: usize::try_from(offset.unwrap_or_default()).unwrap_or(usize::MAX),
            limit: usize::try_from(applied.value).unwrap_or(usize::MAX),
            clamped: applied.clamped,
        }
    }

    /// The page a caller asked for, its limit held to `1..=max_limit`.
    pub(crate) fn page_request(&self, offset: Option<u32>, limit: Option<u32>) -> PageRequest {
        PageRequest {
            offset: offset.unwrap_or_default(),
            limit: self.apply_limit(limit).value,
        }
    }

    /// Holds a requested depth to `1..=max_depth`; zero is not a depth.
    pub(crate) fn apply_depth(&self, requested: Option<u32>) -> Result<AppliedDepth, McpError> {
        let wanted = requested.unwrap_or(self.bounds.0.default_depth);
        if wanted == 0 {
            return Err(McpError::ArgumentsInvalid(ARG_DEPTH.to_owned()));
        }
        Ok(AppliedDepth {
            value: wanted.min(self.bounds.0.max_depth),
            clamped: wanted > self.bounds.0.max_depth,
        })
    }

    /// The deepest walk the configuration allows.
    pub(crate) const fn max_depth(&self) -> u32 {
        self.bounds.0.max_depth
    }

    /// The largest number of results a caller may ask for.
    pub(crate) const fn max_limit(&self) -> u32 {
        self.bounds.0.max_limit
    }

    /// The id of the project that answers calls naming none, if the server has one.
    pub(crate) fn default_project_id(&self) -> Option<u64> {
        self.default_project.map(ProjectId::get)
    }

    /// Finds the registered project, without looking at its snapshots.
    pub(crate) fn project(&self, requested: Option<u64>) -> Result<Project, McpError> {
        let id = match (requested, self.default_project) {
            (Some(id), _) => ProjectId::new(id),
            (None, Some(default)) => default,
            (None, None) => return Err(McpError::ArgumentsInvalid(PARAM_PROJECT.to_owned())),
        };
        self.projects.project(id).map_err(|error| {
            if error.code() == ErrorCode::ProjectNotFound {
                McpError::ProjectNotRegistered(id.get())
            } else {
                McpError::from(error)
            }
        })
    }

    /// Finds the registered project and its newest snapshot.
    pub(crate) fn scope(&self, requested: Option<u64>) -> Result<Scope, McpError> {
        let project = self.project(requested)?;
        let id = project.id;
        let snapshot = self
            .index
            .latest_snapshot(id)?
            .ok_or(McpError::ProjectNotScanned(id.get()))?;
        let info = self.fresh_snapshot_info(id, &snapshot, true);
        Ok(Scope {
            project,
            snapshot,
            info,
        })
    }

    /// Which snapshot it is and how old it is now; whether the folder changed is not told.
    pub(crate) fn snapshot_info(&self, snapshot: &Snapshot) -> SnapshotInfo {
        let age = self.clock.now().0.saturating_sub(snapshot.created.0);
        SnapshotInfo {
            id: snapshot.id.get(),
            age_seconds: u64::try_from(age).unwrap_or_default(),
            stale: None,
            changed_files: Vec::new(),
            changed_more: None,
        }
    }

    /// Like [`Self::snapshot_info`], with what the project folder says about the snapshot
    /// (ADR 0232). With `reuse` a reading of the folder from the last moments may be used again.
    pub(crate) fn fresh_snapshot_info(
        &self,
        project: ProjectId,
        snapshot: &Snapshot,
        reuse: bool,
    ) -> SnapshotInfo {
        let fresh = self
            .freshness
            .freshness(project, crate::consts::STALE_LISTED_FILES, reuse);
        SnapshotInfo {
            stale: fresh.stale,
            changed_files: fresh.changed,
            changed_more: (fresh.changed_more > 0).then_some(fresh.changed_more),
            ..self.snapshot_info(snapshot)
        }
    }

    /// What the folder says about the newest snapshot: read afresh if `afresh`, otherwise the
    /// reading of the last moments may be used.
    pub(crate) fn freshness_for(
        &self,
        project: ProjectId,
        afresh: bool,
    ) -> codeskimr_application::ports::Freshness {
        self.freshness
            .freshness(project, crate::consts::STALE_LISTED_FILES, !afresh)
    }

    pub(crate) fn scanner(&self) -> &dyn ProjectScanner {
        self.scanner.as_ref()
    }

    pub(crate) fn catalog(&self) -> &dyn ProjectCatalog {
        self.catalog.as_ref()
    }

    pub(crate) fn tool_check(&self) -> &dyn ProjectToolCheck {
        self.tool_check.as_ref()
    }

    /// The text of a message key of the language packs, or the key if there is none.
    pub(crate) fn text(&self, key: &str) -> String {
        self.messages
            .format(crate::consts::TEXT_LANGUAGE, key, None)
            .unwrap_or_else(|_| key.to_owned())
    }

    /// The project of the scope with the lookup of its root symbols (ADR 0201).
    pub(crate) fn layering(&self, scope: &Scope) -> Result<Layering, McpError> {
        Ok(Layering::load(
            scope.project.clone(),
            self.index(),
            scope.snapshot.id,
        )?)
    }

    pub(crate) fn index(&self) -> &dyn CodeIndex {
        self.index.as_ref()
    }

    pub(crate) fn similarity(&self) -> &dyn SimilarityIndex {
        self.similarity.as_ref()
    }

    pub(crate) fn references(&self) -> &dyn ReferenceSites {
        self.references.as_ref()
    }

    pub(crate) fn places(&self) -> &dyn ReferencePlaces {
        self.places.as_ref()
    }

    pub(crate) fn project_keys(&self) -> &dyn ProjectKeys {
        self.keys.as_ref()
    }

    pub(crate) const fn key_sources(&self) -> &KeySources {
        &self.key_sources
    }

    pub(crate) fn reports(&self) -> &dyn ScanReportStore {
        self.reports.as_ref()
    }

    pub(crate) fn mentions(&self) -> &dyn NameMentions {
        self.mentions.as_ref()
    }

    pub(crate) fn source_text(&self) -> &dyn SourceText {
        self.text.as_ref()
    }

    pub(crate) fn roots(&self) -> &dyn SourceRoots {
        self.roots.as_ref()
    }

    pub(crate) fn bridge_links(&self) -> &dyn BridgeLinks {
        self.bridges.as_ref()
    }

    pub(crate) fn rules_checks(&self) -> &dyn RulesChecks {
        self.rules.as_ref()
    }

    pub(crate) fn scan_diffs(&self) -> &dyn ScanDiffs {
        self.compare.as_ref()
    }

    pub(crate) fn unused_symbols(&self) -> &dyn UnusedSymbols {
        self.unused.as_ref()
    }

    pub(crate) fn test_reach(&self) -> &TestReach {
        self.test_reach.as_ref()
    }

    pub(crate) fn annotation_store(&self) -> &dyn AnnotationStore {
        self.annotations.as_ref()
    }

    pub(crate) fn architecture_edits(&self) -> &ArchitectureEdits {
        self.architecture.as_ref()
    }

    pub(crate) fn clock(&self) -> &dyn Clock {
        self.clock.as_ref()
    }

    pub(crate) fn history_port(&self) -> &dyn FileHistory {
        self.history.as_ref()
    }

    pub(crate) fn explanation_store(&self) -> &dyn AgentExplanationStore {
        self.explaining.0.as_ref()
    }

    pub(crate) fn explain_settings(&self) -> &dyn AgentExplanationSettings {
        self.explaining.0.as_ref()
    }

    pub(crate) fn work_plans(&self) -> &WorkPlanDesk {
        &self.work_plans
    }

    pub(crate) const fn explain_rate(&self) -> &ExplainWriteRate {
        &self.explaining.1
    }

    pub(crate) fn instructions(&self) -> &InstructionService {
        self.instructions.as_ref()
    }

    pub(crate) fn snippets(&self) -> &dyn SnippetFingerprinter {
        self.snippets.as_ref()
    }

    pub(crate) fn checker(&self) -> &ConventionChecker {
        self.checker.as_ref()
    }

    pub(crate) const fn limits(&self) -> &McpLimits {
        &self.bounds.0
    }

    pub(crate) const fn risks(&self) -> &RiskLimits {
        &self.bounds.1
    }

    pub(crate) fn usage_index(&self) -> &dyn UsageIndex {
        self.usages.as_ref()
    }

    /// The symbol `text` names in the snapshot of `scope`: an id, a qualified name or, if that
    /// finds nothing, a name that only one symbol has (issue 2150).
    ///
    /// # Errors
    /// `MCP-202` if no symbol fits; if several fit, it names them as `candidates`.
    pub(crate) fn find_symbol(&self, scope: &Scope, text: &str) -> Result<SymbolDetail, McpError> {
        let key = parse_key(text)?;
        if let Some(found) = self.index().symbol(scope.snapshot.id, &key)? {
            return Ok(found);
        }
        let not_found = |candidates| McpError::SymbolNotFound {
            symbol: text.to_owned(),
            candidates,
        };
        if matches!(key, SymbolKey::Id(_)) {
            return Err(not_found(Vec::new()));
        }
        let mut names = without_containers(&self.short_name_matches(scope, text)?);
        match names.len() {
            0 => Err(not_found(Vec::new())),
            1 => {
                let only = SymbolKey::Qualified(names.remove(0));
                self.index()
                    .symbol(scope.snapshot.id, &only)?
                    .ok_or_else(|| not_found(Vec::new()))
            }
            _ => {
                names.truncate(CANDIDATES_MAX);
                Err(not_found(
                    names.iter().map(|name| name.as_str().to_owned()).collect(),
                ))
            }
        }
    }

    /// The qualified names of the symbols that `text` is the name of, or the last parts of
    /// the name of, each name once, in the order of the search.
    fn short_name_matches(
        &self,
        scope: &Scope,
        text: &str,
    ) -> Result<Vec<QualifiedName>, McpError> {
        let hits = self
            .index()
            .search(scope.snapshot.id, text, self.max_limit())?;
        let mut names: Vec<QualifiedName> = Vec::new();
        for hit in hits {
            let whole = hit.qualified_name.as_str();
            let ends_with_text = whole
                .strip_suffix(text)
                .is_some_and(|before| before.is_empty() || before.ends_with(NAME_PART_SEPARATORS));
            if ends_with_text && !names.contains(&hit.qualified_name) {
                names.push(hit.qualified_name);
            }
        }
        Ok(names)
    }
}

/// `names` without the ones that hold another of them: a module and the component of the same
/// name (`ui.Dialog` and `ui.Dialog.Dialog`) are one thing to a caller, the component (issue 2373).
fn without_containers(names: &[QualifiedName]) -> Vec<QualifiedName> {
    let holds = |outer: &QualifiedName, inner: &QualifiedName| {
        inner
            .as_str()
            .strip_prefix(outer.as_str())
            .is_some_and(|rest| rest.starts_with(NAME_PART_SEPARATORS))
    };
    names
        .iter()
        .filter(|name| !names.iter().any(|other| holds(name, other)))
        .cloned()
        .collect()
}

/// The value a label names; `None` if no label was given.
pub(crate) fn optional_label<T: std::str::FromStr>(
    text: Option<&str>,
    argument: &str,
) -> Result<Option<T>, McpError> {
    text.map(|text| {
        text.parse()
            .map_err(|_| McpError::ArgumentsInvalid(argument.to_owned()))
    })
    .transpose()
}

/// A symbol id if the text is all digits, otherwise a qualified name.
pub(crate) fn parse_key(text: &str) -> Result<SymbolKey, McpError> {
    let invalid = || McpError::ArgumentsInvalid(ARG_SYMBOL.to_owned());
    let digits_only = text.bytes().all(|byte| byte.is_ascii_digit());
    if let Some(id) = digits_only.then(|| text.parse::<u64>().ok()).flatten() {
        return Ok(SymbolKey::Id(SymbolId::new(id)));
    }
    QualifiedName::new(text)
        .map(SymbolKey::Qualified)
        .map_err(|_| invalid())
}

/// The part of a list that a caller reads: from `offset` on, at most `limit` entries.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PageWindow {
    pub offset: usize,
    pub limit: usize,
    /// Whether the requested limit was held to the maximum.
    pub clamped: bool,
}

impl PageWindow {
    /// The `offset` of the next page, `None` if the list ends within this one.
    pub(crate) const fn next_offset(self, total: usize) -> Option<usize> {
        let end = self.offset.saturating_add(self.limit);
        if total > end { Some(end) } else { None }
    }

    /// The entries of the window.
    pub(crate) fn take<T>(self, items: &[T]) -> impl Iterator<Item = &T> {
        items.iter().skip(self.offset).take(self.limit)
    }

    /// How many entries a port is asked for so that this window is full and one more shows that
    /// the list goes on.
    pub(crate) const fn fetch(self) -> usize {
        self.offset.saturating_add(self.limit).saturating_add(1)
    }

    /// The limit of the window, as a number of the ports.
    pub(crate) fn limit_u32(self) -> u32 {
        u32::try_from(self.limit).unwrap_or(u32::MAX)
    }

    /// `fetch`, as the limit of a port.
    pub(crate) fn fetch_limit(self) -> u32 {
        u32::try_from(self.fetch()).unwrap_or(u32::MAX)
    }

    /// The window of a list that a port delivered from its start, at most `fetch` entries: the
    /// entries of the page and the `offset` of the next one, if the list goes on.
    pub(crate) fn page_of<T>(self, mut items: Vec<T>) -> (Vec<T>, Option<usize>) {
        let next = self.next_offset(items.len());
        items.drain(..self.offset.min(items.len()));
        items.truncate(self.limit);
        (items, next)
    }

    /// The notice that tells the caller its list was cut: it goes on, or it was read from `offset`
    /// on, or its limit was held to the maximum. `total` is the length of the whole list, if known.
    pub(crate) fn notice(self, next: Option<usize>, total: Option<usize>) -> Option<CodeReport> {
        (next.is_some() || self.offset > 0 || self.clamped)
            .then(|| truncation_notice(u32::try_from(self.limit).unwrap_or(u32::MAX), total))
    }
}

/// Turns an answer into JSON. Serialising these plain types does not fail; if it ever does, the
/// caller gets the internal error code.
pub(crate) fn to_json<T: Serialize>(answer: &T) -> Result<Value, McpError> {
    serde_json::to_value(answer)
        .map_err(|_| McpError::Port(CodedError::new(ErrorCode::UnexpectedInternalError)))
}

/// The notice that a result was cut to the configured limit (`MCP-501`).
pub(crate) fn truncation_notice(limit: u32, total: Option<usize>) -> CodeReport {
    let mut report = CodeReport::new(
        ErrorCode::ResponseLimitExceeded,
        [(crate::consts::PARAM_LIMIT, limit.to_string())],
    );
    if let Some(total) = total {
        report
            .params
            .insert(crate::consts::PARAM_TOTAL, total.to_string());
    }
    report
}
