//! Read access to the newest facts of a project, used by the driving adapters
//! (adapter: `codeskimr_storage`).

use codeskimr_domain::{
    CommitHash, CrateUses, LanguageId, Layer, LayerEdge, LayerName, Metric, NamespaceFiles,
    NamespaceGraph, ProbableEdge, ProjectId, QualifiedName, RelativePath, ScanMode, ScanOrigin,
    ScanRefs, Snapshot, SnapshotId, Span, Symbol, SymbolId, SymbolKind, SymbolName, Timestamp,
};

use std::collections::{BTreeSet, HashMap};

use crate::error::CodedError;
use crate::ports::{LanguageShare, SymbolLabel};
use crate::stage::PersistStep;

/// One result of a name search.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    /// The symbol.
    pub symbol: SymbolId,
    /// Its simple name.
    pub name: SymbolName,
    /// Its qualified name.
    pub qualified_name: QualifiedName,
    /// Its kind.
    pub kind: SymbolKind,
    /// File that declares it.
    pub path: RelativePath,
    /// The enclosing symbol, `None` for top-level symbols.
    pub parent: Option<SymbolId>,
}

/// One result of a search over file paths: a file that declares at least one type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileHit {
    /// Path of the file.
    pub path: RelativePath,
    /// Lines of code of the file.
    pub loc: u32,
    /// The first type the file declares, which is where the explorer opens it.
    pub first_type: SymbolId,
}

/// A place in a file where a symbol is named, as the source column of the explorer shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodeSpan {
    /// The symbol that is named there.
    pub to: SymbolId,
    /// Where the name stands.
    pub span: Span,
}

/// How a caller names one symbol.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SymbolKey {
    /// By id within a snapshot.
    Id(SymbolId),
    /// By qualified name; if several symbols share it, the one with the lowest id answers.
    Qualified(QualifiedName),
}

/// A direct member of a symbol.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberRef {
    /// The member.
    pub id: SymbolId,
    /// Its simple name.
    pub name: SymbolName,
    /// Its kind.
    pub kind: SymbolKind,
}

/// A symbol with everything one lookup needs.
#[derive(Debug, Clone, PartialEq)]
pub struct SymbolDetail {
    /// The symbol itself.
    pub symbol: Symbol,
    /// File that declares it.
    pub path: RelativePath,
    /// Language of that file.
    pub language: LanguageId,
    /// Direct members, ordered by id.
    pub members: Vec<MemberRef>,
    /// Measured values of the symbol itself.
    pub metrics: Vec<Metric>,
    /// How many other symbols of the snapshot have the same qualified name. Names are not keys
    /// (ADR 0036): a lookup by name gives the one with the lowest id.
    pub same_name: u32,
}

/// One retained scan of a project, as the list of the last scans shows it (ADR 0097, 0093). Every
/// scan is one entry, also one that found nothing changed and so wrote no snapshot of its own: its
/// entry names the snapshot it confirmed, which several entries can share.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanEntry {
    /// Identifies the scan itself; unlike `snapshot` it is unique among the entries.
    pub scan: u64,
    /// The snapshot the scan wrote, or confirmed if it found nothing changed.
    pub snapshot: SnapshotId,
    /// When the scan ended.
    pub created: Timestamp,
    /// Commit, if the source is a Git repository.
    pub commit: Option<CommitHash>,
    /// Branch and tag of the commit (ADR 0263).
    pub refs: ScanRefs,
    /// The name of the snapshot if it is a release (ADR 0290).
    pub release: Option<String>,
    /// The snapshot is the base of a comparison and no part of the history (ADR 0305).
    pub base_scan: bool,
    /// Full or incremental.
    pub mode: ScanMode,
    /// Number of files of the snapshot.
    pub files: u32,
    /// Number of symbols of the snapshot.
    pub symbols: u32,
    /// Wall time of the scan in milliseconds; `None` for a scan stored before it was kept.
    pub duration_ms: Option<u64>,
    /// Files the scan changed against the previous snapshot, `0` for a scan that found nothing
    /// changed; `None` for the first scan and for a scan stored before it was kept.
    pub files_changed: Option<u32>,
    /// The version of the program that made the scan; `None` for a scan stored before it was kept.
    pub program_version: Option<String>,
    /// The channel that started the scan; `None` for a scan stored before it was kept.
    pub origin: Option<ScanOrigin>,
    /// How long each step of writing the snapshot took, in the order of the write; empty for a
    /// scan that wrote nothing and for a scan stored before the times were kept.
    pub steps: Vec<StepTime>,
    /// Whether the scan wrote its snapshot (the oldest scan of those that name it); the others
    /// confirmed it. The store knows it also when the older scans are not listed.
    pub wrote: bool,
}

/// The time one step of writing a snapshot took.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepTime {
    /// The step.
    pub step: PersistStep,
    /// Wall time of the step in milliseconds.
    pub duration_ms: u64,
}

/// Queries on the newest snapshots.
pub trait CodeIndex: Send + Sync {
    /// The retained snapshots of a project, newest first; empty before the first scan. The default
    /// knows none.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn scan_history(&self, _project: ProjectId) -> Result<Vec<ScanEntry>, CodedError> {
        Ok(Vec::new())
    }

    /// The languages of the files of one snapshot, the one with most lines first. The default
    /// knows none.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn snapshot_languages(&self, _snapshot: SnapshotId) -> Result<Vec<LanguageShare>, CodedError> {
        Ok(Vec::new())
    }

    /// The newest snapshot of a project, `None` before the first scan.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn latest_snapshot(&self, project: ProjectId) -> Result<Option<Snapshot>, CodedError>;

    /// Fuzzy search over symbol names, best match first, at most `limit` hits.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn search(
        &self,
        snapshot: SnapshotId,
        query: &str,
        limit: u32,
    ) -> Result<Vec<SearchHit>, CodedError>;

    /// One symbol with its members and metrics, `None` if the snapshot has no such symbol.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn symbol(
        &self,
        snapshot: SnapshotId,
        key: &SymbolKey,
    ) -> Result<Option<SymbolDetail>, CodedError>;

    /// One symbol with its path, language and metrics but without the member list and the
    /// same-name count (`members` is empty, `same_name` is 0): the cheap lookup for screens that
    /// need neither, such as the explorer, which reads its member table separately. The default
    /// is the full lookup.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn symbol_card(
        &self,
        snapshot: SnapshotId,
        id: SymbolId,
    ) -> Result<Option<SymbolDetail>, CodedError> {
        self.symbol(snapshot, &SymbolKey::Id(id))
    }

    /// The line on which each of these symbols starts; a symbol the snapshot does not hold is
    /// missing from the answer. One lookup for all ids: the default asks the card of each symbol.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn symbol_start_lines(
        &self,
        snapshot: SnapshotId,
        ids: &[SymbolId],
    ) -> Result<HashMap<SymbolId, u32>, CodedError> {
        let mut found = HashMap::new();
        for id in ids {
            if let Some(card) = self.symbol_card(snapshot, *id)? {
                found.insert(*id, card.symbol.span.start().line);
            }
        }
        Ok(found)
    }

    /// The id and kind of the symbols with these qualified names, by name; a name the snapshot
    /// does not hold is missing from the answer, and of several symbols of one name the lowest id
    /// is kept. One lookup for all names: the default asks for each name by itself.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn symbols_by_name(
        &self,
        snapshot: SnapshotId,
        names: &[QualifiedName],
    ) -> Result<HashMap<String, (SymbolId, SymbolKind)>, CodedError> {
        let mut found = HashMap::new();
        for name in names {
            if let Some(detail) = self.symbol(snapshot, &SymbolKey::Qualified(name.clone()))? {
                found.insert(
                    name.as_str().to_owned(),
                    (detail.symbol.id, detail.symbol.kind),
                );
            }
        }
        Ok(found)
    }

    /// Fuzzy search over the paths of the files of a snapshot that declare a type, best match
    /// first, at most `limit` hits.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn search_files(
        &self,
        snapshot: SnapshotId,
        query: &str,
        limit: u32,
    ) -> Result<Vec<FileHit>, CodedError>;

    /// The places in the lines `first..=last` (zero-based) of a file where a symbol is named,
    /// in the order of the text. A file or line without references gives none.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn code_spans(
        &self,
        snapshot: SnapshotId,
        path: &RelativePath,
        lines: (u32, u32),
    ) -> Result<Vec<CodeSpan>, CodedError>;

    /// Whether the snapshot holds the file with exactly this path, that is, whether the scan read
    /// it: a file that the scan leaves out (an excluded folder, `.gitignore`, `.git`) is none. The
    /// default knows no file.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn file_in_snapshot(
        &self,
        snapshot: SnapshotId,
        path: &RelativePath,
    ) -> Result<bool, CodedError> {
        let _ = (snapshot, path);
        Ok(false)
    }

    /// The paths of the files of one language in the snapshot. The default knows no file.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn language_files(
        &self,
        snapshot: SnapshotId,
        language: &LanguageId,
    ) -> Result<BTreeSet<String>, CodedError> {
        let _ = (snapshot, language);
        Ok(BTreeSet::new())
    }

    /// The hash of the content that the snapshot holds for the file with exactly this path, `None`
    /// if it holds no such file. The default knows no file.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn file_hash(
        &self,
        snapshot: SnapshotId,
        path: &RelativePath,
    ) -> Result<Option<codeskimr_domain::ContentHash>, CodedError> {
        let _ = (snapshot, path);
        Ok(None)
    }

    /// The symbols the snapshot holds for the file with exactly this path, in the order of their
    /// start (line, then column); empty if it holds no such file. The default knows none.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    // codeskimr: allow CHK-102 the default that knows nothing, as the methods around it
    fn file_symbols(
        &self,
        snapshot: SnapshotId,
        path: &RelativePath,
    ) -> Result<Vec<Symbol>, CodedError> {
        let _ = (snapshot, path);
        Ok(Vec::new())
    }

    /// Every symbol of the snapshot with exactly this qualified name and the path of its file, in
    /// the order of the ids, at most `limit`. The default knows none.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    // codeskimr: allow CHK-102 the default that knows nothing, as the methods around it
    fn symbols_named(
        &self,
        snapshot: SnapshotId,
        name: &QualifiedName,
        limit: u32,
    ) -> Result<Vec<(Symbol, RelativePath)>, CodedError> {
        let _ = (snapshot, name, limit);
        Ok(Vec::new())
    }

    /// The paths of the files of the snapshot whose path ends with `tail`, compared as text (never
    /// as a pattern), in path order, at most `limit`; `ignore_case` compares in lower case. The
    /// default knows none.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    // codeskimr: allow CHK-102 the default that knows nothing, as the methods around it
    fn files_ending_with(
        &self,
        snapshot: SnapshotId,
        tail: &str,
        ignore_case: bool,
        limit: u32,
    ) -> Result<Vec<RelativePath>, CodedError> {
        let _ = (snapshot, tail, ignore_case, limit);
        Ok(Vec::new())
    }

    /// The dependency map of a snapshot, aggregated per pair of layers.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn layer_edges(&self, snapshot: SnapshotId) -> Result<Vec<LayerEdge>, CodedError>;

    /// The imports of a snapshot that name a package of the workspace and no symbol of it, per
    /// package (ADR 0136). The default knows no package.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn crate_uses(&self, snapshot: SnapshotId) -> Result<Vec<CrateUses>, CodedError> {
        let _ = snapshot;
        Ok(Vec::new())
    }

    /// The dependencies between `layers` that only `probable` references show, apart from the
    /// certain ones of `layer_edges` (issue #1061). The default knows none.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn probable_layer_edges(
        &self,
        snapshot: SnapshotId,
        layers: &[Layer],
    ) -> Result<Vec<ProbableEdge>, CodedError> {
        let _ = (snapshot, layers);
        Ok(Vec::new())
    }

    /// Which of the `candidates` refer from the first layer of a pair into the second one, with
    /// certain references only (ADR 0291): who carries a dependency that `layer_edges` names. The
    /// layers are those of the project now. Only the references of the candidates are read, so
    /// the cost follows the size of the change, not the size of the project. The default knows
    /// none.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn layer_breakers(
        &self,
        snapshot: SnapshotId,
        pairs: &[(LayerName, LayerName)],
        candidates: &[SymbolId],
    ) -> Result<Vec<SymbolId>, CodedError> {
        let _ = (snapshot, pairs, candidates);
        Ok(Vec::new())
    }

    /// The namespaces of a snapshot with their type counts, and the references between them.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn namespace_graph(&self, snapshot: SnapshotId) -> Result<NamespaceGraph, CodedError>;

    /// The files that hold symbols of the namespaces `names` of a snapshot, one entry for each
    /// name that the graph knows (issue #2135). The default names the namespaces and knows no files.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn namespace_files(
        &self,
        snapshot: SnapshotId,
        names: &[String],
    ) -> Result<Vec<NamespaceFiles>, CodedError> {
        let _ = snapshot;
        Ok(names
            .iter()
            .map(|name| NamespaceFiles {
                name: name.clone(),
                paths: Vec::new(),
            })
            .collect())
    }

    /// The namespace graph with the dependencies that only `probable` references show, besides
    /// the certain ones: the graph of the possible cycles (issue #1844). The default is the
    /// certain graph, which shows no more cycles than `namespace_graph`.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn possible_namespace_graph(&self, snapshot: SnapshotId) -> Result<NamespaceGraph, CodedError> {
        self.namespace_graph(snapshot)
    }

    /// The types that use one type and the types it uses, with the number of references; `None`
    /// if the symbol is not a type of the snapshot.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn type_focus(
        &self,
        snapshot: SnapshotId,
        symbol: SymbolId,
    ) -> Result<Option<TypeFocus>, CodedError>;
}

/// A type next to the focus, and the references between them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeNeighbour {
    /// The neighbouring type.
    pub label: SymbolLabel,
    /// Number of references behind the link.
    pub count: u32,
}

/// One type with the types that use it and the types it uses, the most referenced first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeFocus {
    /// The type itself.
    pub focus: SymbolLabel,
    /// Types that use it.
    pub users: Vec<TypeNeighbour>,
    /// Types it uses.
    pub used: Vec<TypeNeighbour>,
}
