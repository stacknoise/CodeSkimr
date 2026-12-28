//! Persistence (adapter: `codeskimr_storage`).

use std::time::Instant;

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    CommitHash, FileId, LanguageId, Metric, Project, ProjectId, ProjectSource, Reference,
    ReferenceId, RelativePath, ScanMode, ScanOrigin, ScanRefs, Scope, Snapshot, SnapshotId,
    SourceFile, Symbol, SymbolId, SymbolPair, Timestamp,
};

use super::{LeftOut, PendingReference, SkippedFile, SymbolFingerprints, SymbolHash};
use crate::error::CodedError;
use crate::stage::PersistStep;

/// Everything one scan produced, written as one unit.
///
/// In an incremental scan the lists hold only what is new: the files that were analysed again,
/// their symbols, the references that are new (also those that start in an unchanged file, because
/// the names of that file were resolved again) and the metrics that were computed again. The
/// store carries everything else over from the previous snapshot, drops the `removed` files with
/// their symbols and the `dropped_references`, and returns the totals of the whole snapshot. A
/// metric of this value replaces a carried metric of the same symbol and kind.
#[derive(Debug, Clone, PartialEq)]
pub struct SnapshotData {
    /// The snapshot header; `stats` count what is in this value.
    pub snapshot: Snapshot,
    /// Files that were analysed.
    pub files: Vec<SourceFile>,
    /// Symbols of those files.
    pub symbols: Vec<Symbol>,
    /// Resolved references.
    pub references: Vec<Reference>,
    /// Measured values.
    pub metrics: Vec<Metric>,
    /// Syntax fingerprints of the callables of the analysed files. The store carries those of
    /// the other files over, like their symbols.
    pub fingerprints: Vec<SymbolFingerprints>,
    /// Content hashes of the types and members of the analysed files (ADR 0068). They are
    /// stored with the symbol rows, so the store carries those of the other files over with them.
    pub hashes: Vec<SymbolHash>,
    /// Paths of files that were in the previous snapshot and no longer exist; empty in a full scan.
    pub removed: Vec<RelativePath>,
    /// Names as written in the analysed files, resolved or not. The store keeps them so that the
    /// next incremental scan can resolve them again against a changed symbol table; it carries
    /// those of the other files over, like their symbols.
    pub pending: Vec<PendingReference>,
    /// Carried references that the full resolution no longer produces, for example because a
    /// changed file now declares a closer candidate; the new snapshot does not contain them.
    /// Empty in a full scan.
    pub dropped_references: Vec<ReferenceId>,
    /// The naming rules of the language packs of this scan (ADR 0036); an incremental scan keeps
    /// the files of the previous snapshot only if its rules are these.
    pub naming_rules: String,
    /// Microseconds spent parsing the files of each language in a full scan; empty in an
    /// incremental scan, which keeps the figures of the previous snapshot.
    pub parse_micros: Vec<(LanguageId, u64)>,
    /// When the scan began, `None` if the writer did not measure it. The store stores the time from
    /// then to the end of its write as the duration of the scan (ADR 0097).
    pub began: Option<Instant>,
    /// How many files the scan changed against the previous snapshot (new, changed or gone), `None`
    /// for the first scan of a project (ADR 0097).
    pub files_changed: Option<u32>,
    /// The warnings of the scan, one per code, counted over the whole snapshot.
    pub warnings: Vec<ScanWarning>,
    /// How many places of the whole snapshot match several symbols, `None` if the writer did not
    /// count. The next incremental scan starts from this number (ADR 0086).
    pub ambiguous_places: Option<u64>,
    /// The files the scan left out by name, at most `scan.max_left_out_listed` of them (ADR 0085);
    /// the warnings count all of them.
    pub left_out: Vec<LeftOut>,
    /// Every file the scan left out for good, with the hash it had (issue #684): the next scan
    /// takes such a file as unchanged when it decides whether anything changed.
    pub skipped: Vec<SkippedFile>,
    /// `Some(keep)` for the scan of the base of a comparison (ADR 0305): the snapshot is stored
    /// apart from the history, writes no trend point and no carried names, and the store keeps at
    /// most `keep` such snapshots. `None` for every other scan.
    pub base_kept: Option<u32>,
}

/// A package of the workspace and the module symbol of its root file, which the imports of other
/// packages that name no symbol point to (ADR 0136).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateRoot {
    /// The name by which code writes the package.
    pub name: String,
    /// The module symbol of its root file.
    pub module: SymbolId,
}

/// A warning of a scan: how often something happened, not one message per occurrence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanWarning {
    /// The registered code, a warning.
    pub code: ErrorCode,
    /// How many times it happened in the scan.
    pub count: u64,
    /// What the scan knows more about it, for `RES-301`; not stored with the snapshot.
    pub detail: Option<WarningDetail>,
}

/// What the scan tells about the places that match several symbols (`RES-301`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WarningDetail {
    /// The share of those places among all places that refer to a symbol, in tenths of a percent.
    pub share_per_mille: u32,
    /// The names that are ambiguous at most places, most frequent first.
    pub names: Vec<String>,
}

/// Symbols and references of the newest snapshot of a project, the starting point of an
/// incremental scan.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PreviousIndex {
    /// All symbols.
    pub symbols: Vec<Symbol>,
    /// All references.
    pub references: Vec<Reference>,
}

/// Which of the names as written a snapshot holds to read (see [`ProjectRepository::stored_names`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoredNames<'a> {
    /// The base lists of all types: what the resolver needs to know which type inherits from
    /// which.
    Bases,
    /// The imports of these files: what the resolver needs to know what a file sees.
    ImportsOf(&'a [FileId]),
    /// The names written inside these symbols, which are in these files.
    Callers(&'a [FileId], &'a [SymbolId]),
    /// The names, imports excepted, whose target or whose named receiver is one of these simple
    /// names: what the resolver looks up by them.
    Targeting(&'a [String]),
    /// The imports whose target is one of these qualified names.
    ImportsTargeting(&'a [String]),
    /// Every name written in these files.
    OfFiles(&'a [FileId]),
    /// Every name.
    All,
}

/// Which of the references of a snapshot to read (see [`ProjectRepository::stored_references`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoredReferences<'a> {
    /// Those that point at one of these symbols.
    To(&'a [SymbolId]),
    /// Those that start in one of these symbols.
    From(&'a [SymbolId]),
    /// Those that stand in one of these files.
    In(&'a [FileId]),
    /// Every reference.
    All,
}

/// The newest snapshot of a project as one consistent read: files and symbols. Read in one
/// transaction, so a snapshot written in between cannot make the parts disagree. The names as
/// written and the references are read from `snapshot` afterwards, as far as they are needed
/// (ADR 0086).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PreviousState {
    /// The files.
    pub files: Vec<SourceFile>,
    /// All symbols.
    pub symbols: Vec<Symbol>,
    /// The snapshot that was read, `None` if the project has none.
    pub snapshot: Option<SnapshotId>,
    /// Whether the snapshot stores the names as written. One written before the store did cannot
    /// be continued by an incremental scan, because it could not resolve the names again.
    pub names_stored: bool,
    /// How many places of the snapshot match several symbols (`RES-301`), `None` if the store
    /// does not know: the next scan then reads every reference and counts again.
    pub ambiguous_places: Option<u64>,
    /// The files the scan of the snapshot left out for good, which are not among `files`.
    pub skipped: Vec<SkippedFile>,
    /// Whether the program version that wrote the snapshot is the running one. A full scan that
    /// finds no file changed confirms such a snapshot; one from another version is written
    /// again, because the new version can read it differently (ADR 0093, addendum 2026-12-02).
    pub by_this_version: bool,
}

/// A scan that found every file as a snapshot has it (ADR 0093).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Confirmation {
    /// The project that was scanned.
    pub project: ProjectId,
    /// The snapshot the files were compared with.
    pub snapshot: SnapshotId,
    /// When the scan ended.
    pub at: Timestamp,
    /// The commit the scan saw, if the source has one.
    pub commit: Option<CommitHash>,
    /// When the discover stage of the scan began, for the duration the history shows (ADR 0097).
    pub began: Option<Instant>,
    /// The kind of the scan: a full scan that found nothing changed confirms as full.
    pub mode: ScanMode,
}

/// A snapshot as a scan confirmed it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Confirmed {
    /// The snapshot with the time and commit of the confirming scan.
    pub snapshot: Snapshot,
    /// The warnings of the scan that wrote the snapshot, which still hold.
    pub warnings: Vec<ScanWarning>,
    /// The files that scan left out by name, which still are.
    pub left_out: Vec<LeftOut>,
}

/// What level 2 stores for some files of a snapshot: the symbols it creates (ADR 0055) and the
/// references that replace the level 1 references of those files where they answer; the others stay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Level2Replacement {
    /// The snapshot the references belong to.
    pub snapshot: SnapshotId,
    /// The files whose references are replaced; a file that is not here keeps its references.
    pub files: Vec<FileId>,
    /// The symbols of origin `index` that replace the ones of those files, all in those files,
    /// with ids no stored row has. A file without any gets none of its former ones back.
    pub symbols: Vec<Symbol>,
    /// The new references, all in those files, with ids no stored row has. They may point at
    /// `symbols`.
    pub references: Vec<Reference>,
    /// Level 1 references of those files that are removed too: the index names a symbol outside
    /// the project at their place (ADR 0182). A reference that is verified, or lies in another
    /// file, is never removed by this.
    pub disowned: Vec<ReferenceId>,
}

/// Reads registered projects and the state of their last snapshot.
pub trait ProjectRepository: Send + Sync {
    /// The project with this id.
    ///
    /// # Errors
    /// `PRJ-201` if it does not exist.
    fn project(&self, id: ProjectId) -> Result<Project, CodedError>;

    /// The project with this id, also while its removal has begun and `project` no longer finds
    /// it. The default is `project`.
    ///
    /// # Errors
    /// `PRJ-201` if it does not exist.
    fn project_for_removal(&self, id: ProjectId) -> Result<Project, CodedError> {
        self.project(id)
    }

    /// What the scans of the project leave out (ADR 0102). The default leaves nothing out.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn scope(&self, _id: ProjectId) -> Result<Scope, CodedError> {
        Ok(Scope::default())
    }

    /// The files of the newest snapshot of the project, empty if it has none.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn latest_files(&self, id: ProjectId) -> Result<Vec<SourceFile>, CodedError>;

    /// The symbols and references of the newest snapshot of the project, empty if it has none.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn latest_index(&self, id: ProjectId) -> Result<PreviousIndex, CodedError>;

    /// Files and symbols of the newest snapshot in one read. The default calls `latest_files` and
    /// `latest_index` one after the other and knows no stored names, so a scan over it is always a
    /// full one; an adapter that can read them in one transaction overrides it.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn latest_state(&self, id: ProjectId) -> Result<PreviousState, CodedError> {
        Ok(PreviousState {
            files: self.latest_files(id)?,
            symbols: self.latest_index(id)?.symbols,
            ..PreviousState::default()
        })
    }

    /// Like `latest_state`, but an adapter may leave the symbols out, which are the larger part:
    /// the scan reads them with `snapshot_symbols` once it knows that something changed. The
    /// default is `latest_state`, symbols included.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn latest_head(&self, id: ProjectId) -> Result<PreviousState, CodedError> {
        self.latest_state(id)
    }

    /// The symbols of `snapshot` (one of `latest_head`). The default holds none, because the
    /// default of `latest_head` already read them.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn snapshot_symbols(&self, _snapshot: SnapshotId) -> Result<Vec<Symbol>, CodedError> {
        Ok(Vec::new())
    }

    /// The references of `snapshot` (one of `latest_state`) that `which` asks for: those whose
    /// file and target the snapshot holds. The default holds none.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn stored_references(
        &self,
        _snapshot: SnapshotId,
        _which: StoredReferences<'_>,
    ) -> Result<Vec<Reference>, CodedError> {
        Ok(Vec::new())
    }

    /// The files of `snapshot` that hold a reference verified by level 2. The default knows none.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn verified_files(&self, _snapshot: SnapshotId) -> Result<Vec<FileId>, CodedError> {
        Ok(Vec::new())
    }

    /// What coupling needs of the references of `snapshot` that stand in `files` and do not start
    /// in one of the symbols `without`: each pair of the symbol a reference starts in and its
    /// target once, references of kind `test` left out (ADR 0086). The default holds none.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn reference_pairs(
        &self,
        _snapshot: SnapshotId,
        _files: &[FileId],
        _without: &[SymbolId],
    ) -> Result<Vec<SymbolPair>, CodedError> {
        Ok(Vec::new())
    }

    /// The names as written in the files of `snapshot` (one of `latest_state`), as far as `which`
    /// asks. The rows belong to the files, which no scan changes, so the answer is the one of the
    /// state. The default holds none.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn stored_names(
        &self,
        snapshot: SnapshotId,
        which: StoredNames<'_>,
    ) -> Result<Vec<PendingReference>, CodedError> {
        let _ = (snapshot, which);
        Ok(Vec::new())
    }

    /// The naming rules the newest snapshot of the project was scanned with, `None` if it has no
    /// snapshot or none from after the record existed (ADR 0036). The default knows no record.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn latest_naming_rules(&self, id: ProjectId) -> Result<Option<String>, CodedError> {
        let _ = id;
        Ok(None)
    }

    /// The version of the program that made the newest scan of the project, `None` if the project
    /// has no scan or none from after the version was kept. The default knows none.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn latest_program_version(&self, id: ProjectId) -> Result<Option<String>, CodedError> {
        let _ = id;
        Ok(None)
    }
}

/// Writes snapshots. One snapshot is written atomically or not at all.
pub trait SnapshotStore: Send + Sync {
    /// Writes `data` in one transaction, updates the read models and returns the final snapshot.
    ///
    /// # Errors
    /// A coded failure such as `STO-302` or `STO-501`; nothing is written then.
    fn persist(&self, data: SnapshotData) -> Result<Snapshot, CodedError>;

    /// Records which module symbols are the roots of the packages of the workspace in `snapshot`
    /// (ADR 0136), replacing what was recorded for it. Queries count the imports that point to
    /// them as uses of the package that no symbol could be found for. The default records nothing.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn save_crate_roots(
        &self,
        snapshot: SnapshotId,
        roots: &[CrateRoot],
    ) -> Result<(), CodedError> {
        let _ = (snapshot, roots);
        Ok(())
    }

    /// Records the branch and tag of the scan that has just written or confirmed `snapshot`, with
    /// the commit it already has (ADR 0263). The default records nothing.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn label_scan(&self, snapshot: SnapshotId, refs: &ScanRefs) -> Result<(), CodedError> {
        let _ = (snapshot, refs);
        Ok(())
    }

    /// Records the channel that started the scan that has just written or confirmed `snapshot`
    /// (issue #2355). The default records nothing.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn label_origin(&self, snapshot: SnapshotId, origin: ScanOrigin) -> Result<(), CodedError> {
        let _ = (snapshot, origin);
        Ok(())
    }

    /// Like [`Self::persist`], and calls `step` with each step of the write as it begins, so that
    /// a screen can tell which one a long write is in. A store that does not report steps writes
    /// the snapshot without calling `step`.
    ///
    /// # Errors
    /// As [`Self::persist`].
    fn persist_with_steps(
        &self,
        data: SnapshotData,
        step: &dyn Fn(PersistStep),
    ) -> Result<Snapshot, CodedError> {
        let _ = step;
        self.persist(data)
    }

    /// How many places of the snapshot match several symbols that no indexer checked (`RES-301`),
    /// counted from the stored references: after level 2 this is the number that the warning of
    /// the scan, counted by level 1 alone, no longer is. A store that cannot count answers `None`.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn ambiguous_places_of(&self, snapshot: SnapshotId) -> Result<Option<u64>, CodedError> {
        let _ = snapshot;
        Ok(None)
    }

    /// Replaces the symbols of origin `index` and the references of the files of `replacement` in one transaction, updates the
    /// totals and the read models and returns the snapshot. Rows are shared between snapshots
    /// that carry a file unchanged (ADR 0032), so older snapshots show the new references of such
    /// a file too, which is right: the content is the same.
    ///
    /// # Errors
    /// `STO-901` if the snapshot is not the newest of its project or the data does not fit it;
    /// nothing is changed then.
    fn replace_level2(&self, replacement: Level2Replacement) -> Result<Snapshot, CodedError>;

    /// Adds the references of a further run of an indexer (ADR 0266) to the files of
    /// `replacement` without taking away what an earlier run verified there: the verified
    /// references and the symbols of origin `index` of the files stay, and a new reference at a
    /// place that already holds a verified one is dropped. The level 1 references that a new
    /// reference answers or that the index contradicts go as in `replace_level2`.
    ///
    /// # Errors
    /// As `replace_level2`.
    fn extend_level2(&self, replacement: Level2Replacement) -> Result<Snapshot, CodedError>;

    /// Records that a scan found every file of a snapshot unchanged: the snapshot gets the
    /// creation time and commit of the scan and counts as incremental, and nothing else is
    /// written. Returns it as stored with the warnings of the scan that wrote it, or `None` if it
    /// is no longer the newest snapshot of its project (another process wrote one meanwhile):
    /// nothing is changed then.
    ///
    /// # Errors
    /// A coded failure of the `STO` group; nothing is changed then.
    fn confirm(&self, scan: &Confirmation) -> Result<Option<Confirmed>, CodedError>;

    /// The first free ids in the file of `project`: the first id above every stored id of a file,
    /// symbol or reference, and the first free snapshot id (ADR 0095). The scanner moves its id
    /// sequence up to them when a scan starts, so ids that another process wrote in the meantime
    /// are not handed out again. Every store answers this itself: a default would hide ids
    /// handed out twice.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn next_free_ids(&self, project: ProjectId) -> Result<(u64, u64), CodedError>;
}

/// Removes a project and everything stored about it.
pub trait ProjectRemoval: Send + Sync {
    /// Deletes the project with all its snapshots, layers, consent, tool reports and annotations
    /// in one transaction; nothing is deleted if one step fails. Files on disk and the
    /// credentials of the keystore are not touched.
    ///
    /// # Errors
    /// `PRJ-201` if the project does not exist, otherwise a coded failure of the `STO` group.
    fn remove_project(&self, id: ProjectId) -> Result<(), CodedError>;

    /// How many projects that are not being removed use the clone of a Git source: the projects
    /// of that address and branch, with or without a main project, and its sub projects (ADR
    /// 0256). A clone is deleted when this reaches 0, never earlier. A folder source has none.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn clone_users(&self, source: &ProjectSource) -> Result<usize, CodedError>;
}
