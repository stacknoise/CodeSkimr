//! The dependencies between namespaces: every reference between two symbols that sit in different
//! namespaces counts for the pair of their namespaces (blueprint 15, screen 3, level
//! "namespaces"). A symbol sits in the nearest enclosing namespace or module, found by its
//! qualified name; a symbol outside every namespace belongs to the module `(root)` (ADR 0201).

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::consts::{
    FOUND_NAME, MODULE_NAME_SEPARATOR, NAME_SEPARATOR, ROOT_FILE_SEGMENTS, ROOT_MODULE_NAME,
    SOURCE_FOLDER_SEGMENT,
};
use crate::qualified_name::QualifiedName;
use crate::symbol::{SymbolId, SymbolKind};

/// One namespace of the map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamespaceNode {
    /// Qualified name of the namespace.
    pub name: QualifiedName,
    /// Number of types that sit directly in it.
    pub types: u32,
    /// Number of files that hold those types or free symbols (functions, constants); 0 for a graph built without the files of the
    /// symbols. A file that holds types of two namespaces counts in both.
    pub files: u32,
}

impl NamespaceNode {
    /// A namespace with the given counts of types and files.
    #[must_use]
    pub const fn counted(name: QualifiedName, types: u32, files: u32) -> Self {
        Self { name, types, files }
    }
}

/// The references from one namespace to another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamespaceEdge {
    /// Position of the depending namespace in [`NamespaceGraph::namespaces`].
    pub from: usize,
    /// Position of the namespace it depends on.
    pub to: usize,
    /// Number of references behind the edge.
    pub count: u32,
}

/// The namespaces of a snapshot and the dependencies between them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NamespaceGraph {
    /// All namespaces, ordered by name.
    pub namespaces: Vec<NamespaceNode>,
    /// The dependencies, ordered by their ends.
    pub edges: Vec<NamespaceEdge>,
}

/// The segments of a namespace name, split at every `.` and `::` (`App.Views::Board` gives `App`,
/// `Views`, `Board`).
#[must_use]
pub fn name_parts(name: &str) -> Vec<&str> {
    name.split(NAME_SEPARATOR)
        .flat_map(|part| part.split(MODULE_NAME_SEPARATOR))
        .collect()
}

/// The first `depth` segments of `name`; the whole name if it has no more segments or if `depth`
/// is zero. This is the name of the module that [`NamespaceGraph::collapsed`] merges `name` into.
#[must_use]
pub fn leading_segments(name: &str, depth: usize) -> &str {
    let mut cuts: Vec<usize> = name
        .match_indices(NAME_SEPARATOR)
        .chain(name.match_indices(MODULE_NAME_SEPARATOR))
        .map(|(position, _)| position)
        .collect();
    cuts.sort_unstable();
    depth
        .checked_sub(1)
        .and_then(|last| cuts.get(last))
        .and_then(|&cut| name.get(..cut))
        .unwrap_or(name)
}

impl NamespaceGraph {
    /// The qualified name of the namespace at `at`; empty for a position outside the graph.
    #[must_use]
    pub fn name_at(&self, at: usize) -> String {
        self.namespaces
            .get(at)
            .map(|node| node.name.to_string())
            .unwrap_or_default()
    }

    /// The graph with every namespace merged into its first `depth` segments (`App.Views.Board`
    /// and `App.Views.Menu` become `App.Views` at depth 2): the types add up, the references
    /// between namespaces that merge into one disappear and the others add up. A depth of zero
    /// leaves the graph as it is.
    #[must_use]
    pub fn collapsed(&self, depth: usize) -> Self {
        if depth == 0 {
            return self.clone();
        }
        let mut merged: BTreeMap<&str, (&QualifiedName, u32, u32)> = BTreeMap::new();
        for node in &self.namespaces {
            let key = leading_segments(node.name.as_str(), depth);
            let entry = merged.entry(key).or_insert((&node.name, 0, 0));
            entry.1 += node.types;
            entry.2 += node.files;
        }
        let position: HashMap<&str, usize> = merged
            .keys()
            .enumerate()
            .map(|(index, name)| (*name, index))
            .collect();
        let target = |index: usize| {
            let node = self.namespaces.get(index)?;
            position
                .get(leading_segments(node.name.as_str(), depth))
                .copied()
        };
        let counts = self.merged_edges(&target);
        Self {
            namespaces: merged
                .into_iter()
                .map(|(key, (original, types, files))| NamespaceNode {
                    name: QualifiedName::new(key).unwrap_or_else(|_| original.clone()),
                    types,
                    files,
                })
                .collect(),
            edges: counts
                .into_iter()
                .map(|((from, to), count)| NamespaceEdge { from, to, count })
                .collect(),
        }
    }

    /// The counts of the edges between the merged namespaces; `target` tells the new position of
    /// an old one, and an edge inside one merged namespace is dropped.
    fn merged_edges(
        &self,
        target: &impl Fn(usize) -> Option<usize>,
    ) -> BTreeMap<(usize, usize), u32> {
        let mut counts = BTreeMap::new();
        for edge in &self.edges {
            if let (Some(from), Some(to)) = (target(edge.from), target(edge.to))
                && from != to
            {
                *counts.entry((from, to)).or_default() += edge.count;
            }
        }
        counts
    }
}

/// Finds the namespace of a symbol in a [`NamespaceGraph`] by its qualified name, the way the graph
/// assigned the symbols to namespaces.
#[derive(Debug, Clone)]
pub struct NamespaceOwners<'a> {
    known: HashMap<&'a str, usize>,
    root: Option<usize>,
}

impl NamespaceOwners<'_> {
    /// Position (in [`NamespaceGraph::namespaces`]) of the nearest enclosing namespace of the
    /// symbol `name`; the module `(root)` if it sits in none, `None` if the graph has no such
    /// module.
    #[must_use]
    pub fn owner_of(&self, name: &str) -> Option<usize> {
        enclosing(&self.known, name)
            .and_then(|key| self.known.get(key).copied())
            .or(self.root)
    }

    /// Whether the symbol `name` sits in the module `(root)`: the graph has that module, the name
    /// is no namespace of the graph itself and no namespace of the graph encloses it (ADR 0201,
    /// point 3). The name alone does not tell: it takes the namespaces of the snapshot.
    #[must_use]
    pub fn is_root(&self, name: &str) -> bool {
        self.root.is_some()
            && !self.known.contains_key(name)
            && !has_enclosing(name, |prefix| self.known.contains_key(prefix))
    }
}

impl NamespaceGraph {
    /// The lookup from a qualified name to the namespace that holds it.
    #[must_use]
    pub fn owners(&self) -> NamespaceOwners<'_> {
        let known: HashMap<&str, usize> = self
            .namespaces
            .iter()
            .enumerate()
            .map(|(at, node)| (node.name.as_str(), at))
            .collect();
        let root = known.get(ROOT_MODULE_NAME).copied();
        NamespaceOwners { known, root }
    }
}

/// Whether a proper prefix of `name`, up to a separator, satisfies `has`; a module that keeps the
/// source folder in its name counts for the shortened prefix (ADR 0282).
fn has_enclosing(name: &str, has: impl Fn(&str) -> bool) -> bool {
    enclosing_by(name, &|prefix| has(prefix).then_some(FOUND_NAME)).is_some()
}

/// Tells the symbols of the module `(root)` from the others by name, without borrowing the graph
/// (ADR 0201): it owns the names of the namespaces. Layers that list `(root)` use it for display.
#[derive(Debug, Clone, Default)]
pub struct RootLookup {
    names: std::collections::HashSet<String>,
    has_root: bool,
}

impl RootLookup {
    /// Whether the symbol `name` sits in the module `(root)`, as [`NamespaceOwners::is_root`].
    #[must_use]
    pub fn is_root(&self, name: &str) -> bool {
        self.has_root
            && !self.names.contains(name)
            && !has_enclosing(name, |prefix| self.names.contains(prefix))
    }
}

impl NamespaceGraph {
    /// The lookup of the root symbols of this graph.
    #[must_use]
    pub fn root_lookup(&self) -> RootLookup {
        RootLookup {
            names: self
                .namespaces
                .iter()
                .map(|node| node.name.to_string())
                .collect(),
            has_root: self
                .namespaces
                .iter()
                .any(|node| node.name.as_str() == ROOT_MODULE_NAME),
        }
    }
}

/// The longest name that is a proper prefix of `name` up to a separator and is in `known`; if
/// there is none, the longest one that is in `known` once the source folder is put back (ADR 0282).
pub(crate) fn enclosing<'a, V>(known: &HashMap<&'a str, V>, name: &str) -> Option<&'a str> {
    enclosing_by(name, &|prefix| {
        known.get_key_value(prefix).map(|(key, _)| *key)
    })
}

/// [`enclosing`] with its own lookup: `found` returns the known name that a candidate stands for.
fn enclosing_by<'a>(name: &str, found: &dyn Fn(&str) -> Option<&'a str>) -> Option<&'a str> {
    let mut cuts: Vec<usize> = name
        .match_indices(NAME_SEPARATOR)
        .chain(name.match_indices(MODULE_NAME_SEPARATOR))
        .map(|(position, _)| position)
        .collect();
    cuts.sort_unstable();
    let prefixes: Vec<&str> = cuts
        .iter()
        .rev()
        .filter_map(|&cut| name.get(..cut))
        .collect();
    prefixes
        .iter()
        .find_map(|prefix| found(prefix))
        .or_else(|| {
            prefixes
                .iter()
                .find_map(|prefix| with_source_folder(prefix, found))
        })
}

/// The known name that `prefix` is the shortened form of: the module of a Rust file keeps the
/// `src` folder in its name, while the symbols in the file do not, and a root file (`lib`, `main`,
/// `mod`) stands for its folder (ADR 0052, ADR 0282).
fn with_source_folder<'a>(
    prefix: &str,
    found: &dyn Fn(&str) -> Option<&'a str>,
) -> Option<&'a str> {
    let mut places: Vec<usize> = prefix
        .match_indices(MODULE_NAME_SEPARATOR)
        .map(|(position, _)| position)
        .collect();
    places.sort_unstable();
    places.push(prefix.len());
    let bases = std::iter::once(prefix.to_owned()).chain(places.iter().map(|&at| {
        let (head, tail) = prefix.split_at(at);
        format!("{head}{MODULE_NAME_SEPARATOR}{SOURCE_FOLDER_SEGMENT}{tail}")
    }));
    bases.into_iter().find_map(|base| {
        let roots = ROOT_FILE_SEGMENTS
            .iter()
            .map(|root| format!("{base}{MODULE_NAME_SEPARATOR}{root}"));
        let named = (base != prefix).then_some(base.clone());
        named.into_iter().chain(roots).find_map(|name| found(&name))
    })
}

type Known<'a> = HashMap<&'a str, &'a QualifiedName>;
type Types<'a> = BTreeMap<&'a str, (u32, HashSet<u64>)>;
/// The file of every symbol that is known to have one.
pub type FileOf = HashMap<SymbolId, u64>;
type Owners<'a> = HashMap<SymbolId, &'a str>;

/// Whether a symbol stands on its own in a namespace, as a type does: a free function, a constant
/// or a type alias. A module that holds only such symbols (Python) still has files.
const fn is_free_symbol(kind: SymbolKind) -> bool {
    matches!(
        kind,
        SymbolKind::Function | SymbolKind::Constant | SymbolKind::TypeAlias
    )
}

/// The source files that hold symbols of one namespace of a snapshot, by path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamespaceFiles {
    /// The qualified name of the namespace.
    pub name: String,
    /// The paths of the files, sorted.
    pub paths: Vec<String>,
}

/// The namespace of every symbol that has one, and the number of types of every namespace.
fn assign<'a>(
    symbols: &[(SymbolId, SymbolKind, &'a QualifiedName)],
    known: &Known<'a>,
    files: &FileOf,
) -> (Types<'a>, Owners<'a>) {
    let mut types: Types<'a> = known
        .keys()
        .map(|name| (*name, (0, HashSet::new())))
        .collect();
    let mut owner = Owners::new();
    for (id, kind, name) in symbols {
        let found = match enclosing(known, name.as_str()) {
            Some(found) => Some(found),
            None if matches!(kind, SymbolKind::Namespace | SymbolKind::Module) => None,
            None => Some(ROOT_MODULE_NAME),
        };
        if let Some(found) = found {
            owner.insert(*id, found);
            if kind.is_type() {
                types.entry(found).or_default().0 += 1;
            }
            if (kind.is_type() || is_free_symbol(*kind))
                && let Some(file) = files.get(id)
            {
                types.entry(found).or_default().1.insert(*file);
            }
        }
    }
    (types, owner)
}

/// Counts the references between different namespaces, by the positions of the two ends.
fn count_pairs(
    owner: &Owners<'_>,
    position: &HashMap<&str, usize>,
    references: impl IntoIterator<Item = (SymbolId, SymbolId)>,
) -> BTreeMap<(usize, usize), u32> {
    let mut counts = BTreeMap::new();
    for (from, to) in references {
        let ends = (owner.get(&from), owner.get(&to));
        if let (Some(a), Some(b)) = ends
            && a != b
            && let (Some(&a), Some(&b)) = (position.get(a), position.get(b))
        {
            *counts.entry((a, b)).or_default() += 1;
        }
    }
    counts
}

/// Builds the graph from the symbols (id, kind, qualified name) and the references (from, to). A
/// namespace that holds no type and has no dependency, such as the wrapper that a language pack
/// puts around a file, is left out.
#[must_use]
pub fn namespace_graph<'a>(
    symbols: impl IntoIterator<Item = (SymbolId, SymbolKind, &'a QualifiedName)>,
    references: impl IntoIterator<Item = (SymbolId, SymbolId)>,
) -> NamespaceGraph {
    namespace_graph_with_files(symbols, &FileOf::new(), references)
}

/// Like [`namespace_graph`], and the namespaces also count the files that hold their types, by
/// the file of every symbol in `files`.
#[must_use]
pub fn namespace_graph_with_files<'a>(
    symbols: impl IntoIterator<Item = (SymbolId, SymbolKind, &'a QualifiedName)>,
    files: &FileOf,
    references: impl IntoIterator<Item = (SymbolId, SymbolId)>,
) -> NamespaceGraph {
    let symbols: Vec<_> = symbols.into_iter().collect();
    let root = QualifiedName::new(ROOT_MODULE_NAME).ok();
    let mut known: Known<'_> = symbols
        .iter()
        .filter(|(_, kind, _)| matches!(kind, SymbolKind::Namespace | SymbolKind::Module))
        .map(|(_, _, name)| (name.as_str(), *name))
        .collect();
    if let Some(root) = &root {
        known.insert(ROOT_MODULE_NAME, root);
    }
    let (types, owner) = assign(&symbols, &known, files);
    let position: HashMap<&str, usize> = types
        .keys()
        .enumerate()
        .map(|(index, name)| (*name, index))
        .collect();
    let counts = count_pairs(&owner, &position, references);
    keep_used(&types, &known, counts)
}

/// Drops the namespaces without types and without edges and renumbers the edges to the rest.
fn keep_used(
    types: &Types<'_>,
    known: &Known<'_>,
    counts: BTreeMap<(usize, usize), u32>,
) -> NamespaceGraph {
    let linked: HashSet<usize> = counts.keys().flat_map(|(a, b)| [*a, *b]).collect();
    let mut kept = Vec::new();
    let mut moved: HashMap<usize, usize> = HashMap::new();
    for (index, (name, (count, files))) in types.iter().enumerate() {
        if let Some(qualified) = known.get(name)
            && (*count > 0 || linked.contains(&index))
        {
            moved.insert(index, kept.len());
            kept.push(NamespaceNode {
                name: (*qualified).clone(),
                types: *count,
                files: u32::try_from(files.len()).unwrap_or(u32::MAX),
            });
        }
    }
    let edges = counts
        .into_iter()
        .filter_map(|((from, to), count)| {
            Some(NamespaceEdge {
                from: *moved.get(&from)?,
                to: *moved.get(&to)?,
                count,
            })
        })
        .collect();
    NamespaceGraph {
        namespaces: kept,
        edges,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(text: &str) -> QualifiedName {
        QualifiedName::new(text).unwrap()
    }

    fn graph_of(
        names: &[(u64, SymbolKind, &str)],
        calls: impl IntoIterator<Item = (SymbolId, SymbolId)>,
    ) -> NamespaceGraph {
        let qualified: Vec<_> = names.iter().map(|(_, _, text)| name(text)).collect();
        let symbols = names
            .iter()
            .zip(&qualified)
            .map(|((id, kind, _), qualified)| (SymbolId::new(*id), *kind, qualified));
        namespace_graph(symbols, calls)
    }

    /// The graph holds exactly these namespaces and one edge: the second to the first, twice.
    fn assert_one_edge(graph: &NamespaceGraph, nodes: &[(&str, u32)]) {
        let found: Vec<_> = graph
            .namespaces
            .iter()
            .map(|node| (node.name.as_str(), node.types))
            .collect();
        assert_eq!(found, nodes);
        assert_eq!(
            graph.edges,
            [NamespaceEdge {
                from: 1,
                to: 0,
                count: 2
            }]
        );
    }

    #[test]
    fn references_between_namespaces_are_counted_and_types_are_assigned() {
        let names = [
            (1, SymbolKind::Namespace, "App.Views"),
            (2, SymbolKind::Namespace, "App.Domain"),
            (3, SymbolKind::Class, "App.Views.Board"),
            (4, SymbolKind::Method, "App.Views.Board.Draw"),
            (5, SymbolKind::Class, "App.Domain.Piece"),
            (6, SymbolKind::Class, "Outside.Thing"),
        ];
        let calls = [(4, 5), (4, 5), (3, 4), (6, 5)]
            .map(|(from, to)| (SymbolId::new(from), SymbolId::new(to)));
        let graph = graph_of(&names[..5], calls.iter().copied().take(3));
        assert_one_edge(&graph, &[("App.Domain", 1), ("App.Views", 1)]);
    }

    const ROOT_NAMES: [(u64, SymbolKind, &str); 4] = [
        (1, SymbolKind::Namespace, "App.Domain"),
        (2, SymbolKind::Class, "App.Domain.Piece"),
        (3, SymbolKind::Class, "Outside"),
        (4, SymbolKind::Method, "Outside.Run"),
    ];

    #[test]
    fn a_symbol_without_an_enclosing_namespace_is_of_the_root() {
        let graph = graph_of(&ROOT_NAMES, []);
        let owners = graph.owners();
        assert!(owners.is_root("Outside"));
        assert!(owners.is_root("Outside.Run"));
        assert!(!owners.is_root("App.Domain.Piece"));
        assert!(!owners.is_root("App.Domain"));
    }

    #[test]
    fn the_lookup_by_name_answers_like_the_lookup_of_the_graph() {
        let graph = graph_of(&ROOT_NAMES, []);
        let lookup = graph.root_lookup();
        let owners = graph.owners();
        for (_, _, name) in ROOT_NAMES {
            assert_eq!(lookup.is_root(name), owners.is_root(name), "{name}");
        }
        assert!(!RootLookup::default().is_root("Outside"));
    }

    #[test]
    fn nothing_is_of_the_root_if_the_graph_has_no_such_module() {
        let names = [
            (1, SymbolKind::Namespace, "App"),
            (2, SymbolKind::Class, "App.Piece"),
        ];
        let graph = graph_of(&names, []);
        assert!(!graph.owners().is_root("Elsewhere"));
    }

    #[test]
    fn symbols_outside_every_namespace_form_the_root_module() {
        let names = ROOT_NAMES;
        let calls =
            [(4, 2), (4, 2), (2, 3)].map(|(from, to)| (SymbolId::new(from), SymbolId::new(to)));
        let graph = graph_of(&names, calls);
        let found: Vec<_> = graph
            .namespaces
            .iter()
            .map(|node| (node.name.as_str(), node.types))
            .collect();
        assert_eq!(found, [("(root)", 1), ("App.Domain", 1)]);
        let edges: Vec<_> = graph
            .edges
            .iter()
            .map(|e| (e.from, e.to, e.count))
            .collect();
        assert_eq!(edges, [(0, 1, 2), (1, 0, 1)]);
        let owners = graph.owners();
        assert_eq!(owners.owner_of("Outside.Run"), Some(0));
        assert_eq!(owners.owner_of("App.Domain.Piece"), Some(1));
    }

    /// The graph of the given symbols (id, kind, name), their files (id, file) and references.
    fn graph_with_files(
        names: &[(u64, SymbolKind, &str)],
        files: &[(u64, u64)],
        references: &[(u64, u64)],
    ) -> NamespaceGraph {
        let qualified: Vec<_> = names
            .iter()
            .map(|(id, kind, name)| {
                (
                    SymbolId::new(*id),
                    *kind,
                    QualifiedName::new(*name).unwrap(),
                )
            })
            .collect();
        let files: FileOf = files
            .iter()
            .map(|(id, file)| (SymbolId::new(*id), *file))
            .collect();
        namespace_graph_with_files(
            qualified.iter().map(|(id, kind, name)| (*id, *kind, name)),
            &files,
            references
                .iter()
                .map(|(from, to)| (SymbolId::new(*from), SymbolId::new(*to))),
        )
    }

    #[test]
    fn the_symbols_of_a_rust_file_belong_to_its_module_that_keeps_src() {
        let graph = graph_of(
            &[
                (
                    1,
                    SymbolKind::Module,
                    "crates::adapters::parsing::src::test_code_tests",
                ),
                (
                    2,
                    SymbolKind::Function,
                    "crates::adapters::parsing::test_code_tests::marked",
                ),
                (
                    3,
                    SymbolKind::Function,
                    "crates::adapters::other::unrelated",
                ),
            ],
            [(SymbolId::new(2), SymbolId::new(3))],
        );
        let found: Vec<_> = graph
            .namespaces
            .iter()
            .map(|n| (n.name.as_str(), n.types))
            .collect();
        assert_eq!(
            found,
            [
                ("(root)", 0),
                ("crates::adapters::parsing::src::test_code_tests", 0)
            ]
        );
        let owners = graph.owners();
        let marked = "crates::adapters::parsing::test_code_tests::marked";
        assert_eq!(owners.owner_of(marked), Some(1));
        assert!(!owners.is_root(marked));
        assert!(!graph.root_lookup().is_root(marked));
        assert!(owners.is_root("crates::adapters::other::unrelated"));
    }

    /// The references (caller id, callee id) as the graph takes them.
    fn calls(pairs: &[(u64, u64)]) -> Vec<(SymbolId, SymbolId)> {
        (pairs.iter())
            .map(|(from, to)| (SymbolId::new(*from), SymbolId::new(*to)))
            .collect()
    }

    /// The name of the namespace that the graph gives the symbol `symbol`.
    fn owner_name<'g>(graph: &'g NamespaceGraph, symbol: &str) -> Option<&'g str> {
        let at = graph.owners().owner_of(symbol)?;
        graph.namespaces.get(at).map(|node| node.name.as_str())
    }

    #[test]
    fn the_symbols_of_a_root_file_belong_to_the_module_of_the_file() {
        let graph = graph_of(
            &[
                (1, SymbolKind::Module, "crates::x::src::lib"),
                (2, SymbolKind::Module, "crates::x::tests::common::mod"),
                (3, SymbolKind::Function, "crates::x::run"),
                (4, SymbolKind::Function, "crates::x::tests::common::build"),
                (5, SymbolKind::Function, "crates::y::other"),
            ],
            calls(&[(3, 5), (4, 5)]),
        );
        assert_eq!(
            owner_name(&graph, "crates::x::run"),
            Some("crates::x::src::lib")
        );
        assert_eq!(
            owner_name(&graph, "crates::x::tests::common::build"),
            Some("crates::x::tests::common::mod")
        );
        assert!(graph.owners().is_root("crates::y::other"));
    }

    #[test]
    fn a_real_namespace_wins_over_the_shortened_form_of_a_module() {
        let graph = graph_of(
            &[
                (1, SymbolKind::Module, "crates::x::src::main"),
                (2, SymbolKind::Namespace, "crates::x::inner"),
                (3, SymbolKind::Module, "crates::x::src::inner"),
                (4, SymbolKind::Function, "crates::x::inner::f"),
                (5, SymbolKind::Function, "crates::x::start"),
                (6, SymbolKind::Function, "crates::y::other"),
            ],
            calls(&[(4, 6), (5, 6)]),
        );
        assert_eq!(
            owner_name(&graph, "crates::x::inner::f"),
            Some("crates::x::inner")
        );
        assert_eq!(
            owner_name(&graph, "crates::x::start"),
            Some("crates::x::src::main")
        );
    }

    #[test]
    fn a_namespace_counts_the_files_that_hold_its_types() {
        let graph = graph_with_files(
            &[
                (1, SymbolKind::Namespace, "App.Views"),
                (2, SymbolKind::Class, "App.Views.Board"),
                (3, SymbolKind::Class, "App.Views.Menu"),
                (4, SymbolKind::Class, "App.Views.Tile"),
                (5, SymbolKind::Method, "App.Views.Tile.Draw"),
            ],
            &[(2, 10), (3, 10), (4, 11), (5, 12)],
            &[],
        );
        assert_eq!(graph.namespaces.len(), 1);
        assert_eq!(graph.namespaces[0].types, 3);
        assert_eq!(graph.namespaces[0].files, 2);
    }

    #[test]
    fn a_namespace_of_free_functions_has_files_too() {
        let graph = graph_with_files(
            &[
                (1, SymbolKind::Namespace, "app.feasibility"),
                (2, SymbolKind::Function, "app.feasibility.check"),
                (3, SymbolKind::Constant, "app.feasibility.LIMIT"),
                (4, SymbolKind::Function, "app.feasibility.plan"),
                (5, SymbolKind::Namespace, "app.caller"),
                (6, SymbolKind::Class, "app.caller.Run"),
            ],
            &[(2, 7), (3, 7), (4, 8), (6, 9)],
            &[(6, 2)],
        );
        let node = graph
            .namespaces
            .iter()
            .find(|node| node.name.as_str() == "app.feasibility")
            .unwrap();
        assert_eq!(node.types, 0);
        assert_eq!(node.files, 2);
    }

    #[test]
    fn abap_packages_are_the_nodes_and_their_objects_count_as_types() {
        let names = [
            (1, SymbolKind::Module, "zorders.zdata"),
            (2, SymbolKind::Module, "zreports"),
            (3, SymbolKind::Class, "zorders.zdata::zcl_cart"),
            (4, SymbolKind::Method, "zorders.zdata::zcl_cart=>total"),
            (5, SymbolKind::Class, "zreports::zcl_report"),
            (6, SymbolKind::Method, "zreports::zcl_report=>run"),
        ];
        let calls = [(6, 4), (6, 4)].map(|(from, to)| (SymbolId::new(from), SymbolId::new(to)));
        let graph = graph_of(&names, calls);
        assert_one_edge(&graph, &[("zorders.zdata", 1), ("zreports", 1)]);
    }

    #[test]
    fn module_paths_use_the_double_colon_and_empty_namespaces_are_left_out() {
        let names = [
            (1, SymbolKind::Module, "crate::store"),
            (2, SymbolKind::Struct, "crate::store::Store"),
            (3, SymbolKind::Module, "crate::empty"),
        ];
        let graph = graph_of(&names, []);
        let found: Vec<_> = graph
            .namespaces
            .iter()
            .map(|node| node.name.as_str())
            .collect();
        assert_eq!(found, ["crate::store"]);
    }

    fn collapsible() -> NamespaceGraph {
        let names = [
            (1, SymbolKind::Namespace, "App.Views"),
            (2, SymbolKind::Namespace, "App.Views.Menus"),
            (3, SymbolKind::Namespace, "App.Domain"),
            (4, SymbolKind::Class, "App.Views.Board"),
            (5, SymbolKind::Class, "App.Views.Menus.Menu"),
            (6, SymbolKind::Class, "App.Domain.Piece"),
        ];
        let calls =
            [(4, 5), (4, 6), (5, 6)].map(|(from, to)| (SymbolId::new(from), SymbolId::new(to)));
        graph_of(&names, calls)
    }

    #[test]
    fn a_depth_merges_the_namespaces_below_it_and_adds_up_their_references() {
        let top = collapsible().collapsed(1);
        let found: Vec<_> = top
            .namespaces
            .iter()
            .map(|n| (n.name.as_str(), n.types))
            .collect();
        assert_eq!(found, [("App", 3)]);
        assert!(
            top.edges.is_empty(),
            "references inside one box are not drawn"
        );
        let two = collapsible().collapsed(2);
        let found: Vec<_> = two
            .namespaces
            .iter()
            .map(|n| (n.name.as_str(), n.types))
            .collect();
        assert_eq!(found, [("App.Domain", 1), ("App.Views", 2)]);
        assert_eq!(
            two.edges,
            [NamespaceEdge {
                from: 1,
                to: 0,
                count: 2
            }]
        );
    }

    #[test]
    fn a_depth_of_zero_or_beyond_the_names_changes_nothing() {
        let graph = collapsible();
        assert_eq!(graph.collapsed(0), graph);
        assert_eq!(graph.collapsed(9), graph);
        let modules = [
            (1, SymbolKind::Module, "crate::store::cache"),
            (2, SymbolKind::Struct, "crate::store::cache::C"),
        ];
        let nested = graph_of(&modules, []);
        assert_eq!(
            nested.collapsed(2).namespaces[0].name.as_str(),
            "crate::store"
        );
    }
}
