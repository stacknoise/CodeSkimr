//! What the benchmarks of the store share: a stored snapshot with the size of a 100k-line project.

use std::num::NonZeroU32;
use std::process::ExitCode;

use codeskimr_application::ports::{PendingReference, SnapshotData, SnapshotStore, SymbolHash};
use codeskimr_domain::{
    ContentHash, FileId, FolderPath, LanguageId, Loc, Position, Project, ProjectId, ProjectName,
    ProjectSource, QualifiedName, Reference, RelativePath, ScanMode, Snapshot, SnapshotId,
    SnapshotStats, SourceFile, Span, Symbol, SymbolId, SymbolKind, SymbolName, Timestamp,
    Visibility,
};
use codeskimr_storage::ProjectDb;

/// Symbols of a project of about 100k lines.
pub const SYMBOLS: u64 = 20_000;
/// Files of such a project.
pub const FILES: u64 = 400;
pub const SNAPSHOT: u64 = 1;
const PROJECT: u64 = 1;

pub fn span(line: u32) -> Option<Span> {
    let at = Position { line, column: 0 };
    Span::new(at, at).ok()
}

/// Symbol `id`, named by `name`, in one of the files.
pub fn symbol(id: u64, name: &str) -> Option<Symbol> {
    Some(Symbol {
        is_test: false,
        is_entry: false,
        min_arguments: None,
        max_arguments: None,
        form: codeskimr_domain::CallForm::Member,
        return_type: None,
        type_parameters: None,
        id: SymbolId::new(id),
        file: FileId::new(id % FILES + 1),
        kind: SymbolKind::Function,
        name: SymbolName::new(name).ok()?,
        qualified_name: QualifiedName::new(format!("app.module{}.{name}", id % FILES)).ok()?,
        parent: None,
        visibility: Some(Visibility::Public),
        is_static: false,
        span: span(1)?,
        signature: None,
        doc: None,
        origin: codeskimr_domain::SymbolOrigin::Syntax,
    })
}

fn file(snapshot: u64, id: u64) -> Option<SourceFile> {
    Some(SourceFile {
        id: FileId::new(id),
        snapshot: SnapshotId::new(snapshot),
        path: RelativePath::new(format!("src/module{id}.rs")).ok()?,
        language: LanguageId::new("rust").ok()?,
        content_hash: ContentHash::new(format!("hash{id}")).ok()?,
        loc: Loc(250),
        syntax_problems: Vec::new(),
        legacy_text: false,
    })
}

fn project() -> Option<Project> {
    Some(Project {
        id: ProjectId::new(PROJECT),
        name: ProjectName::new("bench").ok()?,
        source: ProjectSource::Folder(FolderPath::new("/bench").ok()?),
        layers: Vec::new(),
    })
}

/// What a snapshot of the benchmarks holds besides its files.
pub struct Content {
    pub symbols: Vec<Symbol>,
    pub references: Vec<Reference>,
    pub hashes: Vec<SymbolHash>,
    pub pending: Vec<PendingReference>,
}

/// The data of snapshot `snapshot` with `FILES` files from `first_file` on.
pub fn data(snapshot: u64, first_file: u64, content: Content) -> SnapshotData {
    SnapshotData {
        snapshot: Snapshot {
            id: SnapshotId::new(snapshot),
            project: ProjectId::new(PROJECT),
            commit: None,
            created: Timestamp(1),
            mode: ScanMode::Full,
            stats: SnapshotStats::default(),
        },
        files: (first_file..first_file + FILES)
            .filter_map(|id| file(snapshot, id))
            .collect(),
        symbols: content.symbols,
        references: content.references,
        metrics: Vec::new(),
        fingerprints: Vec::new(),
        removed: Vec::new(),
        pending: content.pending,
        dropped_references: Vec::new(),
        parse_micros: Vec::new(),
        began: None,
        files_changed: None,
        hashes: content.hashes,
        warnings: Vec::new(),
        ambiguous_places: None,
        left_out: Vec::new(),
        skipped: Vec::new(),
        base_kept: None,
        naming_rules: String::new(),
    }
}

/// A store that keeps `retention` snapshots and holds one snapshot with `symbols`, their content
/// `hashes`, `references` and measured values in `FILES` files.
pub fn store(
    retention: u32,
    symbols: Vec<Symbol>,
    references: Vec<Reference>,
    hashes: Vec<SymbolHash>,
    metrics: Vec<codeskimr_domain::Metric>,
) -> Option<ProjectDb> {
    let content = Content {
        symbols,
        references,
        hashes,
        pending: Vec::new(),
    };
    let store = ProjectDb::open_in_memory(NonZeroU32::new(retention)?).ok()?;
    store.save_project(&project()?).ok()?;
    let mut scan = data(SNAPSHOT, 1, content);
    scan.metrics = metrics;
    store.persist(scan).ok()?;
    Some(store)
}

/// Runs the queries of a benchmark with the command line of criterion and reports a failure of
/// the set-up as the exit code.
pub fn run(queries: impl FnOnce(&mut criterion::Criterion) -> Option<()>) -> ExitCode {
    let mut criterion = criterion::Criterion::default().configure_from_args();
    if queries(&mut criterion).is_none() {
        return ExitCode::FAILURE;
    }
    criterion.final_summary();
    ExitCode::SUCCESS
}
