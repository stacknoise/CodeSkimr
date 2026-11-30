//! Understanding code (adapters: `codeskimr_parsing` and the metrics of `codeskimr_domain`).

use std::collections::{HashMap, HashSet};
use std::time::Duration;

use codeskimr_domain::{
    ContentHash, FileId, Fingerprints, FolderPath, LanguageId, Metric, Project, QualifiedName,
    Reference, ReferenceKind, RelativePath, SnapshotId, SourceFile, Span, Symbol, SymbolCounts,
    SymbolId, SymbolLines, SymbolPair,
};

use super::DiscoveredFile;
use crate::cancel::CancelToken;
use crate::error::CodedError;
use crate::ids::IdSequence;

/// What to analyse in one file.
#[derive(Debug, Clone, Copy)]
pub struct AnalyzeRequest<'a> {
    /// Folder that holds the project files.
    pub root: &'a FolderPath,
    /// Snapshot the file belongs to.
    pub snapshot: SnapshotId,
    /// The file to analyse.
    pub file: &'a DiscoveredFile,
    /// Where ids for the file and its symbols come from.
    pub ids: &'a IdSequence,
    /// The folder below which the packages of a folder language start (ADR 0119), relative to the
    /// project; `None` for the project folder itself. Only a pack that names symbols after folders
    /// reads it.
    pub starting_folder: Option<&'a RelativePath>,
}

/// What the syntax says about the thing in front of the dot of `receiver.name` (blueprint 9.2,
/// step 3). The adapter reports only what it can read from the syntax of the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Receiver {
    /// The receiver is a variable whose declared type is written in the file, or a creation
    /// expression such as `new Foo()`.
    Typed(QualifiedName),
    /// The receiver is a name as written; it may be a type (static access) or a member.
    Named(QualifiedName),
    /// The receiver is the enclosing object itself (`this`, `self`).
    Own,
    /// The receiver is the base of the enclosing object (`base`, `super`).
    Base,
    /// There is a receiver, but the syntax does not tell its type: a variable without a written
    /// type (`var x = make()`), a call result or a chain. The member name alone may then belong
    /// to any type, so the resolver must not pick a scope member of the enclosing type for it.
    Unknown,
    /// A name without receiver inside a function of a language in which a member always needs its
    /// receiver (`self.x` in Python): the name is a local or belongs to a scope outside every type,
    /// never to a member of the enclosing type (ADR 0053).
    Free,
}

/// An occurrence of a name that is not yet mapped to a symbol.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingReference {
    /// Symbol that contains the occurrence.
    pub from: SymbolId,
    /// File of the occurrence.
    pub file: FileId,
    /// Range of the occurrence.
    pub span: Span,
    /// Kind of use.
    pub kind: ReferenceKind,
    /// The name as written, to be resolved. An import names exactly one qualified name.
    pub target: QualifiedName,
    /// What the syntax says about the receiver in front of the name, if there is one.
    pub receiver: Option<Receiver>,
}

/// The syntax fingerprints of one function-like symbol (blueprint 10.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymbolFingerprints {
    /// The function, method or constructor.
    pub symbol: SymbolId,
    /// Its winnowed fingerprints; never empty.
    pub fingerprints: Fingerprints,
}

/// The content hash of one symbol (ADR 0068): over the token stream of its span, whitespace and
/// comments excluded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymbolHash {
    /// The type or member.
    pub symbol: SymbolId,
    /// Its hash.
    pub hash: ContentHash,
}

/// Everything the analysis found in one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileFacts {
    /// The file as stored in the snapshot.
    pub file: SourceFile,
    /// Symbols declared in the file.
    pub symbols: Vec<Symbol>,
    /// Names used in the file that still need resolving.
    pub pending: Vec<PendingReference>,
    /// Fingerprints of the callable symbols that are long enough; empty if fingerprinting is off.
    pub fingerprints: Vec<SymbolFingerprints>,
    /// The counts behind the metrics of the file's callables, types and module (ADR 0015).
    pub counts: Vec<SymbolCounts>,
    /// The zero-based lines of the literals of each callable that has some (R-06); empty for a
    /// pack that does not report literals.
    pub literal_sites: Vec<SymbolLines>,
    /// The content hashes of the types and members of the file (ADR 0068).
    pub hashes: Vec<SymbolHash>,
}

/// Parses one file and extracts its symbols (Parse and Extract of blueprint section 7).
pub trait FileAnalyzer: Send + Sync {
    /// Analyses the file with the matching language pack.
    ///
    /// # Errors
    /// A coded failure such as `PRS-101`, `PRS-201` or `PRS-501`.
    fn analyze(&self, request: &AnalyzeRequest<'_>) -> Result<FileFacts, CodedError>;

    /// How the packs name symbols, as text that changes whenever a rule that changes the names
    /// does (ADR 0036). An incremental scan only keeps files of a snapshot with the same text.
    /// The default knows no rule.
    fn naming_rules(&self) -> String {
        String::new()
    }

    /// How long loading the grammar and queries of languages has taken so far (ADR 0059). The scan
    /// leaves it out of the time it reports. The result is a clock of the whole analyzer: with
    /// workers that analyze other languages meanwhile, or scans that run at the same time, a scan
    /// subtracts the loads of the others too, so its time can be a little too short.
    fn pack_load_time(&self) -> Duration {
        Duration::ZERO
    }

    /// Whether an installed pack names the symbols of a file after its folder (ADR 0119). The scan
    /// then asks for the starting folder of the project and records it with the naming rules.
    fn names_by_folder(&self) -> bool {
        false
    }

    /// Whether `path` is a test file of `language` (`test_patterns` of its pack). The resolver
    /// reports a use from a test file with the kind `test`. The default knows no test file.
    fn is_test_file(&self, _language: &LanguageId, _path: &RelativePath) -> bool {
        false
    }

    /// The family of `language`: names of one family may refer to each other, names of different
    /// families never do (`family` of the pack). The default is the language itself.
    fn language_family(&self, language: &LanguageId) -> String {
        language.as_str().to_owned()
    }
}

/// Fingerprints a piece of code that is not part of a scanned file, for `find_similar_code`
/// (blueprint 10.4). It uses the same normalisation and parameters as the fingerprints of a scan,
/// so the values are comparable with the stored ones.
pub trait SnippetFingerprinter: Send + Sync {
    /// The fingerprints of `source`, which is parsed as the content of a file of `language`.
    /// The result is empty if the snippet is shorter than the configured minimum.
    ///
    /// # Errors
    /// `PRS-201` if no language pack is installed for `language`, `PRS-501` if parsing takes too
    /// long, or another coded failure of the `PRS` group.
    fn fingerprint(&self, language: &LanguageId, source: &str) -> Result<Fingerprints, CodedError>;
}

/// What a resolution run found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Resolution {
    /// The references that were found.
    pub references: Vec<Reference>,
    /// How many places were given up because their name reaches more symbols than the limit and
    /// nothing else narrows it down (`RES-304`, ADR 0084).
    pub given_up: u64,
}

/// Maps pending references to symbols (blueprint section 9).
pub trait ReferenceResolver: Send + Sync {
    /// Resolves `pending` against the global symbol table `symbols`. Names that match nothing are
    /// dropped; ambiguous ones become `Confidence::Probable`. A call, read, write or type use in
    /// one of the test files (first of `files`) is reported with the kind `test`.
    ///
    /// An occurrence reaches only symbols of files in its own language family (second of `files`, by
    /// file); a file without an entry belongs to no family and reaches everything.
    ///
    /// A run that sees `cancel` raised stops with `PRJ-303`.
    ///
    /// # Errors
    /// A coded failure of the `RES` group, or `PRJ-303` if the scan was cancelled.
    fn resolve(
        &self,
        symbols: &[Symbol],
        pending: &[PendingReference],
        files: (&HashSet<FileId>, &HashMap<FileId, String>),
        run: (&IdSequence, &CancelToken),
    ) -> Result<Resolution, CodedError>;
}

/// Computes the metrics of blueprint section 6.1 (strategy: interchangeable by configuration).
pub trait MetricsCalculator: Send + Sync {
    /// Measures what the scan analysed. `symbols` are those of the whole snapshot, also of
    /// unchanged files in an incremental scan, and `references` with `pairs` cover all its
    /// references, so coupling is computed on complete data: `pairs` stand for the references of
    /// the files that an incremental scan left in the store (ADR 0086). `counts` come from the
    /// files that were analysed; the metrics of the other files stay as they are.
    ///
    /// # Errors
    /// A coded failure if a value cannot be computed.
    fn measure(
        &self,
        symbols: &[Symbol],
        references: &[Reference],
        pairs: &[SymbolPair],
        counts: &[SymbolCounts],
    ) -> Result<Vec<Metric>, CodedError>;
}

/// Where the packages of a folder language start in a project (ADR 0119).
pub trait StartingFolders: Send + Sync {
    /// The folder below which the packages of `project` start, relative to the project folder;
    /// `None` if they start at the project folder itself.
    fn starting_folder(&self, project: &Project) -> Option<RelativePath>;
}
