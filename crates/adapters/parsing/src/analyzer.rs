//! The `FileAnalyzer` adapter: parses one file and extracts symbols and occurrences.

use std::borrow::Cow;
use std::fs;
use std::ops::ControlFlow;
use std::path::Path;
use std::time::{Duration, Instant};

use codeskimr_application::config::Similarity;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    AnalyzeRequest, FileAnalyzer, FileFacts, SnippetFingerprinter, SymbolFingerprints,
    WorkspaceCrate,
};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    FileId, Fingerprints, FolderPath, LanguageId, LineKind, Loc, RelativePath, SourceFile,
    SyntaxProblem, TextEncoding, lines_of_code,
};
use tree_sitter::{ParseOptions, ParseState, Parser, Point, Tree};

use crate::allowed_literals::AllowedLiterals;
use crate::annotation_macro;
use crate::conditional_directives;
use crate::content_hash;
use crate::encoding::decode;
use crate::error::ParsingError;
use crate::exempt_calls::{ExemptCalls, Exemptions};
use crate::export_macro;
use crate::fingerprints::{self, FingerprintSettings};
use crate::function_export_macro;
use crate::function_type_annotation;
use crate::import_filter;
use crate::lines::classify;
use crate::macro_line;
use crate::manifest::{CFamilyStep, MemberLookup};
use crate::metrics;
use crate::metrics::Counted;
use crate::modules::{ModulePaths, ModuleResolver};
use crate::null_conditional;
use crate::pack::LanguagePack;
use crate::package::package_of;
use crate::packs::{LanguagePacks, PackSummary};
use crate::references;
use crate::symbols::{self, SymbolContext, SymbolTable};
use crate::syntax_problems::problems_of;
use crate::workspace;

/// Tree-sitter implementation of the analyze stage (ADR 0013). The syntax tree never leaves it.
pub struct TreeSitterAnalyzer {
    packs: LanguagePacks,
    parse_timeout: Duration,
    fingerprinting: Option<FingerprintSettings>,
    signature_limit: usize,
    exemptions: Exemptions,
    modules: ModuleResolver,
    excluded_folders: Vec<String>,
}

/// The package whose name starts the names inside the file of `request`, if the pack names
/// symbols after packages (ADR 0287).
fn naming_package<'a>(
    pack: &LanguagePack,
    request: &AnalyzeRequest<'a>,
) -> Option<&'a WorkspaceCrate> {
    if !pack.path_names.from_package {
        return None;
    }
    workspace::package_holding(request.packages, request.file.path.as_str())
}

impl TreeSitterAnalyzer {
    /// Creates an analyzer over the installed packs; a file that takes longer than `parse_timeout`
    /// to parse fails with `PRS-501`.
    #[must_use]
    pub fn new(packs: LanguagePacks, parse_timeout: Duration) -> Self {
        Self {
            packs,
            parse_timeout,
            fingerprinting: None,
            signature_limit: usize::MAX,
            exemptions: Exemptions::default(),
            modules: ModuleResolver::default(),
            excluded_folders: Vec::new(),
        }
    }

    /// Names the folders the search for configuration files of imports does not enter, as a scan
    /// does not (`scan.excluded_folders`); without it only hidden and package folders are skipped.
    #[must_use]
    pub fn with_excluded_folders(mut self, folders: &[String]) -> Self {
        self.excluded_folders = folders.to_vec();
        self
    }

    /// Names the calls whose first string argument is no literal (`conventions.exempt_calls`,
    /// ADR 0149). Only a language pack that marks first arguments (`@literal_first_arg`) uses it.
    #[must_use]
    pub fn with_exempt_calls(mut self, entries: &[String]) -> Self {
        self.exemptions.calls = ExemptCalls::new(entries);
        self
    }

    /// Names the numbers and texts that are no literals (`conventions.allowed_numbers` and
    /// `conventions.allowed_strings`, ADR 0246) besides the exceptions of the language packs.
    #[must_use]
    pub fn with_allowed_literals(mut self, numbers: &[String], strings: &[String]) -> Self {
        self.exemptions.literals = AllowedLiterals::new(numbers, strings);
        self
    }

    /// Limits the signature of a symbol to `chars` characters (`scan.max_signature_chars`); a
    /// longer one is cut and ends with a mark. Without it signatures keep their full length.
    #[must_use]
    pub fn with_signature_limit(mut self, chars: u32) -> Self {
        self.signature_limit = usize::try_from(chars).unwrap_or(usize::MAX);
        self
    }

    /// Follows at most `depth` configuration files of a chain of `extends` when it reads the aliases
    /// of imports (`scan.max_tsconfig_depth`, ADR 0146); a longer chain gives no aliases.
    #[must_use]
    pub fn with_extends_depth(mut self, depth: u32) -> Self {
        let depth = usize::try_from(depth).unwrap_or(usize::MAX);
        self.modules = ModuleResolver::default().with_extends_depth(depth);
        self
    }

    /// Turns on syntax fingerprints for callables, as configured in the `[similarity]` section.
    /// Without it `FileFacts::fingerprints` stays empty.
    ///
    /// # Errors
    /// A model error if the configured sizes are zero, which a resolved config never has.
    pub fn with_fingerprints(mut self, similarity: &Similarity) -> Result<Self, ParsingError> {
        self.fingerprinting = Some(FingerprintSettings {
            params: similarity.fingerprint_params()?,
            min_tokens: usize::try_from(similarity.min_tokens).unwrap_or(usize::MAX),
        });
        Ok(self)
    }

    /// The fingerprints of the callables; none while fingerprinting is off.
    fn fingerprints_of(
        &self,
        pack: &LanguagePack,
        root: tree_sitter::Node<'_>,
        table: &SymbolTable,
    ) -> Vec<SymbolFingerprints> {
        self.fingerprinting.map_or_else(Vec::new, |settings| {
            fingerprints::of_callables(pack, root, table, settings)
        })
    }

    /// The counts behind the metrics of the file's callables.
    fn counted(
        &self,
        pack: &LanguagePack,
        (root, original): (tree_sitter::Node<'_>, &str),
        table: &SymbolTable,
        lines: &[LineKind],
    ) -> Counted {
        let query = (pack.queries.metrics.as_ref(), &self.exemptions);
        metrics::counts_of(query, root, original, table, lines)
    }

    fn run(&self, request: &AnalyzeRequest<'_>) -> Result<FileFacts, ParsingError> {
        let pack = self.packs.get(&request.file.language)?;
        let (original, legacy_text) = read_text(request)?;
        let source = prepared(pack, &original);
        let tree = parse(pack, &source, self.parse_timeout)?;
        let root = tree.root_node();
        let package = package_of(pack, &request.file.path, request.starting_folder);
        let check_package = package_of(pack, &request.file.path, None);
        let ctx = SymbolContext {
            pack,
            source: &source,
            original: &original,
            file: request.ids.file(),
            path: &request.file.path,
            ids: request.ids,
            signature_limit: self.signature_limit,
            package: package.as_deref(),
            named_by: naming_package(pack, request),
            check_package: check_package.as_deref(),
            root: Path::new(request.root.as_str()),
            modules: &self.modules,
        };
        self.facts_of(&ctx, (root, request), legacy_text)
    }

    /// The facts of the parsed file: its symbols, references, counts, fingerprints and hashes.
    fn facts_of(
        &self,
        ctx: &SymbolContext<'_>,
        (root, request): (tree_sitter::Node<'_>, &AnalyzeRequest<'_>),
        legacy_text: bool,
    ) -> Result<FileFacts, ParsingError> {
        let (pack, original) = (ctx.pack, ctx.original);
        let table = symbols::extract(ctx, root)?;
        let pending = references::extract(ctx, root, &table)?;
        let lines = classify(root, &pack.comment_nodes);
        let counted = self.counted(pack, (root, original), &table, &lines);
        let fingerprints = self.fingerprints_of(pack, root, &table);
        let hashes = content_hash::of_symbols(pack, root, original, &table)?;
        Ok(FileFacts {
            file: stored_file(
                request,
                ctx.file,
                lines_of_code(lines),
                problems_of(root, original),
                legacy_text,
            ),
            check_names: table.check_names,
            symbols: table.symbols,
            pending,
            fingerprints,
            counts: counted.counts,
            literal_sites: counted.literal_sites,
            hashes,
        })
    }
}

/// The text of the file and whether it was read as Windows-1252 (ADR 0214).
fn read_text(request: &AnalyzeRequest<'_>) -> Result<(String, bool), ParsingError> {
    let location = Path::new(request.root.as_str()).join(request.file.path.as_str());
    let decoded = decode(&fs::read(location).map_err(ParsingError::FileUnreadable)?)?;
    Ok((decoded.text, decoded.encoding == TextEncoding::Windows1252))
}

/// The row of the analysed file as the snapshot stores it.
fn stored_file(
    request: &AnalyzeRequest<'_>,
    id: FileId,
    loc: Loc,
    syntax_problems: Vec<SyntaxProblem>,
    legacy_text: bool,
) -> SourceFile {
    SourceFile {
        id,
        snapshot: request.snapshot,
        path: request.file.path.clone(),
        language: request.file.language.clone(),
        content_hash: request.file.content_hash.clone(),
        loc,
        syntax_problems,
        legacy_text,
    }
}

impl FileAnalyzer for TreeSitterAnalyzer {
    fn analyze(&self, request: &AnalyzeRequest<'_>) -> Result<FileFacts, CodedError> {
        self.run(request).map_err(CodedError::caused_by)
    }

    fn naming_rules(&self) -> String {
        self.packs.naming_rules()
    }

    fn naming_packages(&self, root: &FolderPath) -> Vec<WorkspaceCrate> {
        self.packs
            .iter()
            .filter_map(PackSummary::workspace)
            .filter(|rules| rules.names_from_package)
            .flat_map(|rules| {
                workspace::packages_on_disk(rules, Path::new(root.as_str()), &self.excluded_folders)
            })
            .collect()
    }

    fn names_by_folder(&self) -> bool {
        self.packs.iter().any(PackSummary::namespace_from_folder)
    }

    fn resolves_imports_by_file(&self, language: &LanguageId) -> bool {
        self.packs
            .iter()
            .any(|pack| pack.id() == language && pack.resolves_imports_by_file())
    }

    fn files_naming_moved(
        &self,
        root: &Path,
        language: &LanguageId,
        moved: &[RelativePath],
        candidates: &[RelativePath],
    ) -> Vec<RelativePath> {
        let words = self
            .packs
            .iter()
            .find(|pack| pack.id() == language)
            .and_then(PackSummary::module_paths)
            .and_then(|rules| {
                let moved: Vec<String> =
                    moved.iter().map(|file| file.as_str().to_owned()).collect();
                self.modules
                    .import_needles(rules, root, &self.excluded_folders, &moved)
            });
        let Some(words) = words else {
            return candidates.to_vec();
        };
        candidates
            .iter()
            .filter(|file| import_filter::mentions(root, file.as_str(), &words))
            .cloned()
            .collect()
    }

    fn module_config_state(&self, root: &Path) -> String {
        let mut configs: Vec<&ModulePaths> = Vec::new();
        for rules in self.packs.iter().filter_map(PackSummary::module_paths) {
            if !rules.config.is_empty() && !configs.iter().any(|seen| seen.config == rules.config) {
                configs.push(rules);
            }
        }
        configs
            .into_iter()
            .map(|rules| {
                self.modules
                    .config_state(rules, root, &self.excluded_folders)
            })
            .collect()
    }

    fn module_config_problems(&self, root: &Path) -> Vec<RelativePath> {
        let mut seen: Vec<&str> = Vec::new();
        let mut problems = Vec::new();
        for rules in self.packs.iter().filter_map(PackSummary::module_paths) {
            if rules.config.is_empty() || seen.contains(&rules.config.as_str()) {
                continue;
            }
            seen.push(&rules.config);
            problems.extend(
                self.modules
                    .config_problems(rules, root, &self.excluded_folders)
                    .into_iter()
                    .filter_map(|path| RelativePath::new(&path).ok()),
            );
        }
        problems
    }

    fn pack_load_time(&self) -> Duration {
        self.packs.load_time()
    }

    fn is_test_file(&self, language: &LanguageId, path: &RelativePath) -> bool {
        self.packs
            .get(language)
            .is_ok_and(|pack| pack.is_test_file(path.as_str()))
    }

    fn names_are_global(&self, language: &LanguageId) -> bool {
        self.packs
            .iter()
            .any(|pack| pack.id() == language && pack.global_names())
    }

    fn members_by_reach(&self, language: &LanguageId) -> bool {
        self.packs
            .iter()
            .any(|pack| pack.id() == language && pack.member_lookup() == MemberLookup::Reach)
    }

    fn has_workspace_rules(&self, language: &LanguageId) -> bool {
        self.packs
            .iter()
            .any(|pack| pack.id() == language && pack.workspace().is_some())
    }

    fn language_family(&self, language: &LanguageId) -> String {
        self.packs.get(language).map_or_else(
            |_| language.as_str().to_owned(),
            |pack| pack.family().to_owned(),
        )
    }

    fn file_family(&self, language: &LanguageId, path: &RelativePath) -> String {
        self.packs.get(language).map_or_else(
            |_| language.as_str().to_owned(),
            |pack| pack.file_family(path.as_str()).to_owned(),
        )
    }

    fn workspace_crates(&self, root: &FolderPath, files: &[RelativePath]) -> Vec<WorkspaceCrate> {
        self.packs
            .iter()
            .filter_map(PackSummary::workspace)
            .flat_map(|rules| workspace::crates_of(rules, Path::new(root.as_str()), files))
            .collect()
    }
}

impl SnippetFingerprinter for TreeSitterAnalyzer {
    fn fingerprint(&self, language: &LanguageId, source: &str) -> Result<Fingerprints, CodedError> {
        let settings = self
            .fingerprinting
            .ok_or_else(|| CodedError::new(ErrorCode::UnexpectedInternalError))?;
        let pack = self.packs.get(language).map_err(CodedError::caused_by)?;
        let source = prepared(pack, source);
        let tree = parse(pack, &source, self.parse_timeout).map_err(CodedError::caused_by)?;
        Ok(fingerprints::of_source(pack, tree.root_node(), settings))
    }
}

/// The source as the grammar of the pack can parse it, in the same width (ADR 0094).
fn prepared<'s>(pack: &LanguagePack, source: &'s str) -> Cow<'s, str> {
    let mut text = Cow::Borrowed(source);
    if pack.blank.null_conditional_assignment {
        text = own(text, null_conditional::prepare);
    }
    if pack.blank.function_type_annotation {
        text = own(text, function_type_annotation::prepare);
    }
    for step in &pack.blank.c_family {
        text = own(text, c_family_step(*step));
    }
    text
}

/// The preparation that a step of the C family names.
fn c_family_step(step: CFamilyStep) -> fn(&str) -> Cow<'_, str> {
    match step {
        CFamilyStep::ExportMacro => export_macro::prepare,
        CFamilyStep::FunctionExportMacro => function_export_macro::prepare,
        CFamilyStep::MacroLine => macro_line::prepare,
        CFamilyStep::ConditionalDirectives => conditional_directives::prepare,
        CFamilyStep::AnnotationMacro => annotation_macro::prepare,
    }
}

/// `text` after `step`, which gives the text back unchanged if it has nothing to blank.
fn own(text: Cow<'_, str>, step: fn(&str) -> Cow<'_, str>) -> Cow<'_, str> {
    match step(&text) {
        Cow::Owned(changed) => Cow::Owned(changed),
        Cow::Borrowed(_) => text,
    }
}

fn parse(pack: &LanguagePack, source: &str, timeout: Duration) -> Result<Tree, ParsingError> {
    let mut parser = Parser::new();
    parser
        .set_language(&pack.language)
        .map_err(|error| ParsingError::invalid(pack.id().as_str(), error.to_string()))?;
    let started = Instant::now();
    let mut stop_when_late = |_: &ParseState| {
        if started.elapsed() > timeout {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    };
    let mut input = |offset: usize, _: Point| source.as_bytes().get(offset..).unwrap_or_default();
    let options = ParseOptions::new().progress_callback(&mut stop_when_late);
    parser
        .parse_with_options(&mut input, None, Some(options))
        .ok_or(ParsingError::Timeout)
}
