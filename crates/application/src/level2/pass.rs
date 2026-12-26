//! The second pass of a scan: runs the indexer of each language, if the user allowed it, and
//! replaces the level 1 references of the files it checked where it answers (ADR 0033).
//!
//! The pass never fails the scan. Whatever goes wrong, the snapshot of level 1 stays as it was
//! written and the report says why a language was skipped.

use std::collections::{BTreeMap, HashSet};
use std::error::Error;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{
    FileId, FolderPath, LanguageId, Level2Stage, Principal, Project, ProjectId, Reference,
    RelativePath, Snapshot, SourceFile, Span, Symbol, SymbolId,
};

use super::authorize_run;
use super::renumber::renumbered;
use super::report::{LanguageReport, Level2Outcome, Level2Result, Skipped};
use super::tally::{LanguageCount, Split, Tally};
use crate::cancel::CancelToken;
use crate::config::Level2;
use crate::consts::{
    LOG_LEVEL2_IMPORT_FAILED, LOG_LEVEL2_REST_RUN_FAILED, LOG_LEVEL2_SECOND_RUN_FAILED,
    LOG_LEVEL2_WORKSPACE_DONE, LOG_LEVEL2_WORKSPACES,
};
use crate::error::CodedError;
use crate::events::{Event, EventBus, Level2Progressed};
use crate::ids::{IdSequence, ProjectIds, project_of_snapshot};
use crate::ports::{
    ConsentStore, FileDiscovery, ImportLimits, ImportRequest, Imported, IndexJob, IndexLimits,
    IndexRunner, IndexerSpec, IndexerStatus, Level2Replacement, PreviousIndex, ProjectRepository,
    ReferenceImporter, RunPermit, SnapshotStore, StoredNames,
};

/// Where a run takes the limits of an indexer from, when they may change while the program runs
/// (ADR 0103).
pub trait LimitSource: Send + Sync {
    /// The limits of one run of the indexer called `indexer`, as they are now.
    fn limits_of(&self, indexer: &str) -> IndexLimits;
    /// The limits of the import of an index, as they are now (ADR 0167).
    fn import_limits(&self) -> ImportLimits;
}

/// The ports and settings of the second pass, wired by the composition root.
pub struct Level2Pass {
    /// Starts the indexers.
    pub runner: Arc<dyn IndexRunner>,
    /// Reads an index and maps it.
    pub importer: Arc<dyn ReferenceImporter>,
    /// The consent of the user.
    pub consent: Arc<dyn ConsentStore>,
    /// Hashes the files again after the run.
    pub discovery: Arc<dyn FileDiscovery>,
    /// Reads the snapshot that was just written.
    pub projects: Arc<dyn ProjectRepository>,
    /// Writes the new references.
    pub store: Arc<dyn SnapshotStore>,
    /// Ids of the new references, one sequence for each project.
    pub ids: Arc<ProjectIds>,
    /// Largest source file whose text the importer may read, in bytes (the scan's own limit).
    pub max_file_bytes: u64,
    /// The settings of the user (`level2.*`).
    pub settings: Level2,
    /// Reads the limits of an indexer again for every run; `None` keeps those of `settings`.
    pub limits: Option<Arc<dyn LimitSource>>,
    /// How to run the indexer of each language that has one. Languages that name the same
    /// indexer (TypeScript, JavaScript and TSX; Java and Kotlin) share one run.
    pub indexers: Vec<(LanguageId, IndexerSpec)>,
    /// Further runs of the indexer of a language for the code of other operating systems (ADR 0266):
    /// each is run after the first one in the same workspace and adds what it shows.
    pub second_runs: Vec<(LanguageId, IndexerSpec)>,
    /// Where the run tells which language it works on (ADR 0072).
    pub events: EventBus,
}

/// The languages that one run of one indexer covers.
struct Group<'a> {
    spec: &'a IndexerSpec,
    languages: Vec<&'a LanguageId>,
}

/// What every group of one scan has in common.
struct Scan<'a> {
    principal: &'a Principal,
    snapshot: &'a Snapshot,
    project: Project,
    root: &'a FolderPath,
    cancel: &'a CancelToken,
    files: Vec<SourceFile>,
    index: PreviousIndex,
}

impl Level2Pass {
    /// Runs the indexers for the languages of `snapshot`, whose files lie in `root`, and reports
    /// per language. After a cancel the run in progress is killed and the rest is skipped.
    #[must_use]
    pub fn run(
        &self,
        principal: &Principal,
        snapshot: &Snapshot,
        root: &FolderPath,
        cancel: &CancelToken,
    ) -> Level2Result {
        self.run_only(principal, (snapshot, root), cancel, None)
    }

    /// Like [`Level2Pass::run`], but with `only` set it covers that language alone: the others
    /// are neither run nor reported.
    #[must_use]
    pub fn run_only(
        &self,
        principal: &Principal,
        (snapshot, root): (&Snapshot, &FolderPath),
        cancel: &CancelToken,
        only: Option<&LanguageId>,
    ) -> Level2Result {
        let scan = match self.load(principal, snapshot, root, cancel) {
            Ok(scan) => scan,
            Err(cause) => {
                return Level2Result {
                    reports: self.skip_all(snapshot.project, only, &Skipped::Failed(cause.code())),
                    snapshot: snapshot.clone(),
                };
            }
        };
        let present: HashSet<&LanguageId> = scan
            .files
            .iter()
            .map(|file| &file.language)
            .filter(|language| only.is_none_or(|one| one == *language))
            .collect();
        let mut result = Level2Result {
            reports: Vec::new(),
            snapshot: snapshot.clone(),
        };
        for group in self.groups(&present) {
            let (outcome, fresh, split) = self.outcome(&scan, &group);
            if let (Level2Outcome::Checked { .. }, Some(fresh)) = (&outcome, fresh) {
                result.snapshot = fresh;
            }
            result
                .reports
                .extend(group.languages.iter().map(|language| LanguageReport {
                    language: (*language).clone(),
                    outcome: of_language(&outcome, split.get(*language)),
                }));
        }
        result
    }

    fn load<'a>(
        &self,
        principal: &'a Principal,
        snapshot: &'a Snapshot,
        root: &'a FolderPath,
        cancel: &'a CancelToken,
    ) -> Result<Scan<'a>, CodedError> {
        Ok(Scan {
            principal,
            snapshot,
            project: self.projects.project(snapshot.project)?,
            root,
            cancel,
            files: self.projects.latest_files(snapshot.project)?,
            index: self.projects.latest_index(snapshot.project)?,
        })
    }

    /// Whether `principal` may run the indexers of `project` now (`authorize_run`), without
    /// running anything. The run asks again when it starts, so a consent that goes away in
    /// between is honoured.
    ///
    /// # Errors
    /// `NotPermitted` (`SEC-403`) or `NotConfirmed` (`SEC-301`).
    pub fn authorize(
        &self,
        principal: &Principal,
        project: &Project,
        root: &FolderPath,
    ) -> Result<(), Skipped> {
        authorize_run(principal, &self.settings, &self.consent, project, root)
            .map(|_| ())
            .map_err(Skipped::from)
    }

    /// The languages that have an indexer.
    pub fn languages(&self) -> impl Iterator<Item = &LanguageId> {
        self.indexers.iter().map(|(language, _)| language)
    }

    fn announce(&self, snapshot: &Snapshot, group: &Group<'_>, stage: Level2Stage) {
        let Some(language) = group.languages.first() else {
            return;
        };
        self.events
            .publish(&Event::Level2Progressed(Level2Progressed {
                project: snapshot.project,
                language: (*language).clone(),
                group: group.languages.iter().map(|one| (*one).clone()).collect(),
                stage,
            }));
    }

    /// The languages that have an indexer and files in the latest snapshot of `project`. If the
    /// files cannot be read, all languages with an indexer, so that no skip goes unreported.
    #[must_use]
    pub fn languages_in(&self, project: ProjectId, only: Option<&LanguageId>) -> Vec<&LanguageId> {
        let present: Option<HashSet<LanguageId>> = self
            .projects
            .latest_files(project)
            .ok()
            .map(|files| files.into_iter().map(|file| file.language).collect());
        self.languages()
            .filter(|language| only.is_none_or(|one| one == *language))
            .filter(|language| present.as_ref().is_none_or(|set| set.contains(*language)))
            .collect()
    }

    fn skip_all(
        &self,
        project: ProjectId,
        only: Option<&LanguageId>,
        reason: &Skipped,
    ) -> Vec<LanguageReport> {
        self.languages_in(project, only)
            .into_iter()
            .map(|language| LanguageReport {
                language: language.clone(),
                outcome: Level2Outcome::Skipped(reason.clone()),
            })
            .collect()
    }

    /// The indexers grouped by name, for the languages that have files.
    fn groups(&self, present: &HashSet<&LanguageId>) -> Vec<Group<'_>> {
        let mut by_name: BTreeMap<&str, Group<'_>> = BTreeMap::new();
        for (language, spec) in &self.indexers {
            if present.contains(language) {
                by_name
                    .entry(spec.name.as_str())
                    .or_insert_with(|| Group {
                        spec,
                        languages: Vec::new(),
                    })
                    .languages
                    .push(language);
            }
        }
        by_name.into_values().collect()
    }

    fn outcome(
        &self,
        scan: &Scan<'_>,
        group: &Group<'_>,
    ) -> (Level2Outcome, Option<Snapshot>, Split) {
        if scan.cancel.is_cancelled() {
            return (
                Level2Outcome::Skipped(Skipped::Cancelled),
                None,
                Split::new(),
            );
        }
        match self.try_group(scan, group) {
            Ok((outcome, snapshot, split)) => (outcome, Some(snapshot), split),
            Err(skipped) => (Level2Outcome::Skipped(skipped), None, Split::new()),
        }
    }

    fn try_group(
        &self,
        scan: &Scan<'_>,
        group: &Group<'_>,
    ) -> Result<(Level2Outcome, Snapshot, Split), Skipped> {
        let permit = authorize_run(
            scan.principal,
            &self.settings,
            &self.consent,
            &scan.project,
            scan.root,
        )
        .map_err(Skipped::from)?;
        let files: Vec<SourceFile> = scan
            .files
            .iter()
            .filter(|file| group.languages.contains(&&file.language))
            .cloned()
            .collect();
        let paths: Vec<&RelativePath> = files.iter().map(|file| &file.path).collect();
        let workspaces = self
            .runner
            .workspaces(group.spec, permit.project_root(), &paths);
        if workspaces.is_empty() {
            return Err(Skipped::NoProjectFile);
        }
        if let IndexerStatus::Unavailable { problems, .. } = self.runner.check(group.spec) {
            return Err(Skipped::Unavailable(problems));
        }
        log_workspaces(&group.spec.name, workspaces.len(), files.len());
        let mut tally = Tally::default();
        for (position, workspace) in workspaces.iter().enumerate() {
            let mine = in_workspace(&files, workspace.as_ref());
            let place = (&permit, workspace.as_ref());
            if !self.try_workspace(scan, group, (place, &mine), &mut tally) {
                tally.cancel(workspaces.len() - position);
                break;
            }
        }
        self.run_rest((scan, group), (&permit, &files), &mut tally);
        tally.outcome()
    }

    /// The run for the files that no run of a workspace covered, if the pack names one (ADR 0298):
    /// the files of the group that hold no reference verified by level 2, as the indexer reads
    /// them from a configuration of its own. It is added to the runs before it; a run that fails
    /// or finds nothing is logged and changes nothing.
    fn run_rest(
        &self,
        (scan, group): (&Scan<'_>, &Group<'_>),
        (permit, files): (&RunPermit, &[SourceFile]),
        tally: &mut Tally,
    ) {
        let Some(first) = group.languages.first().filter(|_| tally.any_checked()) else {
            return;
        };
        let Some((_, spec)) = self
            .second_runs
            .iter()
            .find(|(language, spec)| language == *first && spec.rest_run)
        else {
            return;
        };
        let rest = self.uncovered(scan, files);
        if rest.is_empty() || scan.cancel.is_cancelled() {
            return;
        }
        let again = Group {
            spec,
            languages: group.languages.clone(),
        };
        match self.run_workspace(scan, &again, (permit, None), (&rest, false)) {
            Ok((outcome, fresh, split)) => tally.checked(&outcome, fresh, split),
            Err(reason) => tracing::warn!(
                event = LOG_LEVEL2_REST_RUN_FAILED,
                indexer = %spec.name,
                reason = ?reason
            ),
        }
    }

    /// The `files` that hold no reference verified by level 2 so far; none if the store cannot say.
    fn uncovered(&self, scan: &Scan<'_>, files: &[SourceFile]) -> Vec<SourceFile> {
        let Ok(covered) = self.projects.verified_files(scan.snapshot.id) else {
            return Vec::new();
        };
        let covered: HashSet<FileId> = covered.into_iter().collect();
        files
            .iter()
            .filter(|file| !covered.contains(&file.id))
            .cloned()
            .collect()
    }

    /// The run of one workspace and the further runs that follow it, entered in `tally`. `false`
    /// if the scan was cancelled.
    fn try_workspace(
        &self,
        scan: &Scan<'_>,
        group: &Group<'_>,
        (place, files): ((&RunPermit, Option<&RelativePath>), &[SourceFile]),
        tally: &mut Tally,
    ) -> bool {
        match self.run_workspace(scan, group, place, (files, false)) {
            Ok((outcome, fresh, split)) => {
                tally.checked(&outcome, fresh, split);
                self.run_further(scan, group, place, files);
            }
            Err(Skipped::Cancelled) => return false,
            Err(reason) => tally.failed(reason),
        }
        true
    }

    /// The further runs of the indexer of the group for the code of other operating systems
    /// (ADR 0266), in the workspace of the first run. They add to the first run and never change
    /// its outcome: a run that fails or finds nothing is logged and the rest goes on.
    fn run_further(
        &self,
        scan: &Scan<'_>,
        group: &Group<'_>,
        place: (&RunPermit, Option<&RelativePath>),
        files: &[SourceFile],
    ) {
        let Some(first) = group.languages.first() else {
            return;
        };
        for (_, spec) in self
            .second_runs
            .iter()
            .filter(|(language, spec)| language == *first && !spec.rest_run)
        {
            let again = Group {
                spec,
                languages: group.languages.clone(),
            };
            if let Err(reason) = self.run_workspace(scan, &again, place, (files, true)) {
                tracing::warn!(
                    event = LOG_LEVEL2_SECOND_RUN_FAILED,
                    indexer = %spec.name,
                    reason = ?reason
                );
                if reason == Skipped::Cancelled {
                    return;
                }
            }
        }
    }

    /// The limits of one run of `indexer`: read again if a source says so, else those of the start.
    fn limits_of(&self, indexer: &str) -> IndexLimits {
        self.limits.as_ref().map_or_else(
            || self.settings.limits_of(indexer),
            |source| source.limits_of(indexer),
        )
    }

    /// The limits of the import: read again if a source says so, else those of the start.
    fn import_limits(&self) -> ImportLimits {
        self.limits.as_ref().map_or_else(
            || self.settings.import_limits(),
            |source| source.import_limits(),
        )
    }

    /// One run of the indexer in `workspace` (`None`: the project root) over the `files` below it,
    /// and the import of its index.
    fn run_workspace(
        &self,
        scan: &Scan<'_>,
        group: &Group<'_>,
        (permit, workspace): (&RunPermit, Option<&RelativePath>),
        (files, further): (&[SourceFile], bool),
    ) -> Result<(Level2Outcome, Snapshot, Split), Skipped> {
        if scan.cancel.is_cancelled() {
            return Err(Skipped::Cancelled);
        }
        let language = group.languages.first().copied().ok_or(Skipped::Stale)?;
        let listed: Vec<RelativePath> = files.iter().map(|file| file.path.clone()).collect();
        let job = IndexJob {
            language,
            spec: group.spec,
            limits: self.limits_of(&group.spec.name),
            workspace,
            files: &listed,
            permit,
        };
        self.announce(scan.snapshot, group, Level2Stage::Running);
        let started = Instant::now();
        let artifact = self.runner.run(&job, scan.cancel).map_err(Skipped::from)?;
        let run_ms = elapsed_ms(started);
        self.import_and_store(
            (scan, group),
            (workspace, files, further),
            (artifact.path(), run_ms),
        )
    }

    /// The import of the index at `index` and the storing of what it gives, after a run that took
    /// `run_ms`.
    fn import_and_store(
        &self,
        (scan, group): (&Scan<'_>, &Group<'_>),
        (workspace, files, further): (Option<&RelativePath>, &[SourceFile], bool),
        (index, run_ms): (&Path, u64),
    ) -> Result<(Level2Outcome, Snapshot, Split), Skipped> {
        let (current, stale) = self.unchanged(scan, files)?;
        self.announce(scan.snapshot, group, Level2Stage::Importing);
        let started = Instant::now();
        let imported = self.import(scan, (group.spec, workspace), index, &current)?;
        let imported = if further {
            without_created(imported)
        } else {
            imported
        };
        let import_ms = elapsed_ms(started);
        if scan.cancel.is_cancelled() {
            return Err(Skipped::Cancelled);
        }
        let started = Instant::now();
        let split = split_by_language(files, &current, &imported.files);
        let stored = self
            .replace(scan.snapshot, &imported, (stale, further))
            .map(|(outcome, fresh)| (outcome, fresh, split));
        log_workspace_done(group, workspace, (files.len(), run_ms, import_ms), started);
        stored
    }

    /// Reads the index at `index` against the `files` and the symbols of the scan.
    fn import(
        &self,
        scan: &Scan<'_>,
        (spec, workspace): (&IndexerSpec, Option<&RelativePath>),
        index: &Path,
        files: &[SourceFile],
    ) -> Result<Imported, Skipped> {
        let import_sites = self.import_sites(scan, files)?;
        let limits = self.import_limits();
        self.importer
            .import(&ImportRequest {
                index,
                workspace,
                root: scan.root,
                files,
                symbols: &scan.index.symbols,
                references: &scan.index.references,
                max_index_bytes: limits.max_index_bytes,
                max_file_bytes: self.max_file_bytes,
                min_mapped: limits.min_mapped,
                min_project_uses: u64::from(limits.min_project_uses),
                symbol_kinds: &spec.symbol_kinds,
                separator: &spec.separator,
                library_root: &spec.library_root,
                names_after_file: spec.names_after_file,
                max_created_symbols: usize::try_from(limits.max_created_symbols)
                    .unwrap_or(usize::MAX),
                import_sites: &import_sites,
            })
            .inspect_err(|cause| {
                tracing::warn!(
                    event = LOG_LEVEL2_IMPORT_FAILED,
                    indexer = %spec.name,
                    code = cause.code().id(),
                    detail = %cause.source().map_or_else(|| cause.to_string(), ToString::to_string)
                );
            })
            .map_err(|cause| demoted(cause, (&scan.files, files), limits.min_language_share))
    }

    /// Where level 1 read the names of the imports of `files`. A snapshot that does not hold its
    /// names gives none (its imports then count as uses, as before); a failure of the store
    /// fails the import.
    fn import_sites(
        &self,
        scan: &Scan<'_>,
        files: &[SourceFile],
    ) -> Result<Vec<(FileId, Span)>, Skipped> {
        let ids: Vec<FileId> = files.iter().map(|file| file.id).collect();
        let names = self
            .projects
            .stored_names(scan.snapshot.id, StoredNames::ImportsOf(&ids))
            .map_err(Skipped::from)?;
        Ok(names
            .into_iter()
            .map(|name| (name.file, name.span))
            .collect())
    }

    /// The `files` whose content is still the one of the snapshot, and the number of those that
    /// changed. The hash is checked after the run, which may have taken minutes.
    fn unchanged(
        &self,
        scan: &Scan<'_>,
        group_files: &[SourceFile],
    ) -> Result<(Vec<SourceFile>, u64), Skipped> {
        // Only the files of this run are read again, not the whole project (issue #231).
        let unchanged = self
            .discovery
            .unchanged_files(scan.root, group_files, scan.cancel)
            .map_err(Skipped::from)?;
        let current: HashSet<&RelativePath> = unchanged.iter().collect();
        let kept: Vec<SourceFile> = group_files
            .iter()
            .filter(|file| current.contains(&file.path))
            .cloned()
            .collect();
        let stale = u64::try_from(group_files.len().saturating_sub(kept.len())).unwrap_or(u64::MAX);
        if kept.is_empty() {
            Err(Skipped::Stale)
        } else {
            Ok((kept, stale))
        }
    }

    fn replace(
        &self,
        snapshot: &Snapshot,
        imported: &Imported,
        (stale, further): (u64, bool),
    ) -> Result<(Level2Outcome, Snapshot), Skipped> {
        let project = project_of_snapshot(snapshot.id);
        let first_free = self
            .store
            .next_free_ids(project)
            .map_err(|cause| Skipped::Failed(cause.code()))?;
        let (symbols, references) = renumber(imported, &self.ids.of(project, first_free));
        let replacement = Level2Replacement {
            snapshot: snapshot.id,
            files: imported.files.clone(),
            symbols,
            references,
            disowned: imported.disowned.clone(),
        };
        let stored = if further {
            self.store.extend_level2(replacement)
        } else {
            self.store.replace_level2(replacement)
        };
        let fresh = stored.map_err(Skipped::from)?;
        let checked = Level2Outcome::Checked {
            files: u64::try_from(imported.files.len()).unwrap_or(u64::MAX),
            stale,
            mapped: imported.mapped,
            dropped: imported.dropped,
            outside_scan: imported.outside_scan,
            failed_workspaces: 0,
        };
        Ok((checked, fresh))
    }
}

/// What a further run adds (ADR 0266): no created symbols, and no reference from or to one, so
/// that the symbols of the first run are the only ones of the snapshot.
fn without_created(mut imported: Imported) -> Imported {
    let created: HashSet<SymbolId> = imported.symbols.iter().map(|symbol| symbol.id).collect();
    imported.symbols.clear();
    imported
        .references
        .retain(|reference| !created.contains(&reference.from) && !created.contains(&reference.to));
    imported
}

/// The outcome of one language of a run that several languages share: the totals of the run, but
/// with the files and stale files of that language alone. A language that none of the checked
/// files belongs to counts none.
fn of_language(outcome: &Level2Outcome, count: Option<&LanguageCount>) -> Level2Outcome {
    match outcome {
        Level2Outcome::Checked {
            mapped,
            dropped,
            outside_scan,
            failed_workspaces,
            ..
        } => {
            let count = count.copied().unwrap_or_default();
            Level2Outcome::Checked {
                files: count.files,
                stale: count.stale,
                mapped: *mapped,
                dropped: *dropped,
                outside_scan: *outside_scan,
                failed_workspaces: *failed_workspaces,
            }
        }
        skipped @ Level2Outcome::Skipped(_) => skipped.clone(),
    }
}

/// How many of the `listed` files of a workspace were checked (`checked`) and how many changed
/// meanwhile (not in `current`), for each language among them.
fn split_by_language(listed: &[SourceFile], current: &[SourceFile], checked: &[FileId]) -> Split {
    let done: HashSet<&FileId> = checked.iter().collect();
    let kept: HashSet<&FileId> = current.iter().map(|file| &file.id).collect();
    let mut split = Split::new();
    for file in listed {
        let count = split.entry(file.language.clone()).or_default();
        if done.contains(&file.id) {
            count.files = count.files.saturating_add(1);
        }
        if !kept.contains(&file.id) {
            count.stale = count.stale.saturating_add(1);
        }
    }
    split
}

/// Logs how many workspaces one indexer is about to run over how many files.
fn log_workspaces(indexer: &str, workspaces: usize, files: usize) {
    tracing::info!(event = LOG_LEVEL2_WORKSPACES, indexer, workspaces, files);
}

/// Whole milliseconds since `started`, for the log.
fn elapsed_ms(started: Instant) -> u64 {
    u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX)
}

/// The `files` that lie below `workspace` (`None`: the project root, all of them).
fn in_workspace(files: &[SourceFile], workspace: Option<&RelativePath>) -> Vec<SourceFile> {
    let Some(folder) = workspace else {
        return files.to_vec();
    };
    files
        .iter()
        .filter(|file| file.path.is_below(folder))
        .cloned()
        .collect()
}

/// The created symbols and the references of `imported` with ids reserved from the shared
/// sequence. The importer numbers the symbols consecutively from the first free id of the
/// snapshot; every id from there on, as a symbol, parent or target, moves by the same distance.
fn renumber(imported: &Imported, ids: &IdSequence) -> (Vec<Symbol>, Vec<Reference>) {
    let count = |len: usize| u64::try_from(len).unwrap_or(u64::MAX);
    let first_reference = ids.reserve(count(imported.references.len()));
    let first_symbol = ids.reserve(count(imported.symbols.len()));
    renumbered(
        &imported.symbols,
        imported.references.iter(),
        first_symbol,
        first_reference,
    )
}

/// The reason to skip for a failed import: a failure of the mapping (`RES-302`) of a language
/// that holds less than `min_share` of the lines of code of the project is the hint "too little
/// material" (ADR 0254); every other failure stays what it is.
fn demoted(
    cause: CodedError,
    (all, files): (&[SourceFile], &[SourceFile]),
    min_share: f64,
) -> Skipped {
    if cause.code() == ErrorCode::ScipMappingTooLow && is_small_language(all, files, min_share) {
        Skipped::TooLittleMaterial
    } else {
        Skipped::from(cause)
    }
}

/// Whether the languages of `files` hold less than `min_share` (from 0 to 1) of the lines of code
/// of `all`, the files of the project. A project without lines has no share to speak of.
fn is_small_language(all: &[SourceFile], files: &[SourceFile], min_share: f64) -> bool {
    let languages: HashSet<&LanguageId> = files.iter().map(|file| &file.language).collect();
    let lines = |file: &SourceFile| f64::from(file.loc.0);
    let total: f64 = all.iter().map(lines).sum();
    let own: f64 = all
        .iter()
        .filter(|file| languages.contains(&file.language))
        .map(lines)
        .sum();
    total > f64::default() && own < total * min_share
}

impl From<CodedError> for Skipped {
    fn from(cause: CodedError) -> Self {
        match cause.code() {
            ErrorCode::IndexerNotPermitted => Self::NotPermitted,
            ErrorCode::IndexerNotConfirmed => Self::NotConfirmed,
            ErrorCode::ScanCancelled => Self::Cancelled,
            ErrorCode::ScipTooLittleMaterial => Self::TooLittleMaterial,
            other => Self::Failed(other),
        }
    }
}

/// Logs that one workspace was run, imported and stored, with the time of each step; `started` is
/// the start of the storing.
fn log_workspace_done(
    group: &Group<'_>,
    workspace: Option<&RelativePath>,
    (files, run_ms, import_ms): (usize, u64, u64),
    started: Instant,
) {
    tracing::info!(
        event = LOG_LEVEL2_WORKSPACE_DONE,
        indexer = %group.spec.name,
        workspace = workspace.map(RelativePath::as_str).unwrap_or_default(),
        files,
        run_ms,
        import_ms,
        store_ms = elapsed_ms(started)
    );
}
