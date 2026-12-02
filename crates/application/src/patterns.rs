//! The design patterns found in the newest scan of a project (ADR 0152). The table of the page,
//! `codeskimr patterns` and the MCP tool `find_patterns` all read this answer, so they cannot
//! drift apart. The facts come from the symbols and references of the snapshot; the judging is
//! `codeskimr_domain::find_patterns` with the generated rules. Nothing is stored.

use std::collections::{BTreeSet, HashMap};

use codeskimr_domain::{
    Confidence, FileId, MemberFacts, PATTERN_RULES, PatternPlace, PatternsFound, ProjectId,
    Reference, ReferenceKind, SourceFile, Symbol, SymbolId, SymbolKind, TypeFacts, find_patterns,
};
use serde::Serialize;

use crate::consts::PATTERN_LANGUAGES;
use crate::error::CodedError;
use crate::ports::{ProjectRepository, StoredReferences};

/// The kinds of symbol that are types for the rules.
const TYPE_KINDS: [SymbolKind; 5] = [
    SymbolKind::Class,
    SymbolKind::Interface,
    SymbolKind::Trait,
    SymbolKind::Struct,
    SymbolKind::Record,
];

/// The kinds of symbol that are members of a type for the rules.
const MEMBER_KINDS: [SymbolKind; 5] = [
    SymbolKind::Method,
    SymbolKind::Constructor,
    SymbolKind::Property,
    SymbolKind::Field,
    SymbolKind::Function,
];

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

    fn is_type(&self, symbol: SymbolId) -> bool {
        self.symbols
            .get(&symbol)
            .is_some_and(|found| TYPE_KINDS.contains(&found.kind))
    }

    fn judged(&self, found: &Symbol) -> bool {
        self.files
            .get(&found.file)
            .is_some_and(|file| PATTERN_LANGUAGES.contains(&file.language.as_str()))
    }
}

fn member_facts(symbol: &Symbol, overrides: &HashMap<SymbolId, Vec<SymbolId>>) -> MemberFacts {
    MemberFacts {
        id: symbol.id,
        name: symbol.name.as_str().to_owned(),
        kind: symbol.kind,
        is_static: symbol.is_static,
        visibility: symbol.visibility,
        overrides: overrides.get(&symbol.id).cloned().unwrap_or_default(),
    }
}

/// The relations of the types: bases, the types their members use and the overridden members.
#[derive(Default)]
struct Relations {
    bases: HashMap<SymbolId, Vec<SymbolId>>,
    held: HashMap<SymbolId, Vec<SymbolId>>,
    overrides: HashMap<SymbolId, Vec<SymbolId>>,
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
                if let Some(owner) = source.owner(reference.from).filter(|o| *o != reference.to) {
                    found.held.entry(owner).or_default().push(reference.to);
                }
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

/// The facts of the types of a snapshot that the rules judge.
fn type_facts(
    symbols: &[Symbol],
    files: &[SourceFile],
    references: &[Reference],
) -> Vec<TypeFacts> {
    let source = Source {
        symbols: symbols.iter().map(|s| (s.id, s)).collect(),
        files: files.iter().map(|f| (f.id, f)).collect(),
    };
    let found = relations(&source, references);
    let mut members: HashMap<SymbolId, Vec<MemberFacts>> = HashMap::new();
    for symbol in symbols.iter().filter(|s| MEMBER_KINDS.contains(&s.kind)) {
        if let Some(parent) = symbol.parent {
            members
                .entry(parent)
                .or_default()
                .push(member_facts(symbol, &found.overrides));
        }
    }
    symbols
        .iter()
        .filter(|s| TYPE_KINDS.contains(&s.kind) && !s.is_test && source.judged(s))
        .map(|symbol| TypeFacts {
            id: symbol.id,
            name: symbol.name.as_str().to_owned(),
            qualified_name: symbol.qualified_name.as_str().to_owned(),
            kind: symbol.kind,
            path: source
                .files
                .get(&symbol.file)
                .map(|file| file.path.as_str().to_owned())
                .unwrap_or_default(),
            bases: found.bases.get(&symbol.id).cloned().unwrap_or_default(),
            held: found.held.get(&symbol.id).cloned().unwrap_or_default(),
            members: members.remove(&symbol.id).unwrap_or_default(),
        })
        .collect()
}

/// The languages of the files that the rules do not judge, ordered by name.
fn not_judged(files: &[SourceFile]) -> Vec<String> {
    files
        .iter()
        .map(|file| file.language.as_str())
        .filter(|language| !PATTERN_LANGUAGES.contains(language))
        .map(str::to_owned)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// The answer for the facts of one snapshot; also the entry point of the tests.
#[must_use]
pub fn patterns_of(
    symbols: &[Symbol],
    files: &[SourceFile],
    references: &[Reference],
) -> PatternsOut {
    let PatternsFound { places, left_out } =
        find_patterns(&PATTERN_RULES, &type_facts(symbols, files, references));
    PatternsOut {
        snapshot: None,
        places: places.into_iter().map(place_out).collect(),
        truncated: left_out > 0,
        left_out: u64::try_from(left_out).unwrap_or(u64::MAX),
        not_judged: not_judged(files),
    }
}

/// The patterns in the newest snapshot of a project; an empty answer before the first scan.
///
/// # Errors
/// `PRJ-201` for an unknown project, a coded failure of the `STO` group otherwise.
pub fn find_in_project(
    projects: &dyn ProjectRepository,
    project: u64,
) -> Result<PatternsOut, CodedError> {
    let id = ProjectId::new(project);
    projects.project(id)?;
    let state = projects.latest_state(id)?;
    let Some(snapshot) = state.snapshot else {
        return Ok(PatternsOut::default());
    };
    let references = projects.stored_references(snapshot, StoredReferences::All)?;
    let mut out = patterns_of(&state.symbols, &state.files, &references);
    out.snapshot = Some(snapshot.get());
    Ok(out)
}
