//! The design patterns found in the newest scan of a project (ADR 0152). The table of the page,
//! `codeskimr patterns` and the MCP tool `find_patterns` all read this answer, so they cannot
//! drift apart. The facts come from the symbols and references of the snapshot; the judging is
//! `codeskimr_domain::find_patterns` with the generated rules. Nothing is stored.

use std::collections::{BTreeSet, HashMap, HashSet};

use codeskimr_domain::{
    Confidence, FileId, LanguageId, MemberFacts, PATTERN_RULES, PatternPlace, PatternsFound,
    PlaceSort, Position, ProjectId, Reference, ReferenceKind, SourceFile, Symbol, SymbolId,
    SymbolKind, TypeFacts, find_patterns_sorted,
};
use serde::{Deserialize, Serialize};

use codeskimr_codes::ErrorCode;

use crate::compare::CompareSort;
use crate::consts::{DECLARED_FIELD_LANGUAGES, KEPT_PROPERTY_LANGUAGES, MEMBER_KINDS, TYPE_KINDS};
use crate::error::CodedError;
use crate::language_input::language_of;
use crate::pattern_structural::add_structural_bases;
use crate::ports::{PatternLanguages, ProjectRepository, StoredReferences};

/// One symbol in its role.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlaceOut {
    /// The id of the pattern.
    pub pattern: String,
    /// The part the symbol plays.
    pub role: String,
    /// The symbol.
    pub symbol: u64,
    /// Its qualified name.
    pub qualified_name: String,
    /// Its kind (`class`, `interface`, ...), as the explorer needs it to show the symbol.
    pub kind: String,
    /// The path of its file.
    pub path: String,
    /// `certain` or `probable`.
    pub certainty: String,
    /// Whether the rule of the pattern is not measured yet (ADR 0152).
    pub experimental: bool,
    /// The id of the symbol that the places of one find have in common.
    pub group: u64,
}

/// The patterns of a project.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct PatternsOut {
    /// Id of the snapshot, `None` before the first scan.
    pub snapshot: Option<u64>,
    /// The places, ordered by pattern and qualified name.
    pub places: Vec<PlaceOut>,
    /// Whether the answer was cut at the limit.
    pub truncated: bool,
    /// How many places the cut left out.
    pub left_out: u64,
    /// The languages of the project that the rules do not judge.
    pub not_judged: Vec<String>,
}

fn place_out(place: PatternPlace) -> PlaceOut {
    PlaceOut {
        pattern: place.pattern.to_owned(),
        role: place.role.label().to_owned(),
        symbol: place.symbol.get(),
        qualified_name: place.qualified_name,
        kind: place.kind.label().to_owned(),
        path: place.path,
        certainty: place.certainty.label().to_owned(),
        experimental: place.experimental,
        group: place.group.get(),
    }
}

/// What the facts are built from: the symbols by id, the files by id and the references that
/// count (the certain ones; a guessed relation would make a wrong place).
struct Source<'a> {
    symbols: HashMap<SymbolId, &'a Symbol>,
    files: HashMap<FileId, &'a SourceFile>,
    /// The languages the rules judge, from the packs (ADR 0185).
    judged_languages: &'a BTreeSet<String>,
    /// Where the names of the fields start, by the type that owns them, the file, the line and the
    /// column: the symbol of a Java or C# field starts at its name, so the type written right in
    /// front of it is assigned to the owning type, not to the field.
    field_names: HashSet<(SymbolId, FileId, Position)>,
}

/// The positions of the names of the fields of the types.
fn field_names(symbols: &[Symbol]) -> HashSet<(SymbolId, FileId, Position)> {
    symbols
        .iter()
        .filter(|found| found.kind == SymbolKind::Field)
        .filter_map(|found| {
            found
                .parent
                .map(|parent| (parent, found.file, found.span.start()))
        })
        .collect()
}

impl Source<'_> {
    /// The type that holds `symbol`, going up through methods and parameters.
    fn owner(&self, symbol: SymbolId) -> Option<SymbolId> {
        let mut current = *self.symbols.get(&symbol)?;
        loop {
            if TYPE_KINDS.contains(&current.kind) {
                return Some(current.id);
            }
            current = *self.symbols.get(&current.parent?)?;
        }
    }

    fn kind_of(&self, symbol: SymbolId) -> Option<SymbolKind> {
        self.symbols.get(&symbol).map(|found| found.kind)
    }

    /// Whether a type use at `symbol` is what an instance keeps: a field, a parameter of a
    /// constructor (a language without parameter symbols reports it at the constructor itself) or,
    /// in the languages of `KEPT_PROPERTY_LANGUAGES`, a property (C# writes `State Current { get; set; }`
    /// instead of a field).
    fn keeps(&self, symbol: SymbolId) -> bool {
        match self.kind_of(symbol) {
            Some(SymbolKind::Field | SymbolKind::Constructor) => true,
            Some(SymbolKind::Property) => self.in_language(symbol, &KEPT_PROPERTY_LANGUAGES),
            Some(SymbolKind::Parameter) => {
                self.symbols
                    .get(&symbol)
                    .and_then(|found| found.parent)
                    .and_then(|parent| self.kind_of(parent))
                    == Some(SymbolKind::Constructor)
            }
            _ => false,
        }
    }

    /// Whether the file of `symbol` is written in one of `languages`.
    fn in_language(&self, symbol: SymbolId, languages: &[&str]) -> bool {
        self.symbols
            .get(&symbol)
            .and_then(|found| self.files.get(&found.file))
            .is_some_and(|file| languages.contains(&file.language.as_str()))
    }

    /// Whether `symbol` is a method or function itself: a type use there is its return type.
    fn is_callable(&self, symbol: SymbolId) -> bool {
        matches!(
            self.kind_of(symbol),
            Some(SymbolKind::Method | SymbolKind::Function)
        )
    }

    /// Whether a type use is the type written right in front of the name of a field of the type it
    /// is assigned to (`Troll decorated;`, not `List<Troll> trolls;`, whose use ends before the `>`).
    /// Only in the languages of `DECLARED_FIELD_LANGUAGES`. The name must follow after exactly one
    /// character: a field with several spaces, a tab or a line break before its name, an array
    /// (`Troll[] x`), a nullable (`Troll? x`) or one of several declarators (`Troll a, b;`) is not
    /// recognised. That only misses places, it never invents one, because owner, file, line and
    /// column must all agree.
    fn in_field_declaration(&self, reference: &Reference) -> bool {
        let in_language = self
            .files
            .get(&reference.file)
            .is_some_and(|file| DECLARED_FIELD_LANGUAGES.contains(&file.language.as_str()));
        if !in_language {
            return false;
        }
        let end = reference.span.end();
        let name = Position {
            line: end.line,
            column: end.column + 1,
        };
        self.field_names
            .contains(&(reference.from, reference.file, name))
    }

    /// Whether a type use is the type of a field of that very type (`List<Letter> children` in
    /// `Letter`): written at a field, or, where the symbol of the field starts at its name, at the
    /// type itself. A method that takes or returns its own type is not one.
    fn is_own_field_type(&self, reference: &Reference) -> bool {
        let at_field = self.kind_of(reference.from) == Some(SymbolKind::Field);
        (at_field || reference.from == reference.to)
            && self.owner(reference.from) == Some(reference.to)
    }

    fn is_type(&self, symbol: SymbolId) -> bool {
        self.symbols
            .get(&symbol)
            .is_some_and(|found| TYPE_KINDS.contains(&found.kind))
    }

    fn judged(&self, found: &Symbol) -> bool {
        self.files
            .get(&found.file)
            .is_some_and(|file| self.judged_languages.contains(file.language.as_str()))
    }
}

fn member_facts(
    symbol: &Symbol,
    overrides: &HashMap<SymbolId, Vec<SymbolId>>,
    returns: &HashMap<SymbolId, Vec<SymbolId>>,
) -> MemberFacts {
    MemberFacts {
        id: symbol.id,
        name: symbol.name.as_str().to_owned(),
        kind: symbol.kind,
        is_static: symbol.is_static,
        visibility: symbol.visibility,
        overrides: overrides.get(&symbol.id).cloned().unwrap_or_default(),
        returns: returns.get(&symbol.id).cloned().unwrap_or_default(),
    }
}

/// The relations of the types: bases, the types their members use and the overridden members.
#[derive(Default)]
struct Relations {
    bases: HashMap<SymbolId, Vec<SymbolId>>,
    held: HashMap<SymbolId, Vec<SymbolId>>,
    kept: HashMap<SymbolId, Vec<SymbolId>>,
    declared: HashMap<SymbolId, Vec<SymbolId>>,
    /// The types that use themselves in a member.
    self_held: HashSet<SymbolId>,
    returns: HashMap<SymbolId, Vec<SymbolId>>,
    overrides: HashMap<SymbolId, Vec<SymbolId>>,
}

/// Records what a use of a type at a member means: held by its type, kept when it is a field or a
/// constructor parameter (declared when it stands in the declaration of a field whose symbol starts
/// at its name), returned when it is the return type of a method.
fn note_type_use(source: &Source<'_>, reference: &Reference, found: &mut Relations) {
    if source.is_own_field_type(reference) {
        found.self_held.insert(reference.to);
    }
    if let Some(owner) = source.owner(reference.from).filter(|o| *o != reference.to) {
        found.held.entry(owner).or_default().push(reference.to);
        if source.keeps(reference.from) {
            found.kept.entry(owner).or_default().push(reference.to);
        } else if source.in_field_declaration(reference) {
            found.declared.entry(owner).or_default().push(reference.to);
        }
    }
    if source.is_callable(reference.from) {
        found
            .returns
            .entry(reference.from)
            .or_default()
            .push(reference.to);
    }
}

fn relations(source: &Source<'_>, references: &[Reference]) -> Relations {
    let mut found = Relations::default();
    for reference in references
        .iter()
        .filter(|r| r.confidence == Confidence::Certain)
    {
        match reference.kind {
            ReferenceKind::Inherit | ReferenceKind::Implement if source.is_type(reference.to) => {
                found
                    .bases
                    .entry(reference.from)
                    .or_default()
                    .push(reference.to);
            }
            ReferenceKind::TypeUse if source.is_type(reference.to) => {
                note_type_use(source, reference, &mut found);
            }
            ReferenceKind::Override => {
                found
                    .overrides
                    .entry(reference.from)
                    .or_default()
                    .push(reference.to);
            }
            _ => {}
        }
    }
    found
}

/// The members of every type, by the id of the type.
fn members_of(symbols: &[Symbol], found: &Relations) -> HashMap<SymbolId, Vec<MemberFacts>> {
    let mut members: HashMap<SymbolId, Vec<MemberFacts>> = HashMap::new();
    for symbol in symbols.iter().filter(|s| MEMBER_KINDS.contains(&s.kind)) {
        if let Some(parent) = symbol.parent {
            members.entry(parent).or_default().push(member_facts(
                symbol,
                &found.overrides,
                &found.returns,
            ));
        }
    }
    members
}

/// The facts of one symbol as a type: its names, its file and the relations that `found` holds.
fn type_fact(
    symbol: &Symbol,
    source: &Source<'_>,
    found: &Relations,
    members: Vec<MemberFacts>,
) -> TypeFacts {
    let of = |relation: &HashMap<SymbolId, Vec<SymbolId>>| {
        relation.get(&symbol.id).cloned().unwrap_or_default()
    };
    TypeFacts {
        id: symbol.id,
        name: symbol.name.as_str().to_owned(),
        qualified_name: symbol.qualified_name.as_str().to_owned(),
        kind: symbol.kind,
        path: source
            .files
            .get(&symbol.file)
            .map(|file| file.path.as_str().to_owned())
            .unwrap_or_default(),
        is_static: symbol.is_static,
        bases: of(&found.bases),
        held: of(&found.held),
        kept: of(&found.kept),
        declared: of(&found.declared),
        holds_itself: found.self_held.contains(&symbol.id),
        members,
    }
}

/// The free functions that name a return type, as types of the kind function with the function
/// itself as their only member (ADR 0227): a `create_store` that returns a family is a factory.
fn function_facts(symbols: &[Symbol], source: &Source<'_>, found: &Relations) -> Vec<TypeFacts> {
    let free = |symbol: &Symbol| {
        symbol.parent.is_none_or(|parent| {
            matches!(
                source.kind_of(parent),
                Some(SymbolKind::Module | SymbolKind::Namespace)
            )
        })
    };
    symbols
        .iter()
        .filter(|s| s.kind == SymbolKind::Function && !s.is_test && source.judged(s) && free(s))
        .filter(|s| found.returns.contains_key(&s.id))
        .map(|symbol| {
            let member = member_facts(symbol, &found.overrides, &found.returns);
            type_fact(symbol, source, &Relations::default(), vec![member])
        })
        .collect()
}

/// The id of the language of the file of every symbol.
fn languages_of(symbols: &[Symbol], source: &Source<'_>) -> HashMap<SymbolId, String> {
    symbols
        .iter()
        .filter_map(|s| {
            Some((
                s.id,
                source.files.get(&s.file)?.language.as_str().to_owned(),
            ))
        })
        .collect()
}

/// The facts of the types of a snapshot that the rules judge.
fn type_facts(
    (symbols, files, references): (&[Symbol], &[SourceFile], &[Reference]),
    (judged, structural): (&BTreeSet<String>, &BTreeSet<String>),
) -> Vec<TypeFacts> {
    let source = Source {
        symbols: symbols.iter().map(|s| (s.id, s)).collect(),
        files: files.iter().map(|f| (f.id, f)).collect(),
        judged_languages: judged,
        field_names: field_names(symbols),
    };
    let found = relations(&source, references);
    let mut members = members_of(symbols, &found);
    let mut types: Vec<TypeFacts> = symbols
        .iter()
        .filter(|s| TYPE_KINDS.contains(&s.kind) && !s.is_test && source.judged(s))
        .map(|symbol| {
            let own = members.remove(&symbol.id).unwrap_or_default();
            type_fact(symbol, &source, &found, own)
        })
        .collect();
    types.extend(function_facts(symbols, &source, &found));
    let language_of = languages_of(symbols, &source);
    add_structural_bases(&mut types, &language_of, structural);
    types
}

/// The paths of the files of one language.
fn paths_of<'a>(files: &'a [SourceFile], language: &LanguageId) -> BTreeSet<&'a str> {
    files
        .iter()
        .filter(|file| file.language == *language)
        .map(|file| file.path.as_str())
        .collect()
}

/// The languages of the files that the rules do not judge, ordered by name.
fn not_judged(files: &[SourceFile], judged: &BTreeSet<String>) -> Vec<String> {
    files
        .iter()
        .map(|file| file.language.as_str())
        .filter(|language| !judged.contains(*language))
        .map(str::to_owned)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// What a caller names to sort the places before the cut (ADR 0205): the column and the direction,
/// and the ids of the patterns in the order of their names as the user reads them (the sort by the
/// column "pattern" follows it). Nothing named sorts by pattern and name.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct PlaceSortInput {
    /// The column and the direction.
    #[serde(default)]
    pub sort: Option<CompareSort>,
    /// The ids of the patterns in the order of their names.
    #[serde(default)]
    pub pattern_order: Vec<String>,
    /// Only places in files of this language (id of the language pack); all if left out.
    #[serde(default)]
    pub language: Option<String>,
}

impl PlaceSortInput {
    /// The sort that is named.
    ///
    /// # Errors
    /// `API-101` for a column that is not known.
    pub fn place_sort(&self) -> Result<Option<PlaceSort>, CodedError> {
        place_sort(self.sort.as_ref(), &self.pattern_order)
    }
}

/// The sort of the places a caller names in text: the column and the direction, and the ids of the
/// patterns in the order of their names as the caller reads them (ADR 0205).
///
/// # Errors
/// `API-101` for a column that is not known.
pub fn place_sort(
    sort: Option<&CompareSort>,
    patterns: &[String],
) -> Result<Option<PlaceSort>, CodedError> {
    sort.map(|sort| {
        sort.column
            .parse()
            .map(|column| PlaceSort {
                column,
                descending: sort.descending,
                patterns: patterns.to_vec(),
            })
            .map_err(|_| CodedError::new(ErrorCode::RequestInvalid))
    })
    .transpose()
}

/// The answer for the facts of one snapshot; also the entry point of the tests.
#[must_use]
pub fn patterns_of(
    facts: (&[Symbol], &[SourceFile], &[Reference]),
    languages: (&BTreeSet<String>, &BTreeSet<String>),
) -> PatternsOut {
    patterns_sorted_of(facts, languages, (None, None))
}

/// Like [`patterns_of`], with the places sorted before the cut at the limit (ADR 0205).
#[must_use]
pub fn patterns_sorted_of(
    (symbols, files, references): (&[Symbol], &[SourceFile], &[Reference]),
    (judged, structural): (&BTreeSet<String>, &BTreeSet<String>),
    (sort, language): (Option<&PlaceSort>, Option<&LanguageId>),
) -> PatternsOut {
    let mut types = type_facts((symbols, files, references), (judged, structural));
    if let Some(only) = language {
        let paths = paths_of(files, only);
        types.retain(|fact| paths.contains(fact.path.as_str()));
    }
    let PatternsFound { places, left_out } = find_patterns_sorted(&PATTERN_RULES, &types, sort);
    PatternsOut {
        snapshot: None,
        places: places.into_iter().map(place_out).collect(),
        truncated: left_out > 0,
        left_out: u64::try_from(left_out).unwrap_or(u64::MAX),
        not_judged: not_judged(files, judged),
    }
}

/// The patterns in the newest snapshot of a project; an empty answer before the first scan.
///
/// # Errors
/// `PRJ-201` for an unknown project, a coded failure of the `STO` group otherwise.
pub fn find_in_project(
    sources: (&dyn ProjectRepository, &dyn PatternLanguages),
    project: u64,
) -> Result<PatternsOut, CodedError> {
    find_in_project_sorted(sources, project, None)
}

/// Like [`find_in_project_sorted`], with the sort and the language as a caller names them.
///
/// # Errors
/// `API-101` for a sort column that is not known or an empty language, `PRJ-201` for an unknown
/// project, a coded failure of the `STO` group otherwise.
pub fn find_in_project_asked(
    sources: (&dyn ProjectRepository, &dyn PatternLanguages),
    project: u64,
    ask: &PlaceSortInput,
) -> Result<PatternsOut, CodedError> {
    let language = language_of(ask.language.as_deref())?;
    let sort = ask.place_sort()?;
    find_in_project_cut(sources, project, (sort.as_ref(), language.as_ref()))
}

/// Like [`find_in_project`], with the places sorted before the cut at the limit (ADR 0205).
///
/// # Errors
/// `PRJ-201` for an unknown project, a coded failure of the `STO` group otherwise.
pub fn find_in_project_sorted(
    (projects, languages): (&dyn ProjectRepository, &dyn PatternLanguages),
    project: u64,
    sort: Option<&PlaceSort>,
) -> Result<PatternsOut, CodedError> {
    find_in_project_cut((projects, languages), project, (sort, None))
}

fn find_in_project_cut(
    (projects, languages): (&dyn ProjectRepository, &dyn PatternLanguages),
    project: u64,
    cut: (Option<&PlaceSort>, Option<&LanguageId>),
) -> Result<PatternsOut, CodedError> {
    let id = ProjectId::new(project);
    projects.project(id)?;
    let state = projects.latest_state(id)?;
    let Some(snapshot) = state.snapshot else {
        return Ok(PatternsOut::default());
    };
    let references = projects.stored_references(snapshot, StoredReferences::All)?;
    let mut out = patterns_sorted_of(
        (&state.symbols, &state.files, &references),
        (&languages.judged(), &languages.structural()),
        cut,
    );
    out.snapshot = Some(snapshot.get());
    Ok(out)
}
