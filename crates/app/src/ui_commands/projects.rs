//! The commands of the project list: list, add and scan again.

use std::path::Path;
use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    DatabaseInfo, DatabaseState, LanguageShare, LeftOut, ProjectCatalog, ProjectOverview,
    ProjectToolCheck, ScanReportStore, ScanWarning,
};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_application::report_view::ReportView;
use codeskimr_application::tools::ToolsView;
use codeskimr_codes::Coded;
use codeskimr_domain::{
    LanguageId, Permission, ProjectId, ProjectSource, ScanMode, ScanOrigin, Snapshot,
};
use codeskimr_storage::SqliteStore;
use serde::{Deserialize, Serialize};

use super::Context;
use super::consts::{
    ADD_DESCRIPTION, ADD_TITLE, CANCEL_DESCRIPTION, CANCEL_TITLE, LEVEL2_NOT_REQUESTED,
    LEVEL2_NOT_STARTED, LEVEL2_STARTED, LIST_DESCRIPTION, LIST_TITLE, PROJECTS_ADD,
    PROJECTS_CANCEL, PROJECTS_LIST, PROJECTS_RESCAN, PROJECTS_TOOLS, RESCAN_DESCRIPTION,
    RESCAN_TITLE, SHORTCUT_NEW, SHORTCUT_RESCAN, TOOLS_DESCRIPTION, TOOLS_TITLE,
};
use codeskimr_screens::project_source::{SourceParts, source_parts};

use crate::naming_check::{NamingCheck, ScanAdvice};
use crate::project_roots::ProjectRoots;
use crate::running::RunningScans;
use crate::scan::{BrowserScan, Level2Start, open_on, reopen};
use crate::source_arg::{SourceError, classify};

/// The newest scan of a project.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ScanRow {
    /// Id of the snapshot.
    pub snapshot: u64,
    /// When it was taken, in seconds since the Unix epoch.
    pub created: i64,
    /// `full` or `incremental`.
    pub mode: &'static str,
    /// Number of files.
    pub files: u32,
    /// Number of symbols.
    pub symbols: u32,
    /// Number of references.
    pub references: u32,
}

/// One language of a project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LanguageRow {
    /// Id of the language pack.
    pub language: String,
    /// Number of files.
    pub files: u32,
    /// Lines of code.
    pub loc: u32,
    /// Number of symbols declared in its files.
    pub symbols: u32,
    /// Microseconds the last full scan spent parsing the files of the language; `None` if not
    /// recorded.
    pub parse_micros: Option<u64>,
    /// `full` or `basic`, the tier of its language pack; `None` if no pack of that id is installed.
    pub tier: Option<&'static str>,
}

/// A warning of the newest scan of a project: how often the code was found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WarningRow {
    /// The error code, for example `RES-301`.
    pub code: &'static str,
    /// How many times it happened in the scan.
    pub count: u64,
}

/// A file the newest scan of a project left out because it alone could not be analysed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LeftOutRow {
    /// The file, relative to the root of the project.
    pub path: String,
    /// Why, for example `PRS-101`.
    pub code: &'static str,
    /// Whether the snapshot still shows the file as the scan before saw it.
    pub kept: bool,
}

/// The file that holds the data of a project (ADR 0095).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DatabaseRow {
    /// The path of the database file of the project, on the machine that runs the program.
    pub path: String,
    /// Size of the file with its write-ahead log, in bytes; 0 if it is missing.
    pub size_bytes: u64,
    /// `ok`, `missing` or `removing`.
    pub state: DatabaseState,
}

fn database_row(info: &DatabaseInfo) -> DatabaseRow {
    DatabaseRow {
        path: info.path.clone(),
        size_bytes: info.size_bytes,
        state: info.state,
    }
}

/// One row of the project list.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProjectRow {
    /// Id of the project.
    pub id: u64,
    /// Display name.
    pub name: String,
    /// The source: `kind`, `location`, `branch`, `remote` and the stored login `credential`
    /// (a name, never a secret).
    #[serde(flatten)]
    pub source: SourceParts,
    /// Commit of the newest snapshot, if it has one.
    pub commit: Option<String>,
    /// The newest scan, `None` before the first one.
    pub scan: Option<ScanRow>,
    /// Number of types.
    pub types: u32,
    /// Lines of code of the whole project.
    pub loc: u32,
    /// Languages, the one with the most lines first.
    pub languages: Vec<LanguageRow>,
    /// The warnings of the newest scan; empty if it had none.
    pub warnings: Vec<WarningRow>,
    /// The files the newest scan left out, at most `scan.max_left_out_listed` of them (ADR 0085).
    pub left_out: Vec<LeftOutRow>,
    /// How many more files it left out than `left_out` names.
    pub left_out_more: u64,
    /// Whether a scan of the project is running right now (never while it is removed).
    pub running: bool,
    /// Where that scan runs: `browser` (this program), or the channel of another process that
    /// the job register names, `terminal`, `watch` or `mcp` (ADR 0120). `None` if none runs.
    pub running_in: Option<&'static str>,
    /// The project file of the repository of a Git project that is ignored (ADR 0255).
    pub ignored_repo_file: Option<crate::project_roots::IgnoredRepoFile>,
    /// Where a Git project keeps its clone and its local project file on this machine; `None` for
    /// a folder project.
    pub local_places: Option<crate::project_roots::LocalPlaces>,
    /// Whether the project is being removed; its data goes in many short steps.
    pub removing: bool,
    /// Whether that removal stopped before it was done (the app was closed meanwhile); it goes on
    /// when the removal is asked for again.
    pub interrupted: bool,
    /// Where the data of the project lies and how large it is (ADR 0095).
    pub database: Option<DatabaseRow>,
    /// What the last check of the tools found; `None` if the project was never checked.
    pub tools: Option<ToolsView>,
    /// What the newest scan says about itself: level, channel and what level 2 did per language;
    /// `None` if no scan has stored a report yet.
    pub report: Option<ReportView>,
    /// The scan that the project needs, if one is due; `None` if none is.
    pub scan_advice: Option<ScanAdvice>,
}

fn scan_row(snapshot: &Snapshot) -> ScanRow {
    ScanRow {
        snapshot: snapshot.id.get(),
        created: snapshot.created.0,
        mode: snapshot.mode.label(),
        files: snapshot.stats.files,
        symbols: snapshot.stats.symbols,
        references: snapshot.stats.references,
    }
}

fn language_row(share: &LanguageShare, context: &Context) -> LanguageRow {
    LanguageRow {
        language: share.language.to_string(),
        files: share.files,
        loc: share.loc,
        symbols: share.symbols,
        parse_micros: share.parse_micros,
        tier: context.tier_of(share.language.as_str()),
    }
}

/// The row of one scan warning.
fn warning_row(warning: &ScanWarning) -> WarningRow {
    WarningRow {
        code: warning.code.id(),
        count: warning.count,
    }
}

fn left_out_row(left: &LeftOut) -> LeftOutRow {
    LeftOutRow {
        path: left.path.to_string(),
        code: left.code.id(),
        kept: left.kept,
    }
}

/// How many files the scan left out in all: the warnings count them by code, the list names some.
fn left_out_more(overview: &ProjectOverview) -> u64 {
    let all: u64 = overview
        .warnings
        .iter()
        .filter(|warning| LeftOut::CODES.contains(&warning.code))
        .map(|warning| warning.count)
        .sum();
    all.saturating_sub(u64::try_from(overview.left_out.len()).unwrap_or(u64::MAX))
}

fn project_row(
    overview: &ProjectOverview,
    (running_in, marked): (Option<&'static str>, bool),
    (tools, report): (Option<ToolsView>, Option<ReportView>),
    (context, names_are_old): (&Context, bool),
) -> ProjectRow {
    ProjectRow {
        id: overview.project.id.get(),
        name: overview.project.name.to_string(),
        source: source_parts(&overview.project.source),
        commit: overview
            .latest
            .as_ref()
            .and_then(|snapshot| snapshot.commit.as_ref())
            .map(ToString::to_string),
        scan: overview.latest.as_ref().map(scan_row),
        types: overview.types,
        loc: overview.languages.iter().map(|share| share.loc).sum(),
        languages: overview
            .languages
            .iter()
            .map(|share| language_row(share, context))
            .collect(),
        warnings: overview.warnings.iter().map(warning_row).collect(),
        left_out: overview.left_out.iter().map(left_out_row).collect(),
        left_out_more: left_out_more(overview),
        running: running_in.is_some() && !marked && !overview.removing,
        running_in: running_in.filter(|_| !marked && !overview.removing),
        ignored_repo_file: ProjectRoots::new(&context.locations)
            .ignored_repo_file(&overview.project),
        local_places: ProjectRoots::new(&context.locations).local_places(&overview.project),
        removing: marked || overview.removing,
        interrupted: overview.removing && !marked,
        database: overview.database.as_ref().map(database_row),
        tools,
        report,
        scan_advice: (names_are_old && !marked && !overview.removing)
            .then_some(ScanAdvice::FullScan),
    }
}

/// Where the scan of a project runs, if one does: here, or in another process (ADR 0120).
fn running_in(running: &RunningScans, id: ProjectId) -> Option<&'static str> {
    if running.is_running(id) {
        return Some(ScanOrigin::Browser.label());
    }
    running.external(id).map(ScanOrigin::label)
}

/// Lists the registered projects with their newest scan.
pub struct ListProjects {
    pub(super) catalog: Arc<dyn ProjectCatalog>,
    pub(super) tools: Arc<dyn ProjectToolCheck>,
    pub(super) reports: Arc<dyn ScanReportStore>,
    pub(super) context: Arc<Context>,
    pub(super) naming: Arc<NamingCheck>,
}

impl Command for ListProjects {
    type Input = ();
    type Output = Vec<ProjectRow>;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(PROJECTS_LIST),
        title_key: LIST_TITLE,
        description_key: LIST_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    fn execute(&self, _request: Request<'_, Self>) -> Result<Vec<ProjectRow>, CodedError> {
        Ok(self
            .catalog
            .overviews()?
            .iter()
            .map(|overview| {
                let id = overview.project.id;
                project_row(
                    overview,
                    (
                        running_in(&self.context.running, id),
                        self.context.running.is_removing(id),
                    ),
                    (
                        self.stored_tools(id),
                        ReportView::stored(self.reports.as_ref(), id),
                    ),
                    (&self.context, self.naming.names_are_old(id)),
                )
            })
            .collect())
    }
}

impl ListProjects {
    /// The list over `catalog`; it also tells which project needs a full scan.
    pub(super) fn over(catalog: &Arc<SqliteStore>, context: &Arc<Context>) -> Self {
        Self {
            catalog: catalog.clone(),
            tools: Arc::clone(&context.tools),
            reports: catalog.clone(),
            context: Arc::clone(context),
            naming: Arc::new(NamingCheck::new(
                &context.locations.languages_dir,
                catalog.clone(),
            )),
        }
    }

    /// The stored tool report of a project; an unreadable one is logged and shown as "not
    /// checked", so one broken project never takes the whole list down.
    fn stored_tools(&self, id: ProjectId) -> Option<ToolsView> {
        match self.tools.stored(id) {
            Ok(report) => report.as_ref().map(ToolsView::of),
            Err(error) => {
                tracing::warn!(project = id.get(), code = error.code().id());
                None
            }
        }
    }
}

/// What a scan reports back.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Scanned {
    /// Id of the project.
    pub project: u64,
    /// Id of the snapshot that was written.
    pub snapshot: u64,
    /// Number of scanned files.
    pub files: u32,
    /// Number of symbols found.
    pub symbols: u32,
    /// Number of references found.
    pub references: u32,
    /// Duration in seconds.
    pub seconds: f64,
    /// What the check of the tools found after the scan.
    pub tools: ToolsView,
    /// Whether level 2 follows in the background (ADR 0072).
    pub level2: Level2Answer,
}

/// The answer about level 2 of `projects.add` and `projects.rescan`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Level2Answer {
    /// `started`, `not_started` or `not_requested`.
    pub state: &'static str,
    /// Why it did not start: `not_permitted`, `not_confirmed`, `busy` or `paused`.
    pub reason: Option<&'static str>,
}

impl Level2Answer {
    fn of(start: Level2Start) -> Self {
        let (state, reason) = match start {
            Level2Start::Started => (LEVEL2_STARTED, None),
            Level2Start::NotRequested => (LEVEL2_NOT_REQUESTED, None),
            Level2Start::NotStarted(reason) => (LEVEL2_NOT_STARTED, Some(reason.label())),
        };
        Self { state, reason }
    }
}

impl Scanned {
    fn of(project: ProjectId, scan: &BrowserScan) -> Self {
        let summary = &scan.summary;
        Self {
            level2: Level2Answer::of(scan.level2),
            project: project.get(),
            snapshot: summary.snapshot,
            files: summary.files,
            symbols: summary.symbols,
            references: summary.references,
            seconds: summary.seconds,
            tools: summary.tools.clone(),
        }
    }
}

/// The input of `projects.add`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AddInput {
    /// An absolute folder path or a Git address.
    pub source: String,
    /// Branch of a Git source.
    pub branch: Option<String>,
    /// Name of the stored credential a Git source logs in with (`credentials.set`).
    #[serde(default)]
    pub credential: Option<String>,
    /// `false` scans level 1 only; left out means level 2 follows if it is enabled and
    /// confirmed for the project.
    #[serde(default)]
    pub level2: Option<bool>,
    /// Display name; left out or empty, the name follows the source.
    #[serde(default)]
    pub name: Option<String>,
}

/// Registers a folder or a Git repository as a project and scans it.
pub struct AddProject {
    pub(super) context: Arc<Context>,
}

impl Command for AddProject {
    type Input = AddInput;
    type Output = Scanned;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(PROJECTS_ADD),
        title_key: ADD_TITLE,
        description_key: ADD_DESCRIPTION,
        shortcut: Some(SHORTCUT_NEW),
        read_only: false,
        permission: Permission::RegisterProject,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<Scanned, CodedError> {
        access::require(request.principal, Permission::Scan)?;
        let text = request.input.source.trim();
        let spec = classify(text, request.input.branch.as_deref())?;
        let spec = match request.input.credential.as_deref() {
            Some(name) => spec.with_credential(name)?,
            None => spec,
        };
        let spec = match request.input.name.as_deref().map(str::trim) {
            Some(name) if !name.is_empty() => spec.with_name(name)?,
            _ => spec,
        };
        if matches!(spec.source, ProjectSource::Folder(_)) && !Path::new(text).is_absolute() {
            return Err(SourceError::NotASource.into());
        }
        let context = &self.context;
        let registering = context.registering();
        let session = open_on(
            *request.principal,
            spec,
            &context.global,
            &context.locations,
            (context.events.clone(), &context.secrets),
        )?
        .with_tools(Arc::clone(&context.tools));
        drop(registering);
        let id = session.project().id;
        let scan = session.scan_in_browser(
            ScanMode::Full,
            context.browser_run(id, (request.input.level2, None))?,
        )?;
        Ok(Scanned::of(id, &scan))
    }
}

/// The input of `projects.rescan`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct RescanInput {
    /// Id of the project.
    pub project: u64,
    /// `false` scans level 1 only; left out means level 2 follows if it is enabled and
    /// confirmed for the project.
    #[serde(default)]
    pub level2: Option<bool>,
    /// `true` scans every file again, as `codeskimr scan` does; left out or `false` scans
    /// incrementally if the project has been scanned before.
    #[serde(default)]
    pub full: bool,
    /// Checks only this language in level 2 (the button of a row of the report); left out
    /// checks every language that has files.
    #[serde(default)]
    pub language: Option<String>,
}

/// Scans a registered project again, incrementally if it has been scanned before, or completely
/// if the caller asks for it.
pub struct RescanProject {
    pub(super) catalog: Arc<dyn ProjectCatalog>,
    pub(super) context: Arc<Context>,
}

impl Command for RescanProject {
    type Input = RescanInput;
    type Output = Scanned;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(PROJECTS_RESCAN),
        title_key: RESCAN_TITLE,
        description_key: RESCAN_DESCRIPTION,
        shortcut: Some(SHORTCUT_RESCAN),
        read_only: false,
        permission: Permission::Scan,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<Scanned, CodedError> {
        let id = ProjectId::new(request.input.project);
        let context = &self.context;
        let scanned_before = self
            .catalog
            .overviews()?
            .iter()
            .any(|overview| overview.project.id == id && overview.latest.is_some());
        let session = reopen(
            *request.principal,
            id,
            &context.global,
            &context.locations,
            (context.events.clone(), &context.secrets),
        )?
        .with_tools(Arc::clone(&context.tools));
        let language = request
            .input
            .language
            .as_deref()
            .map(LanguageId::new)
            .transpose()
            .map_err(CodedError::caused_by)?;
        let run = context.browser_run(id, (request.input.level2, language))?;
        let mode = if scanned_before && !request.input.full {
            ScanMode::Incremental
        } else {
            ScanMode::Full
        };
        let scan = session.scan_in_browser(mode, run)?;
        Ok(Scanned::of(id, &scan))
    }
}

/// The input of `projects.tools` and `projects.cancel`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct ProjectInput {
    /// Id of the project.
    pub project: u64,
}

/// Checks the tools of a project again: the UI calls it when a project is opened, so what it shows
/// is what the machine has now. It starts version queries only, never project code (ADR 0033).
pub struct CheckTools {
    pub(super) tools: Arc<dyn ProjectToolCheck>,
}

impl Command for CheckTools {
    type Input = ProjectInput;
    type Output = ToolsView;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(PROJECTS_TOOLS),
        title_key: TOOLS_TITLE,
        description_key: TOOLS_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::Scan,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<ToolsView, CodedError> {
        let report = self.tools.check(ProjectId::new(request.input.project))?;
        Ok(ToolsView::of(&report))
    }
}

/// The output of `projects.cancel`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Cancelled {
    /// Whether a running scan was asked to stop; `false` if none was running.
    pub cancelled: bool,
}

/// Asks the running scan of a project to stop at the next stage boundary.
pub struct CancelScan {
    pub(super) context: Arc<Context>,
}

impl Command for CancelScan {
    type Input = ProjectInput;
    type Output = Cancelled;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(PROJECTS_CANCEL),
        title_key: CANCEL_TITLE,
        description_key: CANCEL_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::Scan,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<Cancelled, CodedError> {
        access::require(request.principal, Permission::Scan)?;
        let id = ProjectId::new(request.input.project);
        Ok(Cancelled {
            cancelled: self.context.running.cancel(id),
        })
    }
}
