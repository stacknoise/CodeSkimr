//! A loaded language pack: grammar, rules and compiled queries.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::thread;

use codeskimr_domain::{LanguageId, SymbolKind};
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use tree_sitter::{Language, Query};

use crate::captures::{MetricsQuery, Vocabulary};
use crate::consts::{
    COMPILE_STACK_BYTES, COMPILE_THREAD_NAME, ID_MISMATCH, LOAD_PANIC_SEPARATOR, LOAD_PANICKED,
    METRICS_QUERY_FILE, NOT_INSIDE_SEPARATOR, PATH_DOT, PATH_SEPARATORS, QUERIES_FILE_UNKNOWN,
    QUERIES_FROM_CHAINED, QUERIES_FROM_INVALID, QUERIES_FROM_MISSING, QUERIES_FROM_SELF,
    QUERY_JOIN, REFERENCES_QUERY_FILE, SHAREABLE_QUERY_FILES, SHARED_FOLDER_PREFIX,
    SYMBOLS_QUERY_FILE, TEST_PATTERN_SEPARATOR,
};
use crate::error::ParsingError;
use crate::fast_hash::FastSet;
use crate::grammar;
use crate::manifest::{
    ArgumentRules, Blanking, DocBlock, DocSummary, EntryPointRules, GenericRules, NameCase,
    NamespaceSource, PackManifest, QueriesFrom, TestCodeRules, Tier, ValueNames,
};
use crate::modules::ModulePaths;
use crate::visibility::Visibilities;

/// The family of a pack and the families of single file extensions that differ from it.
struct Families {
    /// `family` of the manifest, else the id of the pack.
    pack: String,
    /// `extension_families` of the manifest.
    by_extension: std::collections::BTreeMap<String, String>,
}

impl Families {
    fn of(
        family: Option<String>,
        by_extension: std::collections::BTreeMap<String, String>,
        id: &str,
    ) -> Self {
        Self {
            pack: family.unwrap_or_else(|| id.to_owned()),
            by_extension,
        }
    }
}

/// Everything the analyzer needs to understand one language.
pub struct LanguagePack {
    pub(crate) id: LanguageId,
    /// The family of the pack (`family` of its manifest, else its id).
    families: Families,
    pub(crate) tier: Tier,
    pub(crate) extensions: Vec<String>,
    project_files: Vec<String>,
    test_patterns: Vec<String>,
    test_files: GlobSet,
    pub(crate) language: Language,
    pub(crate) separator: String,
    /// How the path of the file takes part in the names (ADR 0036, ADR 0052).
    pub(crate) path_names: PathNames,
    /// Where the namespace of a symbol comes from; the folder of the file starts the qualified
    /// names inside it for `Folder` (ADR 0119).
    pub(crate) namespace: NamespaceSource,
    /// How names are compared (ADR 0113).
    pub(crate) name_case: NameCase,
    /// Whether a name without receiver inside a function can mean a member of its type (ADR 0053).
    pub(crate) bare_names_reach_members: bool,
    /// Names that occurrences stand for although the code does not write them.
    pub(crate) implied: ImpliedNames,
    /// The escape mark of declared names; marks around names are taken off if set (ADR 0178).
    pub(crate) name_escape: Option<char>,
    /// What is blanked out of the source before parsing (ADR 0094, ADR 0137).
    pub(crate) blank: Blanking,
    /// Which declarations are test code by what is written at them (ADR 0141).
    pub(crate) test_code: Option<TestCodeRules>,
    /// Where the names are inside the value of an attribute (ADR 0156).
    pub(crate) value_names: Option<ValueNames>,
    /// How the module of an import names a file (ADR 0146).
    pub(crate) module_paths: Option<ModulePaths>,
    /// Which functions and methods the runtime or a framework calls by name (ADR 0151).
    pub(crate) entry_points: Option<EntryPointRules>,
    /// How the parameters of a callable give the number of arguments of a call (ADR 0191).
    pub(crate) arguments: Option<ArgumentRules>,
    /// Which nodes hold type parameters and type arguments (ADR 0274).
    pub(crate) generics: Option<GenericRules>,
    /// Joins group and member names, and the parts of a qualified name in the code (ADR 0129).
    pub(crate) group_separator: Option<String>,
    /// Kinds whose bare names in the same file are reads (ADR 0129).
    pub(crate) kind_rules: KindRules,
    pub(crate) comment_nodes: FastSet<String>,
    /// Node kinds whose start and end the content hash marks (blocks without delimiting tokens).
    pub(crate) block_nodes: FastSet<String>,
    pub(crate) doc_prefixes: Vec<String>,
    pub(crate) doc_before_declaration: Option<FastSet<String>>,
    pub(crate) doc_wrappers: FastSet<String>,
    /// The words and node kinds that declarations are told apart by.
    pub(crate) words: DeclarationWords,
    /// Kind a declaration gets inside a parent: (parent kind, kind) to kind.
    kinds_by_parent: HashMap<(SymbolKind, SymbolKind), SymbolKind>,
    pub(crate) doc_summary: Option<DocSummary>,
    pub(crate) doc_block: Option<DocBlock>,
    pub(crate) body_nodes: FastSet<String>,
    pub(crate) identifier_nodes: FastSet<String>,
    pub(crate) literal_nodes: FastSet<String>,
    pub(crate) visibility: Visibilities,
    pub(crate) queries: Queries,
}

/// The compiled queries of a pack.
pub(crate) struct Queries {
    pub(crate) symbols: Vocabulary,
    pub(crate) references: Option<Vocabulary>,
    pub(crate) metrics: Option<MetricsQuery>,
}

/// The kinds that keywords and file names give, read from the labels of the manifest.
pub(crate) struct KindRules {
    /// Kinds whose bare names in the same file are reads.
    pub(crate) file_bound: HashSet<SymbolKind>,
    /// Kinds of which a name gives one symbol per file, at its first place (`unique_kinds`).
    pub(crate) unique: HashSet<SymbolKind>,
    /// Node kinds that hold no symbols (`symbols_not_inside`), each with the texts of its first
    /// named child that limit the rule to those nodes; no text means every node of the kind.
    pub(crate) no_symbols_inside: HashMap<String, Vec<String>>,
    /// Modifier keyword to the kind a declaration with it gets.
    pub(crate) modifiers: HashMap<String, SymbolKind>,
    /// File name suffix to the kind of the symbol that a file with it holds (ADR 0206).
    pub(crate) files: Vec<(String, SymbolKind)>,
}

/// The names that an occurrence stands for although the code does not write them.
#[derive(Debug, Clone, Default)]
pub(crate) struct ImpliedNames {
    /// The member that an occurrence marked `@implied` calls (ADR 0206).
    pub(crate) member: Option<String>,
    /// The suffix that an attribute may leave out (`Attribute` in C#, ADR 0302).
    pub(crate) attribute_suffix: Option<String>,
    /// Wrapper types that a declared type looks through (`Box<T>` is `T`, ADR 0304).
    pub(crate) transparent_types: Vec<String>,
}

impl ImpliedNames {
    fn of(manifest: &PackManifest) -> Self {
        Self {
            member: manifest.implied_name.clone(),
            attribute_suffix: manifest.attribute_suffix.clone(),
            transparent_types: manifest.transparent_types.clone(),
        }
    }
}

/// How the path of a file takes part in the qualified names inside it.
#[derive(Debug, Clone, Default)]
pub(crate) struct PathNames {
    /// Whether the name of the file starts every qualified name (ADR 0036).
    pub(crate) file_in_names: bool,
    /// Folders that the names leave out (ADR 0052).
    pub(crate) skipped: Vec<String>,
    /// Files, without extension, that stand for their folder (ADR 0052).
    pub(crate) roots: Vec<String>,
    /// Whether the names inside the files of a package start with the name of the package
    /// instead of the folders above its source folder (ADR 0287).
    pub(crate) from_package: bool,
}

impl PathNames {
    fn of(manifest: &PackManifest) -> Self {
        Self {
            file_in_names: manifest.file_in_names,
            skipped: manifest.skip_path_segments.clone(),
            roots: manifest.root_files.clone(),
            from_package: manifest
                .workspace
                .as_ref()
                .is_some_and(|rules| rules.names_from_package),
        }
    }
}

/// Reads the entries of `symbols_not_inside`: `kind` or `kind=text` (ADR 0313).
fn not_inside_rules(entries: &[String]) -> HashMap<String, Vec<String>> {
    let mut rules: HashMap<String, Vec<String>> = HashMap::new();
    for entry in entries {
        match entry.split_once(NOT_INSIDE_SEPARATOR) {
            Some((kind, text)) => rules
                .entry(kind.to_string())
                .or_default()
                .push(text.to_string()),
            None => {
                rules.entry(entry.clone()).or_default();
            }
        }
    }
    rules
}

impl KindRules {
    fn read(manifest: &PackManifest) -> Result<Self, String> {
        Ok(Self {
            file_bound: kind_set(&manifest.file_bound_kinds)?,
            unique: kind_set(&manifest.unique_kinds)?,
            no_symbols_inside: not_inside_rules(&manifest.symbols_not_inside),
            modifiers: modifier_kinds(manifest.modifier_kinds.clone())?,
            files: file_symbols(manifest.file_symbols.clone())?,
        })
    }
}

/// The compiled parts of a pack that its manifest does not give (see [`LanguagePack::assemble`]).
struct Built<'a> {
    language: Language,
    queries: Queries,
    folder: &'a str,
}

impl Built<'_> {
    /// Turns the reason a part of the manifest is invalid into the error of this pack.
    fn invalid(&self) -> impl Fn(String) -> ParsingError + '_ {
        |reason| ParsingError::invalid(self.folder, reason)
    }
}

impl LanguagePack {
    /// The name as the pack compares it: folded to lower case if the language does not tell the
    /// cases apart (ADR 0113).
    pub(crate) fn fold_name<'a>(&self, name: &'a str) -> Cow<'a, str> {
        match self.name_case {
            NameCase::Keep => Cow::Borrowed(name),
            NameCase::Lower => Cow::Owned(name.to_lowercase()),
        }
    }

    /// Loads the pack in `dir`: `language.toml`, `symbols.scm` and the optional `references.scm` and
    /// `metrics.scm`.
    ///
    /// # Errors
    /// [`ParsingError::PackInvalid`] if a file is missing or malformed, the grammar is unknown, a
    /// query does not compile or uses a capture outside the vocabulary.
    pub fn load(dir: &Path) -> Result<Self, ParsingError> {
        let folder = folder_name(dir);
        let invalid = |reason: String| ParsingError::invalid(folder.clone(), reason);
        let manifest = PackManifest::read(dir)?;
        let language =
            grammar::builtin(&manifest.grammar).ok_or_else(|| invalid(manifest.grammar.clone()))?;
        let shared = shared_queries(dir, &manifest, &folder)?;
        let text = |file: &str| query_text(dir, shared.as_ref(), file, &folder);
        let symbols =
            text(SYMBOLS_QUERY_FILE)?.ok_or_else(|| invalid(SYMBOLS_QUERY_FILE.to_owned()))?;
        let references = text(REFERENCES_QUERY_FILE)?;
        let metrics = text(METRICS_QUERY_FILE)?;
        let sources = (symbols, references, metrics);
        let queries = Self::compile_queries(&language, sources, &folder)?;
        Self::assemble(
            manifest,
            Built {
                language,
                queries,
                folder: &folder,
            },
        )
    }

    /// Compiles the queries of a pack. Compiling a query of a full-tier pack takes long, so the
    /// three compile side by side.
    fn compile_queries(
        language: &Language,
        (symbols, references, metrics): (String, Option<String>, Option<String>),
        folder: &str,
    ) -> Result<Queries, ParsingError> {
        let (symbols, references, metrics) = thread::scope(|scope| {
            let symbols = compiling(scope, folder, || compile(language, &symbols, folder));
            let references = compiling(scope, folder, || {
                references
                    .map(|source| compile(language, &source, folder))
                    .transpose()
            });
            let metrics = compiling(scope, folder, || {
                metrics
                    .map(|source| load_metrics(language, &source, folder))
                    .transpose()
            });
            (
                joined(symbols, folder),
                joined(references, folder),
                joined(metrics, folder),
            )
        });
        // The first failure in the order of the files is reported, whichever thread was first.
        Ok(Queries {
            symbols: symbols?,
            references: references?,
            metrics: metrics?,
        })
    }

    fn assemble(manifest: PackManifest, built: Built<'_>) -> Result<Self, ParsingError> {
        Ok(Self {
            implied: ImpliedNames::of(&manifest),
            path_names: PathNames::of(&manifest),
            words: DeclarationWords::of(&manifest),
            kind_rules: KindRules::read(&manifest).map_err(built.invalid())?,
            visibility: Visibilities::resolve(manifest.visibility).map_err(built.invalid())?,
            kinds_by_parent: parent_kinds(manifest.kinds_by_parent).map_err(built.invalid())?,
            families: Families::of(manifest.family, manifest.extension_families, &manifest.id),
            id: pack_id(&manifest.id, built.folder)?,
            tier: manifest.tier,
            extensions: manifest.extensions,
            project_files: manifest.manifest_files,
            test_files: test_files(&manifest.test_patterns).map_err(built.invalid())?,
            test_patterns: manifest.test_patterns,
            language: built.language,
            separator: manifest.separator,
            namespace: manifest.namespace,
            name_case: manifest.name_case,
            bare_names_reach_members: manifest.bare_names_reach_members,
            name_escape: manifest.name_escape,
            blank: manifest.blank,
            test_code: manifest.test_code,
            value_names: manifest.value_names,
            module_paths: manifest.module_paths,
            entry_points: manifest.entry_points,
            arguments: manifest.arguments,
            generics: manifest.generics,
            group_separator: manifest.group_separator,
            comment_nodes: manifest.comment_nodes.into_iter().collect(),
            block_nodes: manifest.block_nodes.into_iter().collect(),
            doc_prefixes: manifest.doc_prefixes,
            doc_before_declaration: manifest.doc_before_declaration.map(into_set),
            doc_wrappers: into_set(manifest.doc_wrappers),
            doc_summary: manifest.doc_summary,
            doc_block: manifest.doc_block,
            body_nodes: manifest.body_nodes.into_iter().collect(),
            identifier_nodes: manifest.identifier_nodes.into_iter().collect(),
            literal_nodes: manifest.literal_nodes.into_iter().collect(),
            queries: built.queries,
        })
    }

    /// The kind a declaration of `kind` gets inside a parent of kind `parent`.
    pub(crate) fn kind_in(&self, parent: Option<SymbolKind>, kind: SymbolKind) -> SymbolKind {
        parent
            .and_then(|parent| self.kinds_by_parent.get(&(parent, kind)))
            .copied()
            .unwrap_or(kind)
    }

    /// Id of the language.
    #[must_use]
    pub const fn id(&self) -> &LanguageId {
        &self.id
    }

    /// Tier of the pack.
    #[must_use]
    pub const fn tier(&self) -> Tier {
        self.tier
    }

    /// Project manifest files of the language, such as `Cargo.toml`.
    #[must_use]
    pub fn project_files(&self) -> &[String] {
        &self.project_files
    }

    /// Glob patterns that match test files.
    #[must_use]
    pub fn test_patterns(&self) -> &[String] {
        &self.test_patterns
    }

    /// Whether `path` (relative to the project, with `/`) is a test file of the language: one of
    /// the `test_patterns` matches.
    #[must_use]
    pub fn is_test_file(&self, path: &str) -> bool {
        self.test_files.is_match(path)
    }

    /// The family of the pack: packs of one family may use each other's symbols.
    #[must_use]
    pub fn family(&self) -> &str {
        &self.families.pack
    }

    /// The family of the file at `path`: that of its extension if the pack names one, else the
    /// family of the pack.
    #[must_use]
    pub fn file_family(&self, path: &str) -> &str {
        path.rsplit_once(PATH_DOT)
            .and_then(|(_, extension)| self.families.by_extension.get(extension))
            .map_or(self.families.pack.as_str(), String::as_str)
    }

    /// File extensions the pack claims, without the dot.
    #[must_use]
    pub fn extensions(&self) -> &[String] {
        &self.extensions
    }
}

/// The kinds that a modifier keyword gives to a declaration.
fn modifier_kinds(labels: HashMap<String, String>) -> Result<HashMap<String, SymbolKind>, String> {
    labels
        .into_iter()
        .map(|(keyword, label)| {
            Ok((
                keyword,
                SymbolKind::from_str(&label).map_err(|e| e.to_string())?,
            ))
        })
        .collect()
}

/// The file symbols, the longest suffix first so that the most specific one wins.
fn file_symbols(labels: HashMap<String, String>) -> Result<Vec<(String, SymbolKind)>, String> {
    let mut kinds: Vec<(String, SymbolKind)> = modifier_kinds(labels)?.into_iter().collect();
    kinds.sort_by(|a, b| b.0.len().cmp(&a.0.len()).then_with(|| a.0.cmp(&b.0)));
    Ok(kinds)
}

fn kind_set(labels: &[String]) -> Result<HashSet<SymbolKind>, String> {
    labels
        .iter()
        .map(|label| SymbolKind::from_str(label).map_err(|e| e.to_string()))
        .collect()
}

fn parent_kinds(
    rules: HashMap<String, HashMap<String, String>>,
) -> Result<HashMap<(SymbolKind, SymbolKind), SymbolKind>, String> {
    let parse = |label: &str| SymbolKind::from_str(label).map_err(|_| label.to_owned());
    let mut kinds = HashMap::new();
    for (parent, inner) in rules {
        for (from, to) in inner {
            kinds.insert((parse(&parent)?, parse(&from)?), parse(&to)?);
        }
    }
    Ok(kinds)
}

/// The items as a set.
fn into_set(items: Vec<String>) -> FastSet<String> {
    items.into_iter().collect()
}

/// The patterns of the manifest as one matcher; a broken pattern is a reason for the pack.
fn test_files(patterns: &[String]) -> Result<GlobSet, String> {
    let mut builder = GlobSetBuilder::new();
    for pattern in patterns {
        let glob = GlobBuilder::new(pattern)
            .literal_separator(true)
            .build()
            .map_err(|e| {
                [pattern.as_str(), e.kind().to_string().as_str()].join(TEST_PATTERN_SEPARATOR)
            })?;
        builder.add(glob);
    }
    builder.build().map_err(|e| e.to_string())
}

fn folder_name(dir: &Path) -> String {
    dir.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// A thread that compiles one query, or why it could not be started.
type Compiling<'scope, T> =
    Result<thread::ScopedJoinHandle<'scope, Result<T, ParsingError>>, ParsingError>;

/// Starts `work` on a thread of its own with the stack of a main thread: the query compiler of
/// tree-sitter recurses, and the default stack of a spawned thread is a quarter of that. A thread
/// that the system refuses to start is an error of the pack, not a panic.
fn compiling<'scope, T: Send + 'scope>(
    scope: &'scope thread::Scope<'scope, '_>,
    folder: &str,
    work: impl FnOnce() -> Result<T, ParsingError> + Send + 'scope,
) -> Compiling<'scope, T> {
    thread::Builder::new()
        .name(COMPILE_THREAD_NAME.to_owned())
        .stack_size(COMPILE_STACK_BYTES)
        .spawn_scoped(scope, work)
        .map_err(|error| ParsingError::invalid(folder, error.to_string()))
}

/// The result of a thread that compiled a query. A panic there is reported as an invalid pack with
/// the message of the panic, so that it reaches the log with the error of the scan.
fn joined<T>(started: Compiling<'_, T>, folder: &str) -> Result<T, ParsingError> {
    started?.join().unwrap_or_else(|payload| {
        let message = payload
            .downcast_ref::<&str>()
            .map(ToString::to_string)
            .or_else(|| payload.downcast_ref::<String>().cloned())
            .unwrap_or_default();
        let reason = [LOAD_PANICKED, LOAD_PANIC_SEPARATOR, message.as_str()].concat();
        Err(ParsingError::invalid(folder, reason))
    })
}

fn load_metrics(
    language: &Language,
    source: &str,
    folder: &str,
) -> Result<MetricsQuery, ParsingError> {
    let invalid = |reason: String| ParsingError::invalid(folder, reason);
    let query = Query::new(language, source).map_err(|e| invalid(e.to_string()))?;
    MetricsQuery::new(query).map_err(invalid)
}

fn compile(language: &Language, source: &str, folder: &str) -> Result<Vocabulary, ParsingError> {
    let invalid = |reason: String| ParsingError::invalid(folder, reason);
    let query = Query::new(language, source).map_err(|e| invalid(e.to_string()))?;
    Vocabulary::new(query).map_err(invalid)
}

/// The text of the query file `file` of the pack in `dir`: the text of the folders that
/// `queries.files` takes it from (ADRs 0056, 0236), in the order of `queries.from`, then the file
/// of the pack itself. `None` if none of them has it.
fn query_text(
    dir: &Path,
    shared: Option<&(&QueriesFrom, Vec<PathBuf>)>,
    file: &str,
    folder: &str,
) -> Result<Option<String>, ParsingError> {
    let read = |path: PathBuf| {
        if path.is_file() {
            fs::read_to_string(&path)
                .map(Some)
                .map_err(|e| ParsingError::invalid(folder, e.to_string()))
        } else {
            Ok(None)
        }
    };
    let mut texts = Vec::new();
    if let Some((_, bases)) = shared.filter(|(queries, _)| queries.files.iter().any(|f| f == file))
    {
        for base in bases {
            texts.extend(read(base.join(file))?);
        }
    }
    texts.extend(read(dir.join(file))?);
    Ok((!texts.is_empty()).then(|| texts.join(QUERY_JOIN)))
}

/// `queries` of the manifest with the folders it takes files from, after the checks of ADR 0056.
fn shared_queries<'m>(
    dir: &Path,
    manifest: &'m PackManifest,
    folder: &str,
) -> Result<Option<(&'m QueriesFrom, Vec<PathBuf>)>, ParsingError> {
    let Some(queries) = manifest.queries.as_ref() else {
        return Ok(None);
    };
    let bases = queries
        .from
        .iter()
        .map(|from| shared_dir(dir, queries, from, folder))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Some((queries, bases)))
}

/// The folder `from` that `queries` takes files from, after the checks of ADRs 0056 and 0236.
fn shared_dir(
    dir: &Path,
    queries: &QueriesFrom,
    from: &str,
    folder: &str,
) -> Result<PathBuf, ParsingError> {
    let invalid = |reason: &str| ParsingError::invalid(folder, [reason, from].concat());
    let plain = !from.is_empty() && !from.contains(PATH_SEPARATORS) && !from.contains(PATH_DOT);
    if !plain {
        return Err(invalid(QUERIES_FROM_INVALID));
    }
    if from == folder {
        return Err(invalid(QUERIES_FROM_SELF));
    }
    if let Some(unknown) = queries
        .files
        .iter()
        .find(|f| !SHAREABLE_QUERY_FILES.contains(&f.as_str()))
    {
        return Err(ParsingError::invalid(
            folder,
            [QUERIES_FILE_UNKNOWN, unknown].concat(),
        ));
    }
    let base = dir.parent().unwrap_or(dir).join(from);
    if from.starts_with(SHARED_FOLDER_PREFIX) {
        // A shared folder holds query files only: nothing to chain, and it must exist.
        return if base.is_dir() {
            Ok(base)
        } else {
            Err(invalid(QUERIES_FROM_MISSING))
        };
    }
    if PackManifest::read(&base)?.queries.is_some() {
        return Err(invalid(QUERIES_FROM_CHAINED));
    }
    Ok(base)
}

/// The language id of a manifest, which must equal the name of its folder.
pub(crate) fn pack_id(id: &str, folder: &str) -> Result<LanguageId, ParsingError> {
    if id != folder {
        return Err(ParsingError::invalid(folder, [ID_MISMATCH, id].concat()));
    }
    LanguageId::new(id).map_err(|e| ParsingError::invalid(folder, e.to_string()))
}

/// The modifier keywords that make a declaration static and the node kinds of the lists of type
/// parameters (ADR 0308), as sets.
#[derive(Debug, Clone, Default)]
pub(crate) struct DeclarationWords {
    /// Modifier keywords that make a declaration static.
    pub(crate) static_keywords: HashSet<String>,
    /// Node kinds of the lists of type parameters.
    pub(crate) type_parameter_lists: HashSet<String>,
}

impl DeclarationWords {
    fn of(manifest: &PackManifest) -> Self {
        Self {
            static_keywords: manifest.static_keywords.iter().cloned().collect(),
            type_parameter_lists: manifest.type_parameter_lists.iter().cloned().collect(),
        }
    }
}
