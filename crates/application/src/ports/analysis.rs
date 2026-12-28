//! Understanding code (adapters: `codeskimr_parsing` and the metrics of `codeskimr_domain`).

use std::collections::{HashMap, HashSet};
use std::path::Path;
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
    /// The packages whose name starts the names inside their files, found by
    /// [`FileAnalyzer::naming_packages`] (ADR 0287); empty for a project without them.
    pub packages: &'a [WorkspaceCrate],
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
    /// The receiver is the result of a call of a function or method of this name, or a variable
    /// that holds it (`a.Make().Run()`, `x := Make(); x.Run()`): the return type of the callable
    /// tells its type if every callable of the name agrees (ADR 0231).
    Call(QualifiedName),
    /// The receiver is the result of a chain of calls (`a.Make().Next().Run()`): the names of
    /// the callables, the innermost first, at least two. The result type of each call is looked up
    /// among the members of the type of the call before it (ADR 0242).
    Chain(Vec<QualifiedName>),
    /// The name of an import is written behind this first segment of its path (`codeskimr_codes`
    /// in `use codeskimr_codes::ErrorCode`): which package of the workspace it comes from. Name
    /// resolution does not look at it (ADR 0136).
    Root(QualifiedName),
    /// The name stands in a markup file that is bound to a class (`x:Class`) and is the end of a
    /// path that the compiler reads from that class (`{x:Bind ViewModel.Title}`): the first name
    /// is the class, the rest the names in front of the occurrence, outermost first (ADR 0284).
    /// The members of the class and, through their declared types, of the types on the path are
    /// preferred; where the class or a type is unknown the name is looked up as without receiver.
    Page(Vec<QualifiedName>),
    /// The name is a type written behind a namespace that the file spells out or binds to a prefix
    /// (`xmlns:local="using:Demo.Views"` for `<local:Card/>`, ADR 0306): among the symbols of the
    /// name, those declared directly in that namespace are meant; where there are none the name is
    /// looked up as without receiver.
    Namespace(QualifiedName),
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
    /// The number of arguments of a call, if the pack reports it (ADR 0191); `None` is "not known".
    pub arguments: Option<u16>,
    /// The number of type arguments written behind the name (`2` for `Pair<A, B>`, `0` for
    /// `Pair`), if the pack counts them (ADR 0274); `None` is "not known". A type of the project
    /// with another number of type parameters is not meant by the name.
    pub type_arguments: Option<u16>,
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
    /// The qualified names that the convention check gives the symbols, parallel to `symbols`
    /// (without the package and the starting folder of the scan, ADR 0303); empty if they are the
    /// names of `symbols`.
    pub check_names: Vec<QualifiedName>,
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

impl FileFacts {
    /// The name the convention check gives the symbol at `index` of `symbols` (ADR 0303): the one
    /// of `check_names` if that list fits `symbols`, otherwise the name of the scan.
    #[must_use]
    pub fn check_name(&self, index: usize) -> Option<&QualifiedName> {
        if self.check_names.len() == self.symbols.len() {
            self.check_names.get(index)
        } else {
            self.symbols.get(index).map(|symbol| &symbol.qualified_name)
        }
    }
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

    /// The pack loading time that has come since `before`, a value of [`Self::pack_load_time`] that
    /// was read earlier. This is what a scan leaves out of its time; the scanner and the summary
    /// of the console take it the same way.
    fn pack_load_time_since(&self, before: Duration) -> Duration {
        self.pack_load_time().saturating_sub(before)
    }

    /// The packages of the project below `root` whose name starts the names of the symbols in
    /// their files (ADR 0287), found on disk from the manifests, sorted by folder. Empty if no
    /// installed pack names symbols after packages or the project has none. The scan records them
    /// with the naming rules: after a package came, went or was renamed the names differ.
    fn naming_packages(&self, _root: &FolderPath) -> Vec<WorkspaceCrate> {
        Vec::new()
    }

    /// Whether an installed pack names the symbols of a file after its folder (ADR 0119). The scan
    /// then asks for the starting folder of the project and records it with the naming rules.
    fn names_by_folder(&self) -> bool {
        false
    }

    /// Whether the analysis of a file of `language` depends on which other files exist, because
    /// the pack resolves the module of an import to a file (ADR 0146). A file that comes or goes
    /// then changes what the files that import it name, so an incremental scan that sees one analyses
    /// the files of the language whose imports could name it again ([`Self::files_naming_moved`]). The
    /// default knows no such language.
    fn resolves_imports_by_file(&self, _language: &LanguageId) -> bool {
        false
    }

    /// Of the `candidates` (files of `language`, paths relative to `root`) those whose imports
    /// could name one of the `moved` files, which came or went since the last scan (ADR 0146,
    /// addendum). It may name too many, never too few. The default names all of them.
    fn files_naming_moved(
        &self,
        _root: &Path,
        _language: &LanguageId,
        _moved: &[RelativePath],
        candidates: &[RelativePath],
    ) -> Vec<RelativePath> {
        candidates.to_vec()
    }

    /// A fingerprint of the configuration files below `root` that decide what an import names
    /// (the `tsconfig.json` files and what they extend, ADR 0146). It becomes part of the naming
    /// rules of a scan, so an incremental scan after one of them changed is a full scan. The
    /// default knows no such file.
    fn module_config_state(&self, _root: &Path) -> String {
        String::new()
    }

    /// The configuration files below `root` (see [`Self::module_config_state`]) that could not be
    /// read or are invalid, so that their aliases are ignored (ADR 0146). The scan names them in
    /// the list of files left out. The default knows none.
    fn module_config_problems(&self, _root: &Path) -> Vec<RelativePath> {
        Vec::new()
    }

    /// Whether `path` is a test file of `language` (`test_patterns` of its pack). The resolver
    /// reports a use from a test file with the kind `test`. The default knows no test file.
    fn is_test_file(&self, _language: &LanguageId, _path: &RelativePath) -> bool {
        false
    }

    /// Whether the names of the top-level declarations of `language` are visible from every file
    /// of the project (`global_names` of the pack, ADR 0178). The default says no.
    fn names_are_global(&self, _language: &LanguageId) -> bool {
        false
    }

    /// Whether a member of a receiver of unknown type is looked for among the symbols that its file
    /// reaches first (`member_lookup` of the pack, ADR 0309). The default says no.
    fn members_by_reach(&self, _language: &LanguageId) -> bool {
        false
    }

    /// Whether the pack of `language` reads the packages of a workspace from manifests (`Cargo.toml`).
    /// Without a manifest in the scan, an import of such a language then names a package that the
    /// scan does not know, not a library. The default says no.
    fn has_workspace_rules(&self, _language: &LanguageId) -> bool {
        false
    }

    /// The family of `language`: names of one family may refer to each other, names of different
    /// families never do (`family` of the pack). The default is the language itself.
    fn language_family(&self, language: &LanguageId) -> String {
        language.as_str().to_owned()
    }

    /// The family of the file at `path`: that of its extension if the pack names one for it
    /// (`extension_families`, ADR 0301), else `language_family`. The default is the latter.
    fn file_family(&self, language: &LanguageId, _path: &RelativePath) -> String {
        self.language_family(language)
    }

    /// The packages of the workspace below `root` that the packs of the files name (`[workspace]`
    /// of a `language.toml`, ADR 0136), found from the paths of the scanned `files`. The default
    /// knows no package.
    fn workspace_crates(&self, _root: &FolderPath, _files: &[RelativePath]) -> Vec<WorkspaceCrate> {
        Vec::new()
    }
}

/// A package of the workspace, a unit that is built on its own and that other units use by its
/// name (a cargo package, ADR 0136).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceCrate {
    /// The name by which code of other packages writes it (`-` read as `_`).
    pub name: String,
    /// The folder of the package, relative to the project; empty for the project folder itself.
    pub folder: String,
    /// The root file of the package (`lib.rs`, else `main.rs`), relative to the project.
    pub root_file: RelativePath,
    /// The names of the packages of the workspace that this package lists as dependencies.
    pub uses: Vec<String>,
    /// The dependencies that this package renamed in its manifest, as (written name, real name):
    /// `foo = { package = "bar" }` is written `foo` and is the package `bar`. Imports of a written
    /// name whose real name is a package of the workspace are no library either (issue #2139).
    pub aliases: Vec<(String, String)>,
}

/// Which files a name written in one file may reach (blueprint 9.2, step 5).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Reach {
    /// Files that are test files of their language: a use from one is reported as a test use.
    pub test_files: HashSet<FileId>,
    /// Files that are tests, test data or examples by their folders and names
    /// (`is_example_path`): a bare member name in other files never means a member of one of them
    /// (ADR 0301).
    pub example_files: HashSet<FileId>,
    /// The language family of each file: names of one family may refer to each other (`family` of
    /// the pack); a file without an entry belongs to no family and reaches everything.
    pub families: HashMap<FileId, String>,
    /// Files of a language whose top-level names are visible from every file (ADR 0178): a name
    /// that only one top-level declaration of the project bears is no last resort there.
    pub global_files: HashSet<FileId>,
    /// Files of a language whose members of unknown receivers go by reach first (ADR 0309).
    pub reached_member_files: HashSet<FileId>,
    /// The package (workspace crate) of each file, by index into `units`.
    pub package_of: HashMap<FileId, usize>,
    /// For each package the packages whose symbols its files may use: itself, its dependencies and
    /// theirs. A file of no package reaches everything.
    pub units: Vec<HashSet<usize>>,
    /// The names of the packages of the project, as the first segment of an import writes them
    /// (`codeskimr_domain` in `use codeskimr_domain::Span`): every other first segment names a
    /// library.
    pub package_names: HashSet<String>,
    /// Files of a language whose packages come from manifests while the scan holds none: the first
    /// segment of an import of such a file may name a package that is unknown, so no import counts
    /// as one from a library.
    pub unmanifested_files: HashSet<FileId>,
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
    /// one of the test files of `reach` is reported with the kind `test`.
    ///
    /// An occurrence reaches only symbols of files in its own language family and, in a workspace,
    /// only symbols of its own package and of the packages it depends on (`reach`); a file without
    /// an entry belongs to no family or package and reaches everything.
    ///
    /// A run that sees `cancel` raised stops with `PRJ-303`.
    ///
    /// # Errors
    /// A coded failure of the `RES` group, or `PRJ-303` if the scan was cancelled.
    fn resolve(
        &self,
        symbols: &[Symbol],
        pending: &[PendingReference],
        reach: &Reach,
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
