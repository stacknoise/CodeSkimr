//! The six concrete stages, each built from the ports it needs, and the values passed between them.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::thread;
use std::time::Instant;

use codeskimr_domain::{
    CommitHash, ContentHash, FileId, FolderPath, LanguageId, Metric, Project, ProjectId,
    ProjectSource, Reference, RelativePath, ScanMode, ScanRefs, Scope, Snapshot, SnapshotId,
    SnapshotStats, SourceFile, Symbol, SymbolCounts, SymbolId, SymbolOrigin, Timestamp,
};

use codeskimr_codes::{Coded, ErrorCode};

use super::analyze_watch::{Watch, log_slow};
use super::carry::Carried;
use super::flow::{Interruption, Stage, StageContext};
use super::naming_log;
use super::workspace::Workspace;
use crate::cancel::CancelToken;
use crate::consts::{
    AMBIGUOUS_NAMES_LISTED, DONE_STEP, FILE_ID_BLOCK, FIRST_INDEX, INDEX_STEP, LEFT_OUT_STEP,
    LOG_FILE_SKIPPED, LOG_SCAN_WARNING, LOG_VERIFIED_DISCARDED, MIN_WORKERS, NAMING_MODULE_CONFIGS,
    NAMING_PACKAGE_SEPARATOR, NAMING_PACKAGES, NAMING_RULE_SEPARATOR, NAMING_RULES_SEPARATOR,
    NAMING_STARTING_FOLDER, NONE_DONE, PER_MILLE_BASE, PROGRAM_VERSION,
};
use crate::conventions::CheckDataSink;
use crate::conventions::data_sink::CheckDataBatch;
use crate::error::CodedError;
use crate::ids::IdSequence;
use crate::ports::{
    AnalyzeRequest, BaseScan, Clock, Confirmation, CrateRoot, DiscoveredFile, FetchedSource,
    FileAnalyzer, FileDiscovery, FileFacts, LeftOut, MetricsCalculator, PathsReport,
    PendingReference, PreviousState, ProjectGroups, ProjectRepository, Reach, ReferenceResolver,
    ScanWarning, SkippedFile, SnapshotData, SnapshotStore, SourceHold, SourceProvider,
    StartingFolders, StoredNames, SubPlacement, SymbolFingerprints, SymbolHash, WarningDetail,
    WorkspaceCrate,
};
use crate::resolve::is_example_path;
use crate::selection::Selection;
use crate::stage::StageKind;
use crate::workers::analyze_workers;

/// What starts a scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanRequest {
    /// The project to scan.
    pub project: Project,
    /// Full or incremental.
    pub mode: ScanMode,
    /// The paths an incremental scan looks at; empty means all.
    pub paths: Selection,
    /// The base of a comparison to scan in a work folder instead of the source (ADR 0305).
    pub base: Option<BaseScan>,
}

/// A scan whose source is available locally; carried through all later stages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanRun {
    /// The project being scanned.
    pub project: Project,
    /// Full or incremental.
    pub mode: ScanMode,
    /// The paths an incremental scan looks at; empty means all.
    pub paths: Selection,
    /// What became of the paths, set by the discover stage.
    pub paths_report: PathsReport,
    /// The snapshot this scan will create.
    pub snapshot: SnapshotId,
    /// Local folder with the files.
    pub root: FolderPath,
    /// Checked out commit, if any.
    pub commit: Option<CommitHash>,
    /// Branch and tag of the commit (ADR 0263).
    pub refs: ScanRefs,
    /// Keeps the shared clone in place until the scan has ended (ADR 0256, H3).
    pub hold: SourceHold,
    /// The naming rules of the packs, set by the discover stage (ADR 0036). With a pack that names
    /// symbols after folders they end with the starting folder of the project (ADR 0119).
    pub naming_rules: String,
    /// The folder below which the packages of a folder language start, set by the discover stage
    /// when such a pack is installed (ADR 0119); `None` for the project folder itself.
    pub starting_folder: Option<RelativePath>,
    /// The packages whose name starts the names of their symbols, set by the discover stage when
    /// a pack names symbols after packages (ADR 0287); empty otherwise.
    pub packages: Vec<WorkspaceCrate>,
    /// Time spent analysing (parse, symbols, metrics, fingerprints), summed over the files of each
    /// language in microseconds; set by the analyze stage, empty in an incremental scan.
    pub parse_micros: Vec<(LanguageId, u64)>,
    /// When the discover stage began, set by it: the start of the time that is stored as the
    /// duration of the scan (ADR 0097).
    pub began: Option<Instant>,
    /// How many files this scan changed against the newest snapshot (new, changed or gone), set by
    /// the discover stage; `None` if the project had no snapshot (ADR 0097).
    pub files_changed: Option<u32>,
    /// The newest snapshot, if an incremental scan found every file as that snapshot has it:
    /// nothing is analysed, resolved, measured or written, and the snapshot is confirmed as it is
    /// (ADR 0093). Set by the discover stage.
    pub confirms: Option<SnapshotId>,
    /// Whether the naming rules of this scan differ from those of the newest snapshot: the
    /// names then change with no file changed, so the scan writes a snapshot (ADR 0093).
    pub naming_changed: bool,
    /// The files this scan left out for good, with the hash they had (issue #684). The discover
    /// stage puts in those of the previous snapshot that a scan of some paths does not look at,
    /// the analyze stage adds its own.
    pub skipped: Vec<SkippedFile>,
    /// The base of a comparison this scan stores apart from the history (ADR 0305).
    pub base: Option<BaseScan>,
}

/// Output of the discover stage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Discovered {
    /// The scan.
    pub run: ScanRun,
    /// All files found.
    pub files: Vec<DiscoveredFile>,
    /// What an incremental scan keeps of the previous snapshot.
    pub carried: Carried,
}

/// Output of the analyze stage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Analyzed {
    /// The scan.
    pub run: ScanRun,
    /// Files that were analysed.
    pub files: Vec<SourceFile>,
    /// Their symbols.
    pub symbols: Vec<Symbol>,
    /// Names still to resolve.
    pub pending: Vec<PendingReference>,
    /// The counts behind the metrics of the analysed files.
    pub counts: Vec<SymbolCounts>,
    /// The syntax fingerprints of the callables of the analysed files.
    pub fingerprints: Vec<SymbolFingerprints>,
    /// The content hashes of the types and members of the analysed files.
    pub hashes: Vec<SymbolHash>,
    /// What an incremental scan keeps of the previous snapshot.
    pub carried: Carried,
}

/// Output of the resolve stage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    /// The scan.
    pub run: ScanRun,
    /// Files that were analysed.
    pub files: Vec<SourceFile>,
    /// Their symbols.
    pub symbols: Vec<Symbol>,
    /// The references to write: those of the analysed files and the new ones of unchanged files.
    pub references: Vec<Reference>,
    /// The names of the analysed files, to be stored.
    pub pending: Vec<PendingReference>,
    /// The counts behind the metrics of the analysed files.
    pub counts: Vec<SymbolCounts>,
    /// The syntax fingerprints of the callables of the analysed files.
    pub fingerprints: Vec<SymbolFingerprints>,
    /// The content hashes of the types and members of the analysed files.
    pub hashes: Vec<SymbolHash>,
    /// What an incremental scan keeps of the previous snapshot.
    pub carried: Carried,
    /// The places that level 1 gave up for having too many candidates (`RES-304`).
    pub given_up: u64,
    /// The packages of the workspace with the module symbol of their root file (ADR 0136).
    pub crate_roots: Vec<CrateRoot>,
}

/// Output of the measure stage.
#[derive(Debug, Clone, PartialEq)]
pub struct Measured {
    /// The scan.
    pub run: ScanRun,
    /// Files that were analysed.
    pub files: Vec<SourceFile>,
    /// Their symbols.
    pub symbols: Vec<Symbol>,
    /// The references to write.
    pub references: Vec<Reference>,
    /// The names of the analysed files, to be stored.
    pub pending: Vec<PendingReference>,
    /// Measured values.
    pub metrics: Vec<Metric>,
    /// The syntax fingerprints of the callables of the analysed files.
    pub fingerprints: Vec<SymbolFingerprints>,
    /// The content hashes of the types and members of the analysed files.
    pub hashes: Vec<SymbolHash>,
    /// What an incremental scan keeps of the previous snapshot.
    pub carried: Carried,
    /// The places that level 1 gave up for having too many candidates (`RES-304`).
    pub given_up: u64,
    /// The packages of the workspace with the module symbol of their root file (ADR 0136).
    pub crate_roots: Vec<CrateRoot>,
}

/// Logs how many references of level 2 the scan had to discard, if any.
fn log_discarded(carried: &Carried) {
    if carried.discarded_verified > 0 {
        tracing::info!(
            event = LOG_VERIFIED_DISCARDED,
            count = carried.discarded_verified
        );
    }
}

/// Counts a list as `u32`, saturating instead of failing.
fn count<T>(items: &[T]) -> u32 {
    u32::try_from(items.len()).unwrap_or(u32::MAX)
}

/// Fetch: make the source available and reserve the snapshot id.
pub struct FetchStage {
    /// The source adapter.
    pub source: Arc<dyn SourceProvider>,
    /// Where the sub projects lie (ADR 0256); `None` where no project has a main project.
    pub groups: Option<Arc<dyn ProjectGroups>>,
    /// Id allocation for the scan.
    pub ids: Arc<IdSequence>,
}

impl FetchStage {
    /// Makes the source of the project available. A sub project of a Git repository scans its
    /// folder inside the shared clone of the main project; a sub project of a folder is checked
    /// again against its path (ADR 0256, B2); every other project scans its source.
    fn fetch(&self, project: &Project, cancel: &CancelToken) -> Result<FetchedSource, CodedError> {
        let placed = match (&self.groups, &project.source) {
            (Some(groups), ProjectSource::Git { .. }) => {
                placement_of(groups.as_ref(), project.id, &project.source)?
            }
            (Some(groups), ProjectSource::Folder(_)) => {
                groups.placement(project.id)?.map(|placement| SubPlacement {
                    path: placement.path,
                    set: Vec::new(),
                })
            }
            _ => None,
        };
        match placed {
            Some(placed) => self.source.fetch_placed(&project.source, &placed, cancel),
            None => self.source.fetch(&project.source, cancel),
        }
    }
}

/// The folder of a sub project and the folders of all sub projects of its main project.
fn placement_of(
    groups: &dyn ProjectGroups,
    project: ProjectId,
    source: &ProjectSource,
) -> Result<Option<SubPlacement>, CodedError> {
    let Some(placement) = groups.placement(project)? else {
        return Ok(None);
    };
    let set = groups.clone_paths(source)?;
    Ok(Some(SubPlacement {
        path: placement.path,
        set,
    }))
}

impl Stage for FetchStage {
    type Input = ScanRequest;
    type Output = ScanRun;

    fn kind(&self) -> StageKind {
        StageKind::Fetch
    }

    fn run(&self, input: ScanRequest, ctx: &StageContext<'_>) -> Result<ScanRun, Interruption> {
        let fetched = match &input.base {
            Some(base) => FetchedSource {
                root: base.root.clone(),
                commit: Some(base.commit.clone()),
                refs: base.refs.clone(),
                hold: SourceHold::default(),
            },
            None => self.fetch(&input.project, ctx.cancel_token())?,
        };
        Ok(ScanRun {
            project: input.project,
            mode: input.mode,
            paths: input.paths,
            paths_report: PathsReport::default(),
            snapshot: self.ids.snapshot(),
            root: fetched.root,
            commit: fetched.commit,
            refs: fetched.refs,
            hold: fetched.hold,
            naming_rules: String::new(),
            starting_folder: None,
            packages: Vec::new(),
            parse_micros: Vec::new(),
            began: None,
            files_changed: None,
            confirms: None,
            naming_changed: false,
            skipped: Vec::new(),
            base: input.base,
        })
        .inspect(|_| ctx.progress(1, 1))
    }
}

/// Discover: list the files and mark the changed ones.
pub struct DiscoverStage {
    /// The discovery adapter.
    pub discovery: Arc<dyn FileDiscovery>,
    /// Source of the previous snapshot's files.
    pub projects: Arc<dyn ProjectRepository>,
    /// Tells the naming rules of the packs.
    pub analyzer: Arc<dyn FileAnalyzer>,
    /// Tells where the packages of a folder language start (ADR 0119).
    pub folders: Arc<dyn StartingFolders>,
}

impl DiscoverStage {
    /// The run with the naming rules of the packs. An incremental scan after other rules, or after
    /// a snapshot without a record, is a full scan: the kept files would carry the old names.
    ///
    /// The run also notes when the discover stage began (ADR 0097).
    /// What an incremental scan takes over from the newest snapshot; nothing for a full scan.
    fn carried(
        &self,
        mode: ScanMode,
        files: &mut [DiscoveredFile],
        state: PreviousState,
    ) -> Result<Carried, CodedError> {
        let (ScanMode::Incremental, Some(snapshot)) = (mode, state.snapshot) else {
            return Ok(Carried::default());
        };
        let bases = self.projects.stored_names(snapshot, StoredNames::Bases)?;
        Carried::from_previous(files, state, bases, self.projects.as_ref())
    }

    fn with_naming(&self, mut run: ScanRun) -> Result<ScanRun, CodedError> {
        self.refuse_newer_scan(&run)?;
        run.began = Some(Instant::now());
        run.naming_rules = self.analyzer.naming_rules();
        if self.analyzer.names_by_folder() {
            run.starting_folder = self.folders.starting_folder(&run.project);
            let folder = run
                .starting_folder
                .as_ref()
                .map_or_else(<&str>::default, RelativePath::as_str);
            run.naming_rules = [
                run.naming_rules.as_str(),
                NAMING_RULES_SEPARATOR,
                NAMING_STARTING_FOLDER,
                folder,
            ]
            .concat();
        }
        run.packages = self.analyzer.naming_packages(&run.root);
        run.naming_rules = with_packages(run.naming_rules.clone(), &run.packages);
        run.naming_rules = self.with_module_configs(run.naming_rules.clone(), &run.root);
        let kept = self.projects.latest_naming_rules(run.project.id)?;
        run.naming_changed = kept.clone().unwrap_or_default() != run.naming_rules;
        if run.naming_changed {
            naming_log::log_change(kept.as_deref(), &run.naming_rules);
        }
        if run.naming_changed && run.mode == ScanMode::Incremental {
            run.mode = ScanMode::Full;
        }
        Ok(run)
    }
}

impl DiscoverStage {
    /// A scan of an older version does not write over the project that a newer version scanned
    /// last: it would bring back names and rules that the newer version had left (`STO-303`).
    fn refuse_newer_scan(&self, run: &ScanRun) -> Result<(), CodedError> {
        let stored = self.projects.latest_program_version(run.project.id)?;
        match stored {
            Some(version) if super::program_version::is_newer(&version, PROGRAM_VERSION) => {
                Err(CodedError::new(ErrorCode::SnapshotWrittenByNewerVersion))
            }
            _ => Ok(()),
        }
    }

    /// The naming rules with the state of the configuration files that decide what an import
    /// names: after one of them changed, the files must be analysed again (ADR 0146).
    fn with_module_configs(&self, rules: String, root: &FolderPath) -> String {
        let state = self.analyzer.module_config_state(Path::new(root.as_str()));
        if state.is_empty() {
            return rules;
        }
        [
            rules.as_str(),
            NAMING_RULES_SEPARATOR,
            NAMING_MODULE_CONFIGS,
            &state,
        ]
        .concat()
    }

    /// What an import names depends on the files that exist: if one came or went in a language
    /// whose imports name files, the files of such languages whose imports could name it are
    /// analysed again, because they may name something else now (ADR 0146, addendum); the other
    /// files are not. The languages count together: `./util` in a `.tsx` file names `util.ts`.
    fn analyse_again_if_imports_move(
        &self,
        root: &FolderPath,
        files: &mut [DiscoveredFile],
        previous: &PreviousState,
    ) {
        let moved = self.moved_files(files, previous);
        if moved.is_empty() {
            return;
        }
        let importers: HashSet<LanguageId> = files
            .iter()
            .map(|file| file.language.clone())
            .filter(|language| self.analyzer.resolves_imports_by_file(language))
            .collect();
        for language in importers {
            let candidates: Vec<RelativePath> = files
                .iter()
                .filter(|file| file.language == language && !file.changed)
                .map(|file| file.path.clone())
                .collect();
            let naming: HashSet<RelativePath> = self
                .analyzer
                .files_naming_moved(Path::new(root.as_str()), &language, &moved, &candidates)
                .into_iter()
                .collect();
            for file in files.iter_mut().filter(|file| file.language == language) {
                file.changed |= naming.contains(&file.path);
            }
        }
    }

    /// The files that came or went since the last scan, of the languages whose imports name
    /// files (ADR 0146).
    fn moved_files(&self, files: &[DiscoveredFile], previous: &PreviousState) -> Vec<RelativePath> {
        let now: HashSet<&RelativePath> = files.iter().map(|file| &file.path).collect();
        let before: HashSet<&RelativePath> = previous.files.iter().map(|file| &file.path).collect();
        let came = files.iter().map(|file| (&file.path, &file.language));
        let went = previous
            .files
            .iter()
            .map(|file| (&file.path, &file.language));
        came.filter(|(path, _)| !before.contains(path))
            .chain(went.filter(|(path, _)| !now.contains(path)))
            .filter(|(_, language)| self.analyzer.resolves_imports_by_file(language))
            .map(|(path, _)| path.clone())
            .collect()
    }
}

impl Stage for DiscoverStage {
    type Input = ScanRun;
    type Output = Discovered;

    fn kind(&self) -> StageKind {
        StageKind::Discover
    }

    fn run(&self, run: ScanRun, ctx: &StageContext<'_>) -> Result<Discovered, Interruption> {
        let mut run = self.with_naming(run)?;
        let mut state = self.projects.latest_head(run.project.id)?;
        if !state.names_stored {
            // The newest snapshot does not hold the names as written, so the references of its
            // files cannot be resolved again: a full scan writes them.
            run.mode = ScanMode::Full;
        }
        let scope = self.projects.scope(run.project.id)?;
        let mut files =
            self.discovery
                .discover_scoped(&run.root, &state.files, &scope, ctx.cancel_token())?;
        if run.mode == ScanMode::Incremental {
            self.analyse_again_if_imports_move(&run.root, &mut files, &state);
        }
        run.paths_report = report_paths(run.mode, &files, &state.files, &run.paths);
        // What a base scan changed against the history says nothing (ADR 0305).
        run.files_changed = changed_files(&files, &state, &scope, run.mode, &run.paths)
            .filter(|_| run.base.is_none());
        find_confirmed(&mut run, &mut files, &mut state);
        if run.confirms.is_some() {
            let looked_at = looked_at(&files, &run.paths);
            ctx.progress(looked_at, looked_at);
            return Ok(Discovered {
                run,
                files,
                carried: Carried::default(),
            });
        }
        if let (true, Some(snapshot)) = (state.symbols.is_empty(), state.snapshot) {
            state.symbols = self.projects.snapshot_symbols(snapshot)?;
        }
        let carried = self.carried(run.mode, &mut files, state)?;
        let found = count(&files);
        ctx.progress(found, found);
        Ok(Discovered {
            run,
            files,
            carried,
        })
    }
}

/// The naming rules with the packages that name symbols (ADR 0287): a package that came, went,
/// moved or was renamed changes the names of files that did not change.
fn with_packages(rules: String, packages: &[WorkspaceCrate]) -> String {
    if packages.is_empty() {
        return rules;
    }
    let listed: Vec<String> = packages
        .iter()
        .map(|package| {
            [
                package.folder.as_str(),
                NAMING_RULE_SEPARATOR,
                &package.name,
            ]
            .concat()
        })
        .collect();
    [
        rules.as_str(),
        NAMING_RULES_SEPARATOR,
        NAMING_PACKAGES,
        &listed.join(NAMING_PACKAGE_SEPARATOR),
    ]
    .concat()
}

/// Narrows an incremental scan to its paths and sets the snapshot the scan confirms, if the
/// scan found nothing changed.
fn find_confirmed(run: &mut ScanRun, files: &mut Vec<DiscoveredFile>, state: &mut PreviousState) {
    if run.mode == ScanMode::Incremental {
        limit_to_paths(files, &state.files, &run.paths);
    }
    if confirms_when_unchanged(run, state) {
        run.confirms = unchanged_snapshot(files, state, &run.paths);
    }
    if run.mode == ScanMode::Incremental {
        run.skipped = not_looked_at(&mut state.skipped, &run.paths);
    }
}

/// Whether a scan that finds no file changed confirms the newest snapshot instead of writing one.
/// An incremental scan does. A full scan does too, unless the snapshot was written by another
/// program version, without the names as written or under other naming rules: the scan then
/// writes it anew, because the result can differ with no file changed (ADR 0093, addendum 2026-12-02).
///
/// A base scan never confirms: its snapshot is not the newest one of the history, and the history
/// must not get a row for it (ADR 0305).
fn confirms_when_unchanged(run: &ScanRun, state: &PreviousState) -> bool {
    run.base.is_none()
        && (run.mode == ScanMode::Incremental
            || (state.names_stored && state.by_this_version && !run.naming_changed))
}

/// How many files this scan changed against the newest snapshot: those that are new, whose content
/// or language differs, and those that are gone (a file that the project scope leaves out is not gone, ADR 0102). A file the previous scan left out for good counts
/// as unchanged if it looks as it did then (issue #684). `None` if the project
/// has no snapshot yet. A scan of some paths counts only the files those paths name (ADR 0097).
fn changed_files(
    files: &[DiscoveredFile],
    previous: &PreviousState,
    scope: &Scope,
    mode: ScanMode,
    paths: &Selection,
) -> Option<u32> {
    previous.snapshot?;
    let narrowed = mode == ScanMode::Incremental && !paths.is_empty();
    let stored: HashMap<&RelativePath, (&ContentHash, &LanguageId)> = previous
        .files
        .iter()
        .map(|file| (&file.path, (&file.content_hash, &file.language)))
        .chain(
            previous
                .skipped
                .iter()
                .map(|file| (&file.path, (&file.content_hash, &file.language))),
        )
        .collect();
    let named = |path: &RelativePath| !narrowed || paths.contains(path);
    let present: HashSet<&RelativePath> = files.iter().map(|file| &file.path).collect();
    let changed = files
        .iter()
        .filter(|file| named(&file.path))
        .filter(|file| stored.get(&file.path) != Some(&(&file.content_hash, &file.language)))
        .count();
    let gone = previous
        .files
        .iter()
        .filter(|file| scope.covers(&file.path, &file.language))
        .filter(|file| named(&file.path) && !present.contains(&file.path))
        .count();
    Some(u32::try_from(changed + gone).unwrap_or(u32::MAX))
}

/// The newest snapshot, if every file of it is still there with the same content and language and
/// no other file came: a scan then has nothing to analyse, resolve or write. The files are
/// compared here, whatever the adapter marked.
///
/// A file the snapshot's scan left out for good is not among the files of the snapshot, so the
/// adapter takes it for new. It is unchanged as well if it looks as it did then (issue #684); a
/// scan of some `paths` sees only those of them that the paths name.
fn unchanged_snapshot(
    files: &[DiscoveredFile],
    previous: &PreviousState,
    paths: &Selection,
) -> Option<SnapshotId> {
    type Seen<'a> = (&'a ContentHash, &'a LanguageId);
    let stored: HashMap<&RelativePath, Seen<'_>> = previous
        .files
        .iter()
        .map(|file| (&file.path, (&file.content_hash, &file.language)))
        .collect();
    let skipped: HashMap<&RelativePath, Seen<'_>> = previous
        .skipped
        .iter()
        .filter(|file| paths.is_empty() || paths.contains(&file.path))
        .map(|file| (&file.path, (&file.content_hash, &file.language)))
        .collect();
    let same = files.len() == stored.len() + skipped.len()
        && files.iter().all(|file| {
            let seen = Some(&(&file.content_hash, &file.language));
            (!file.changed && stored.get(&file.path) == seen) || skipped.get(&file.path) == seen
        });
    previous.snapshot.filter(|_| same)
}

/// Takes the files out of `skipped` that a scan of `paths` does not look at: the new snapshot
/// keeps what the previous one knew of them. A scan of all paths looks at every file.
fn not_looked_at(skipped: &mut Vec<SkippedFile>, paths: &Selection) -> Vec<SkippedFile> {
    if paths.is_empty() {
        return Vec::new();
    }
    let (kept, looked_at) = std::mem::take(skipped)
        .into_iter()
        .partition(|file| !paths.contains(&file.path));
    *skipped = looked_at;
    kept
}

/// How many of `files` the scan compared with the disk: all, or those `paths` name.
fn looked_at(files: &[DiscoveredFile], paths: &Selection) -> u32 {
    if paths.is_empty() {
        return count(files);
    }
    let named = files.iter().filter(|file| paths.contains(&file.path));
    u32::try_from(named.count()).unwrap_or(u32::MAX)
}

/// What becomes of `paths`: those that name no file now and in the previous snapshot, and whether
/// a full scan makes the scan ignore them.
fn report_paths(
    mode: ScanMode,
    files: &[DiscoveredFile],
    previous: &[SourceFile],
    paths: &Selection,
) -> PathsReport {
    let known = files
        .iter()
        .map(|file| &file.path)
        .chain(previous.iter().map(|file| &file.path));
    PathsReport {
        unmatched: paths.unmatched_in(known),
        ignored: !paths.is_empty() && mode == ScanMode::Full,
        left_out: Vec::new(),
        left_out_more: u64::MIN,
    }
}

/// Limits an incremental scan to `paths`: what lies elsewhere is taken over from `previous`
/// unchanged, a new file there is not looked at and a file that is gone there is not removed.
fn limit_to_paths(files: &mut Vec<DiscoveredFile>, previous: &[SourceFile], paths: &Selection) {
    if paths.is_empty() {
        return;
    }
    files.retain(|file| paths.contains(&file.path));
    files.extend(
        previous
            .iter()
            .filter(|file| !paths.contains(&file.path))
            .map(|file| DiscoveredFile {
                path: file.path.clone(),
                language: file.language.clone(),
                content_hash: file.content_hash.clone(),
                changed: false,
            }),
    );
}

/// Analyze: parse and extract, file by file, skipping unchanged files in incremental scans.
pub struct AnalyzeStage {
    /// The parsing adapter.
    pub analyzer: Arc<dyn FileAnalyzer>,
    /// Id allocation for files and symbols.
    pub ids: Arc<IdSequence>,
    /// Most threads that analyse at the same time; 0 means one per core.
    pub max_workers: u32,
    /// Source of the previous snapshot, read again when a file that could not be analysed keeps
    /// its former state.
    pub projects: Arc<dyn ProjectRepository>,
    /// Keeps the check data of the analysed files for the convention step (ADR 0303).
    pub check_data: Option<Arc<CheckDataSink>>,
}

impl Stage for AnalyzeStage {
    type Input = Discovered;
    type Output = Analyzed;

    fn kind(&self) -> StageKind {
        StageKind::Analyze
    }

    fn run(&self, input: Discovered, ctx: &StageContext<'_>) -> Result<Analyzed, Interruption> {
        let Discovered {
            run,
            mut files,
            carried,
        } = input;
        if run.confirms.is_some() {
            return Ok(Analyzed::empty(run, carried));
        }
        let full = run.mode == ScanMode::Full;
        let outcomes = {
            let due: Vec<&DiscoveredFile> =
                files.iter().filter(|file| file.changed || full).collect();
            self.analyze_all(&run, &due, ctx)?
        };
        let mut out = Analyzed::empty(run, carried);
        let mut times: BTreeMap<LanguageId, u64> = BTreeMap::new();
        for outcome in outcomes {
            match outcome {
                Outcome::Done(facts, micros) => {
                    *times.entry(facts.file.language.clone()).or_default() += micros;
                    out.take(*facts);
                }
                Outcome::Skipped(left_out) => out.run.paths_report.left_out.push(left_out),
            }
        }
        if full {
            out.run.parse_micros = times.into_iter().collect();
        }
        self.settle_left_out(&mut out, &mut files)?;
        let for_good = skipped_for_good(&out.run.paths_report.left_out, &files);
        let carried = out.run.skipped.iter().map(still_left_out);
        out.run.paths_report.left_out.extend(carried);
        out.run
            .paths_report
            .left_out
            .extend(self.config_problems(&out.run));
        out.run.skipped.extend(for_good);
        Ok(out)
    }
}

impl Analyzed {
    /// The result of a stage that has analysed nothing yet.
    fn empty(run: ScanRun, carried: Carried) -> Self {
        Self {
            run,
            files: Vec::new(),
            symbols: Vec::new(),
            pending: Vec::new(),
            counts: Vec::new(),
            fingerprints: Vec::new(),
            hashes: Vec::new(),
            carried,
        }
    }

    /// Adds the facts of one analysed file.
    fn take(&mut self, facts: FileFacts) {
        self.files.push(facts.file);
        self.symbols.extend(facts.symbols);
        self.pending.extend(facts.pending);
        self.counts.extend(facts.counts);
        self.fingerprints.extend(facts.fingerprints);
        self.hashes.extend(facts.hashes);
    }
}

/// Whether a failure with `code` concerns the one file only. Such a file is left out and the scan
/// goes on; any other failure (a broken language pack, a bug) stops the scan.
fn leaves_file_out(code: ErrorCode) -> bool {
    LeftOut::CODES.contains(&code)
}

/// The outcome for a file that is left out, with a log line that names it.
fn skipped(file: &DiscoveredFile, code: ErrorCode) -> Outcome {
    tracing::warn!(
        event = LOG_FILE_SKIPPED,
        code = code.id(),
        path = file.path.as_str()
    );
    Outcome::Skipped(LeftOut {
        path: file.path.clone(),
        code,
        kept: false,
    })
}

/// The files among `left_out` whose failure will not pass (an encoding that is not read), with the
/// hash and language the scan found them with. A file whose failure may pass is not among them:
/// the next scan tries it again.
fn skipped_for_good(left_out: &[LeftOut], files: &[DiscoveredFile]) -> Vec<SkippedFile> {
    let for_good: HashMap<&RelativePath, ErrorCode> = left_out
        .iter()
        .filter(|left| !LeftOut::MAY_PASS.contains(&left.code))
        .map(|left| (&left.path, left.code))
        .collect();
    files
        .iter()
        .filter_map(|file| {
            Some(SkippedFile {
                path: file.path.clone(),
                language: file.language.clone(),
                content_hash: file.content_hash.clone(),
                code: *for_good.get(&file.path)?,
            })
        })
        .collect()
}

/// The entry of the list of left-out files for a file that an earlier scan left out for good and
/// this scan did not look at: the snapshot goes on naming it.
fn still_left_out(file: &SkippedFile) -> LeftOut {
    LeftOut {
        path: file.path.clone(),
        code: file.code,
        kept: false,
    }
}

/// The failure for a worker that panicked.
fn internal_failure() -> Interruption {
    Interruption::Failed(CodedError::new(ErrorCode::UnexpectedInternalError))
}

/// What the analysis workers share: the next file to take, the files done and a stop flag.
struct Shared<'a> {
    next: AtomicUsize,
    /// Files done so far. Progress is reported while the lock is held, so the events arrive in
    /// the order of the counts and the last one is `total` of `total`.
    done: Mutex<u32>,
    stopped: AtomicBool,
    /// First id of the block of the first file; file `n` gets the block from `first + n * BLOCK`.
    first_id: u64,
    /// The check data the workers derive (ADR 0303), if the scan keeps it.
    check_data: Option<CheckDataBatch<'a>>,
}

/// The path of the file at `index`, for the log; empty if there is none.
fn path_at(due: &[&DiscoveredFile], index: usize) -> String {
    due.get(index)
        .map(|file| file.path.as_str().to_owned())
        .unwrap_or_default()
}

/// The result of one file, with the index of the file in the list of due files.
type Slot = (usize, Result<Outcome, Interruption>);

/// What became of one file in the analyze stage.
enum Outcome {
    /// The facts of the file with the microseconds its analysis took.
    Done(Box<FileFacts>, u64),
    /// The file could not be analysed and is left out.
    Skipped(LeftOut),
}

impl Shared<'_> {
    /// First id of the block of the file at `index`.
    fn block(&self, index: usize) -> u64 {
        self.first_id + u64::try_from(index).unwrap_or_default() * FILE_ID_BLOCK
    }
}

/// Counts a list as `u64`.
fn count_u64<T>(items: &[T]) -> u64 {
    u64::try_from(items.len()).unwrap_or(u64::MAX)
}

impl AnalyzeStage {
    /// The configuration files of imports that could not be read, as entries of the list of files
    /// left out: their aliases are ignored. Each stays as the previous scan saw it (ADR 0146).
    fn config_problems(&self, run: &ScanRun) -> Vec<LeftOut> {
        self.analyzer
            .module_config_problems(Path::new(run.root.as_str()))
            .into_iter()
            .map(|path| LeftOut {
                path,
                code: ErrorCode::TsconfigUnreadable,
                kept: true,
            })
            .collect()
    }

    /// Decides what the snapshot shows of the files that were left out, and fails the scan if it
    /// would show no file at all: a project in which nothing can be analysed (every file in an
    /// encoding that is not read, say) must not look like a scan that worked.
    fn settle_left_out(
        &self,
        out: &mut Analyzed,
        files: &mut [DiscoveredFile],
    ) -> Result<(), CodedError> {
        let Some(first) = out.run.paths_report.left_out.first().map(|left| left.code) else {
            return Ok(());
        };
        self.keep_previous(out, files)?;
        let kept: HashSet<RelativePath> = out
            .carried
            .files
            .iter()
            .map(|file| file.path.clone())
            .collect();
        for left in &mut out.run.paths_report.left_out {
            left.kept = kept.contains(&left.path);
            if !left.kept {
                // An incremental scan must not carry the stale row of the file over.
                out.carried.removed.push(left.path.clone());
            }
        }
        if out.files.is_empty() && kept.is_empty() {
            return Err(CodedError::new(first));
        }
        Ok(())
    }

    /// Gives the files whose failure may pass (a busy machine, a locked file) their former state
    /// back, so that their symbols, references, notes and critical marks do not vanish for one
    /// scan. The previous snapshot is split again with them as unchanged. Their stored content
    /// hash stays the old one, so the next scan tries them again.
    ///
    /// A full scan goes on as an incremental one in which every other file changed, which gives
    /// what a full scan gives for those and the former state for these (see [`Carried`]). It
    /// cannot when the previous snapshot holds other naming rules or no names: then the files
    /// are left out.
    fn keep_previous(
        &self,
        out: &mut Analyzed,
        files: &mut [DiscoveredFile],
    ) -> Result<(), CodedError> {
        let may_pass: HashSet<&RelativePath> = out
            .run
            .paths_report
            .left_out
            .iter()
            .filter(|left| LeftOut::MAY_PASS.contains(&left.code))
            .map(|left| &left.path)
            .collect();
        if may_pass.is_empty() {
            return Ok(());
        }
        let state = self.projects.latest_state(out.run.project.id)?;
        let Some(snapshot) = state.snapshot else {
            return Ok(());
        };
        if out.run.mode == ScanMode::Full && !self.can_follow(&out.run, &state)? {
            return Ok(());
        }
        let full = out.run.mode == ScanMode::Full;
        for file in files.iter_mut() {
            if may_pass.contains(&file.path) {
                file.changed = false;
            } else if full {
                file.changed = true;
            }
        }
        let bases = self.projects.stored_names(snapshot, StoredNames::Bases)?;
        out.carried = Carried::from_previous(files, state, bases, self.projects.as_ref())?;
        if full {
            // The times of a scan that missed a file are not those of a full scan.
            out.run.parse_micros.clear();
            out.run.mode = ScanMode::Incremental;
        }
        Ok(())
    }

    /// Whether a full scan can build on the previous snapshot: it holds the names as written, and
    /// they were made under the naming rules of this run (the same test the discover stage makes
    /// for an incremental scan).
    fn can_follow(&self, run: &ScanRun, state: &PreviousState) -> Result<bool, CodedError> {
        if !state.names_stored {
            return Ok(false);
        }
        let kept = self.projects.latest_naming_rules(run.project.id)?;
        Ok(kept.unwrap_or_default() == run.naming_rules)
    }

    /// What the workers share for the files `due`: ids for each, the counters and the batch of
    /// check data.
    fn shared_for(&self, due: &[&DiscoveredFile]) -> Shared<'_> {
        Shared {
            next: AtomicUsize::new(FIRST_INDEX),
            done: Mutex::new(NONE_DONE),
            first_id: self.ids.reserve(count_u64(due) * FILE_ID_BLOCK),
            stopped: AtomicBool::new(false),
            check_data: self.check_data.as_ref().map(|sink| sink.batch()),
        }
    }

    /// Analyses the files on all cores. The result keeps the order of `due`; the first failure
    /// stops the other workers.
    fn analyze_all(
        &self,
        run: &ScanRun,
        due: &[&DiscoveredFile],
        ctx: &StageContext<'_>,
    ) -> Result<Vec<Outcome>, Interruption> {
        let shared = self.shared_for(due);
        let workers = analyze_workers(self.max_workers).min(due.len().max(MIN_WORKERS));
        let watch = Watch::new(workers);
        let (shared_ref, watch_ref) = (&shared, &watch);
        let (finished, watching) = mpsc::channel();
        let mut slots: Vec<Slot> = thread::scope(|scope| {
            scope.spawn(move || {
                watch_ref.watch(due.len(), &watching, |index| path_at(due, index));
            });
            let handles: Vec<_> = (0..workers)
                .map(|worker| {
                    scope.spawn(move || self.work(worker, (run, due), (shared_ref, watch_ref), ctx))
                })
                .collect();
            let mut all = Vec::new();
            for handle in handles {
                match handle.join() {
                    Ok(mut done) => all.append(&mut done),
                    Err(_) => all.push((usize::MAX, Err(internal_failure()))),
                }
            }
            drop(finished);
            all
        });
        watch.summary(due.len(), ctx.is_cancelled());
        if let Some(batch) = shared.check_data {
            // Rows are kept by content, so those of a scan that stops now are as good as any.
            batch.keep(run.project.id);
        }
        slots.sort_by_key(|(index, _)| *index);
        slots.into_iter().map(|(_, result)| result).collect()
    }

    /// One worker: takes files until none is left or another worker failed.
    fn work(
        &self,
        worker: usize,
        (run, due): (&ScanRun, &[&DiscoveredFile]),
        (shared, watch): (&Shared, &Watch),
        ctx: &StageContext<'_>,
    ) -> Vec<Slot> {
        let total = count(due);
        let mut mine = Vec::new();
        while !shared.stopped.load(Ordering::Relaxed) {
            let index = shared.next.fetch_add(INDEX_STEP, Ordering::Relaxed);
            let Some(file) = due.get(index) else { break };
            watch.begin(worker, index);
            let started = Instant::now();
            let result = self.analyze_one(
                run,
                file,
                (shared.block(index), shared.check_data.as_ref()),
                ctx,
            );
            if watch.end(worker, started.elapsed()) {
                log_slow(file.path.as_str(), started.elapsed());
            }
            shared.stopped.fetch_or(result.is_err(), Ordering::Relaxed);
            let waiting = Instant::now();
            let mut done = shared.done.lock().unwrap_or_else(PoisonError::into_inner);
            *done += DONE_STEP;
            ctx.progress(*done, total);
            let counted = *done;
            drop(done);
            watch.waited(waiting.elapsed(), counted);
            mine.push((index, result));
        }
        mine
    }

    /// Analyses one file with ids from its own block, so that the ids of a scan do not depend on
    /// which worker was faster.
    fn analyze_one(
        &self,
        run: &ScanRun,
        file: &DiscoveredFile,
        (first_id, check_data): (u64, Option<&CheckDataBatch<'_>>),
        ctx: &StageContext<'_>,
    ) -> Result<Outcome, Interruption> {
        if ctx.is_cancelled() {
            return Err(Interruption::Cancelled);
        }
        let ids = IdSequence::starting_at(first_id);
        let request = AnalyzeRequest {
            root: &run.root,
            snapshot: run.snapshot,
            file,
            ids: &ids,
            starting_folder: run.starting_folder.as_ref(),
            packages: &run.packages,
        };
        let started = Instant::now();
        let facts = match self.analyzer.analyze(&request) {
            Ok(facts) => facts,
            Err(cause) if leaves_file_out(cause.code()) => return Ok(skipped(file, cause.code())),
            Err(cause) => return Err(cause.into()),
        };
        let micros = u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX);
        if ids.peek() - first_id > FILE_ID_BLOCK {
            return Err(internal_failure());
        }
        if let Some(batch) = check_data {
            batch.derive(&run.root, &facts);
        }
        Ok(Outcome::Done(Box::new(facts), micros))
    }
}

/// Resolve: map pending names to symbols after the global symbol table is complete.
pub struct ResolveStage {
    /// Source of the stored names of the previous snapshot.
    pub projects: Arc<dyn ProjectRepository>,
    /// The resolver strategy.
    pub resolver: Arc<dyn ReferenceResolver>,
    /// Tells which files are test files.
    pub analyzer: Arc<dyn FileAnalyzer>,
    /// Id allocation for references.
    pub ids: Arc<IdSequence>,
}

impl Stage for ResolveStage {
    type Input = Analyzed;
    type Output = Resolved;

    fn kind(&self) -> StageKind {
        StageKind::Resolve
    }

    fn run(&self, input: Analyzed, ctx: &StageContext<'_>) -> Result<Resolved, Interruption> {
        if input.run.confirms.is_some() {
            return Ok(Resolved::without_references(input));
        }
        self.resolve(input, ctx)
    }
}

impl Resolved {
    /// What the stage gives a scan that found nothing changed: no name is resolved again.
    fn without_references(input: Analyzed) -> Self {
        Self {
            run: input.run,
            files: input.files,
            symbols: input.symbols,
            references: Vec::new(),
            pending: input.pending,
            counts: input.counts,
            fingerprints: input.fingerprints,
            hashes: input.hashes,
            carried: input.carried,
            given_up: u64::MIN,
            crate_roots: Vec::new(),
        }
    }
}

impl ResolveStage {
    /// Resolves the names of the changed files and the names of unchanged files that the change
    /// reaches.
    fn resolve(&self, input: Analyzed, ctx: &StageContext<'_>) -> Result<Resolved, Interruption> {
        let Analyzed {
            run,
            files,
            symbols,
            pending,
            counts,
            fingerprints,
            hashes,
            mut carried,
        } = input;
        let due = carried.due_names((&symbols, &pending), self.projects.as_ref())?;
        let names: Vec<PendingReference> = pending.iter().chain(&due).cloned().collect();
        let total = count(&names);
        ctx.progress(0, total);
        let table = level_one_symbols(&carried.symbols, &symbols);
        let (resolved, crate_roots) = self.resolve_in_workspace(
            (&table, &names),
            (&run.root, files.iter().chain(&carried.files).collect()),
            ctx,
        )?;
        let given_up = resolved.given_up;
        let references = carried.reconcile(resolved.references, self.projects.as_ref())?;
        log_discarded(&carried);
        ctx.progress(total, total);
        Ok(Resolved {
            run,
            files,
            symbols,
            references,
            pending,
            counts,
            fingerprints,
            hashes,
            carried,
            given_up,
            crate_roots,
        })
    }

    /// Resolves `names` against `table` in the workspace that the `files` of `root` make, with the
    /// dependencies on packages that no symbol names, and gives the root modules of its packages.
    fn resolve_in_workspace(
        &self,
        (table, names): (&[Symbol], &[PendingReference]),
        (root, files): (&FolderPath, Vec<&SourceFile>),
        ctx: &StageContext<'_>,
    ) -> Result<(crate::ports::Resolution, Vec<CrateRoot>), Interruption> {
        let workspace = self.workspace(root, &files);
        let reach = self.reach(&workspace, &files);
        let mut resolved = self.resolve_names(table, names, &reach, ctx)?;
        let roots = workspace.roots(&files, table);
        let edges = workspace.imports(
            names,
            (&resolved.references, &roots),
            (&reach.package_of, &self.ids),
        );
        resolved.references.extend(edges);
        Ok((resolved, roots))
    }

    /// Resolves `names` against `table`.
    fn resolve_names(
        &self,
        table: &[Symbol],
        names: &[PendingReference],
        reach: &Reach,
        ctx: &StageContext<'_>,
    ) -> Result<crate::ports::Resolution, Interruption> {
        Ok(self
            .resolver
            .resolve(table, names, reach, (&self.ids, ctx.cancel_token()))?)
    }

    /// The packages of the workspace below `root`, found from the paths of `files`.
    fn workspace(&self, root: &FolderPath, files: &[&SourceFile]) -> Workspace {
        let paths: Vec<RelativePath> = files.iter().map(|file| file.path.clone()).collect();
        Workspace::new(self.analyzer.workspace_crates(root, &paths))
    }

    /// What a name written in one of `files` may reach.
    fn reach(&self, workspace: &Workspace, files: &[&SourceFile]) -> Reach {
        let mut reach = Reach {
            test_files: self.test_files(files.iter().copied()),
            example_files: files
                .iter()
                .filter(|file| is_example_path(&file.path))
                .map(|file| file.id)
                .collect(),
            families: self.families(files.iter().copied()),
            global_files: self.global_files(files.iter().copied()),
            reached_member_files: self.reached_member_files(files.iter().copied()),
            ..Reach::default()
        };
        workspace.reach(files.iter().copied(), &mut reach);
        if reach.package_names.is_empty() {
            reach.unmanifested_files = self.unmanifested_files(files.iter().copied());
        }
        reach
    }

    /// Ids of the files among `files` whose language reads its packages from manifests.
    fn unmanifested_files<'a>(
        &self,
        files: impl Iterator<Item = &'a SourceFile>,
    ) -> HashSet<FileId> {
        files
            .filter(|file| self.analyzer.has_workspace_rules(&file.language))
            .map(|file| file.id)
            .collect()
    }

    /// The language family of each of `files` (names of one family reach each other).
    fn families<'a>(&self, files: impl Iterator<Item = &'a SourceFile>) -> HashMap<FileId, String> {
        files
            .map(|file| {
                (
                    file.id,
                    self.analyzer.file_family(&file.language, &file.path),
                )
            })
            .collect()
    }

    /// Ids of the files among `files` for which `wanted` holds.
    fn ids_where<'a>(
        files: impl Iterator<Item = &'a SourceFile>,
        wanted: impl Fn(&SourceFile) -> bool,
    ) -> HashSet<FileId> {
        files
            .filter(|file| wanted(file))
            .map(|file| file.id)
            .collect()
    }

    /// Ids of the files among `files` whose language sees its top-level names everywhere.
    fn global_files<'a>(&self, files: impl Iterator<Item = &'a SourceFile>) -> HashSet<FileId> {
        Self::ids_where(files, |file| self.analyzer.names_are_global(&file.language))
    }

    /// Ids of the files among `files` whose language looks for a member of an unknown receiver
    /// among the symbols that the file reaches first (ADR 0309).
    fn reached_member_files<'a>(
        &self,
        files: impl Iterator<Item = &'a SourceFile>,
    ) -> HashSet<FileId> {
        Self::ids_where(files, |file| self.analyzer.members_by_reach(&file.language))
    }

    /// Ids of the files among `files` that are test files of their language.
    fn test_files<'a>(&self, files: impl Iterator<Item = &'a SourceFile>) -> HashSet<FileId> {
        Self::ids_where(files, |file| {
            self.analyzer.is_test_file(&file.language, &file.path)
        })
    }
}

/// Measure: compute the metrics.
pub struct MeasureStage {
    /// The metrics strategy.
    pub calculator: Arc<dyn MetricsCalculator>,
}

impl Stage for MeasureStage {
    type Input = Resolved;
    type Output = Measured;

    fn kind(&self) -> StageKind {
        StageKind::Measure
    }

    fn run(&self, input: Resolved, ctx: &StageContext<'_>) -> Result<Measured, Interruption> {
        if input.run.confirms.is_some() {
            // Nothing changed, so every stored value still holds.
            return Ok(Measured::with(input, Vec::new()));
        }
        let symbols: Vec<Symbol> = input
            .carried
            .symbols
            .iter()
            .chain(&input.symbols)
            .cloned()
            .collect();
        let references: Vec<Reference> = input
            .carried
            .references
            .iter()
            .chain(&input.references)
            .copied()
            .collect();
        let total = count(&symbols);
        ctx.progress(0, total);
        let metrics =
            self.calculator
                .measure(&symbols, &references, &input.carried.pairs, &input.counts)?;
        ctx.progress(total, total);
        Ok(Measured::with(input, metrics))
    }
}

impl Measured {
    /// What was resolved, with the measured values.
    fn with(input: Resolved, metrics: Vec<Metric>) -> Self {
        Self {
            run: input.run,
            files: input.files,
            symbols: input.symbols,
            references: input.references,
            pending: input.pending,
            metrics,
            fingerprints: input.fingerprints,
            hashes: input.hashes,
            carried: input.carried,
            given_up: input.given_up,
            crate_roots: input.crate_roots,
        }
    }
}

/// Persist: write the snapshot. This is the only stage with a side effect outside the process,
/// and it does not start once the scan is cancelled.
pub struct PersistStage {
    /// The storage adapter.
    pub store: Arc<dyn SnapshotStore>,
    /// Source of the creation time.
    pub clock: Arc<dyn Clock>,
    /// Most files the result names when they were left out; the others are counted.
    pub max_left_out_listed: u32,
}

/// Output of the persist stage.
#[derive(Debug, Clone, PartialEq)]
pub struct Persisted {
    /// The snapshot as stored.
    pub snapshot: Snapshot,
    /// Local folder with the files, which level 2 runs its indexers in.
    pub root: FolderPath,
    /// Keeps the shared clone in place for as long as level 2 reads it (issue #1985): whoever
    /// runs level 2 keeps this until the run has ended.
    pub hold: SourceHold,
    /// What the scan wants to tell besides its result: one entry per code, with a count.
    pub warnings: Vec<ScanWarning>,
    /// What became of the paths of the scan.
    pub paths: PathsReport,
    /// Whether the scan found nothing changed and wrote no snapshot: `snapshot` is the newest one
    /// as it was, confirmed by this scan.
    pub unchanged: bool,
}

impl Persisted {
    /// The end of a scan that wrote `snapshot`; `kept` is its folder and the hold of its source.
    fn written(
        snapshot: Snapshot,
        (root, hold): (FolderPath, SourceHold),
        (warnings, paths): (Vec<ScanWarning>, PathsReport),
    ) -> Self {
        Self {
            snapshot,
            root,
            hold,
            warnings,
            paths,
            unchanged: false,
        }
    }
}

/// Writes one log line per warning of the scan.
fn log_warnings(warnings: &[ScanWarning]) {
    for warning in warnings {
        tracing::warn!(
            event = LOG_SCAN_WARNING,
            code = warning.code.id(),
            count = warning.count
        );
    }
}

/// The places that match several symbols and the warnings of a measured scan: those of its
/// references and one per code of the files it left out.
fn scan_warnings(input: &Measured) -> (u64, Vec<ScanWarning>) {
    let ambiguous = input.carried.ambiguous_places(&input.references);
    let mut warnings = warnings_of(ambiguous, input.given_up);
    add_ambiguity_detail(&mut warnings, input);
    warnings.extend(left_out_warnings(&input.run.paths_report.left_out));
    warnings.extend(syntax_error_warning(&input.files, &input.carried.files));
    warnings.extend(legacy_text_warning(&input.files, &input.carried.files));
    (ambiguous, warnings)
}

/// Gives the warning `RES-301` its share of all places and its most ambiguous names (ADR 0163).
/// The names come from the symbols of the files this scan analysed and from the kept ones. The
/// detail is given only if the scan read every ambiguous place of the snapshot.
fn add_ambiguity_detail(warnings: &mut [ScanWarning], input: &Measured) {
    let Some(warning) = warnings
        .iter_mut()
        .find(|warning| warning.code == ErrorCode::AmbiguousReference)
    else {
        return;
    };
    let names: HashMap<SymbolId, &str> = input
        .symbols
        .iter()
        .chain(&input.carried.symbols)
        .map(|symbol| (symbol.id, symbol.name.as_str()))
        .collect();
    let profile = input.carried.ambiguity(
        &input.references,
        |id| names.get(&id).map(|name| (*name).to_owned()),
        AMBIGUOUS_NAMES_LISTED,
    );
    // An incremental scan that keeps the count of untouched files does not read their references
    // (ADR 0086): it can neither name the places nor give their share, so it gives the count only.
    if !input.carried.read_every_reference() || profile.places != warning.count {
        return;
    }
    let share = profile.places.saturating_mul(PER_MILLE_BASE) / profile.total.max(1);
    warning.detail = Some(WarningDetail {
        share_per_mille: u32::try_from(share).unwrap_or(u32::MAX),
        names: profile.names,
    });
}

/// The warning `code` for the files of the snapshot that `wanted` picks, changed and kept ones, or
/// none if there are no such files.
fn file_warning(
    code: ErrorCode,
    (changed, kept): (&[SourceFile], &[SourceFile]),
    wanted: fn(&SourceFile) -> bool,
) -> Option<ScanWarning> {
    let count = changed
        .iter()
        .chain(kept)
        .filter(|file| wanted(file))
        .count();
    (count > 0).then(|| ScanWarning {
        code,
        count: u64::try_from(count).unwrap_or(u64::MAX),
        detail: None,
    })
}

/// The warning for the files that the parser read with syntax errors (`PRS-103`).
fn syntax_error_warning(changed: &[SourceFile], kept: &[SourceFile]) -> Option<ScanWarning> {
    let files = (changed, kept);
    file_warning(
        ErrorCode::FileSyntaxErrors,
        files,
        SourceFile::has_syntax_errors,
    )
}

/// The warning for the files that were read as Windows-1252 (`PRS-105`, ADR 0214).
fn legacy_text_warning(changed: &[SourceFile], kept: &[SourceFile]) -> Option<ScanWarning> {
    let files = (changed, kept);
    file_warning(ErrorCode::FileReadAsWindows1252, files, |file| {
        file.legacy_text
    })
}

/// The warnings of a scan over all references of the snapshot, changed and kept ones.
///
/// `given_up` counts only the places resolved in this scan: an incremental scan does not know how
/// many a kept file gave up before.
fn warnings_of(ambiguous: u64, given_up: u64) -> Vec<ScanWarning> {
    let found = [
        (ErrorCode::AmbiguousReference, ambiguous),
        (ErrorCode::NameTooCommon, given_up),
    ];
    found
        .into_iter()
        .filter(|(_, count)| *count > 0)
        .map(|(code, count)| ScanWarning {
            code,
            count,
            detail: None,
        })
        .collect()
}

/// The report with at most `most` files that were left out by name; the others are counted.
fn listed(mut paths: PathsReport, most: u32) -> PathsReport {
    let most = usize::try_from(most).unwrap_or(usize::MAX);
    let more = paths.left_out.len().saturating_sub(most);
    paths.left_out.truncate(most);
    paths.left_out_more = u64::try_from(more).unwrap_or(u64::MAX);
    paths
}

/// One warning per code of the files that were left out, with the number of files, in the order
/// the codes first came up.
fn left_out_warnings(left_out: &[LeftOut]) -> Vec<ScanWarning> {
    let mut warnings: Vec<ScanWarning> = Vec::new();
    for left in left_out {
        match warnings.iter_mut().find(|known| known.code == left.code) {
            Some(known) => known.count += LEFT_OUT_STEP,
            None => warnings.push(ScanWarning {
                code: left.code,
                count: LEFT_OUT_STEP,
                detail: None,
            }),
        }
    }
    warnings
}

impl Stage for PersistStage {
    type Input = Measured;
    type Output = Persisted;

    fn kind(&self) -> StageKind {
        StageKind::Persist
    }

    fn run(&self, input: Measured, ctx: &StageContext<'_>) -> Result<Persisted, Interruption> {
        ctx.progress(0, 1);
        if let Some(snapshot) = input.run.confirms {
            return self
                .confirm(input, snapshot)
                .inspect(|_| ctx.progress(1, 1));
        }
        let kept = (input.run.root.clone(), input.run.hold.clone());
        let snapshot = snapshot_of(&input, self.clock.now());
        let (ambiguous, warnings) = scan_warnings(&input);
        let paths = listed(input.run.paths_report, self.max_left_out_listed);
        let data = SnapshotData {
            snapshot,
            files: input.files,
            symbols: input.symbols,
            references: input.references,
            metrics: input.metrics,
            fingerprints: input.fingerprints,
            hashes: input.hashes,
            removed: input.carried.removed,
            pending: input.pending,
            dropped_references: input.carried.dropped,
            naming_rules: input.run.naming_rules,
            parse_micros: input.run.parse_micros,
            began: input.run.began,
            files_changed: input.run.files_changed,
            warnings: warnings.clone(),
            ambiguous_places: Some(ambiguous),
            left_out: paths.left_out.clone(),
            skipped: input.run.skipped,
            base_kept: input.run.base.as_ref().map(|base| base.kept),
        };
        let stored = self.write(data, (&input.crate_roots, &input.run.refs), ctx)?;
        log_warnings(&warnings);
        ctx.progress(1, 1);
        Ok(Persisted::written(stored, kept, (warnings, paths)))
    }
}

impl PersistStage {
    /// Writes the snapshot and lets the stage tell which step of the write it is in.
    fn write(
        &self,
        data: SnapshotData,
        (roots, refs): (&[CrateRoot], &ScanRefs),
        ctx: &StageContext<'_>,
    ) -> Result<Snapshot, Interruption> {
        let stored = self
            .store
            .persist_with_steps(data, &|step| ctx.step(step))?;
        self.store.save_crate_roots(stored.id, roots)?;
        label_scan(&*self.store, stored.id, refs);
        Ok(stored)
    }

    /// The end of a scan that found nothing changed: `snapshot` stays as it is and gets the time
    /// and commit of this scan. If another process wrote a snapshot meanwhile, the scan fails with
    /// `STO-302` and can be run again.
    fn confirm(&self, input: Measured, snapshot: SnapshotId) -> Result<Persisted, Interruption> {
        let scan = Confirmation {
            project: input.run.project.id,
            snapshot,
            at: self.clock.now(),
            commit: input.run.commit,
            began: input.run.began,
            mode: input.run.mode,
        };
        let confirmed = self
            .store
            .confirm(&scan)?
            .ok_or_else(|| CodedError::new(ErrorCode::TransactionConflict))?;
        label_scan(&*self.store, snapshot, &input.run.refs);
        let mut paths = input.run.paths_report;
        paths.left_out_more =
            left_out_count(&confirmed.warnings).saturating_sub(count_u64(&confirmed.left_out));
        paths.left_out = confirmed.left_out;
        Ok(Persisted {
            snapshot: confirmed.snapshot,
            root: input.run.root,
            hold: input.run.hold,
            warnings: confirmed.warnings,
            paths,
            unchanged: true,
        })
    }
}

/// Records the branch and tag of the scan that has just written or confirmed `snapshot`. They are
/// a label, not a result: if they cannot be stored the scan still stands, so the failure is logged
/// and nothing more (ADR 0263).
fn label_scan(store: &dyn SnapshotStore, snapshot: SnapshotId, refs: &ScanRefs) {
    if let Err(error) = store.label_scan(snapshot, refs) {
        tracing::warn!(snapshot = snapshot.get(), code = error.code().id());
    }
}

/// How many files the scan behind `warnings` left out in all.
fn left_out_count(warnings: &[ScanWarning]) -> u64 {
    warnings
        .iter()
        .filter(|warning| LeftOut::CODES.contains(&warning.code))
        .map(|warning| warning.count)
        .sum()
}

/// The snapshot row of a run: who it belongs to and how many files, symbols and references it holds.
fn snapshot_of(input: &Measured, created: Timestamp) -> Snapshot {
    Snapshot {
        id: input.run.snapshot,
        project: input.run.project.id,
        commit: input.run.commit.clone(),
        created,
        mode: input.run.mode,
        stats: SnapshotStats {
            files: count(&input.files) + count(&input.carried.files),
            symbols: count(&input.symbols) + count(&input.carried.symbols),
            references: count(&input.references) + count(&input.carried.references),
        },
    }
}

/// The symbols the resolver looks names up in. Symbols that level 2 created are not names level 1
/// resolves to (ADR 0055, decision 5): the result of a scan must not depend on whether level 2 ran
/// before.
fn level_one_symbols(carried: &[Symbol], fresh: &[Symbol]) -> Vec<Symbol> {
    carried
        .iter()
        .chain(fresh)
        .filter(|symbol| symbol.origin == SymbolOrigin::Syntax)
        .cloned()
        .collect()
}
