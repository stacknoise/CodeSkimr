//! Where the symbols of an outline sit: their namespace and their layer (ADR 0119, ADR 0201).

use std::collections::HashMap;
use std::hash::BuildHasher;

use codeskimr_application::ports::OutlineNode;
use codeskimr_domain::{LanguageId, Layer, SymbolId, SymbolKind};

/// Whether a symbol is the module of a file that names its namespace: its qualified name ends
/// with its own name as a whole last segment. A language with real namespaces keeps the path of
/// the file with its extension (ADR 0036), which is no namespace and gets no row.
#[must_use]
pub fn is_namespace_module(node: &OutlineNode) -> bool {
    node.kind == SymbolKind::Module
        && node
            .qualified_name
            .as_str()
            .strip_suffix(node.name.as_str())
            .is_some_and(|before| !before.ends_with(char::is_alphanumeric))
}

/// The namespace a top-level type sits in: its parent container, or the name before its own. A
/// type of a language whose namespaces are packages (`folders`, ADR 0119) in a file that no
/// package holds sits in the root package, which has no name.
#[must_use]
pub fn namespace_of<S: BuildHasher>(
    node: &OutlineNode,
    names: &HashMap<SymbolId, &OutlineNode, S>,
    folders: &[LanguageId],
) -> Option<String> {
    match node.parent {
        Some(parent) => names
            .get(&parent)
            .filter(|container| !container.kind.is_type())
            .map(|container| {
                if container.named_by_file && in_package(node, folders) {
                    String::new()
                } else {
                    container.qualified_name.to_string()
                }
            }),
        None => Some(
            node.qualified_name
                .enclosing()
                .unwrap_or_default()
                .to_owned(),
        ),
    }
}

/// Whether the namespace of a symbol is a package that its qualified name starts with: the
/// language is one of `folders`, the languages whose packs have `namespace = "folder"` (an
/// abapGit repository, ADR 0113 and 0119). The module of such a file is no row of the tree.
#[must_use]
pub fn in_package(node: &OutlineNode, folders: &[LanguageId]) -> bool {
    folders.contains(&node.language)
}

/// The name a layer owns a node by: a module whose members are named differently from the module
/// is owned by what its members are named after (ADR 0287), unless the file of the module names
/// it (a file module has no such members); any other node by its own name.
fn owner_name(node: &OutlineNode) -> &str {
    match (node.kind, node.member_scope.as_deref()) {
        (SymbolKind::Module, Some(scope)) if !node.named_by_file => scope,
        _ => node.qualified_name.as_str(),
    }
}

/// The position of the layer that holds the node; `in_root` says that the node sits in no
/// namespace, which a layer that lists `(root)` holds (ADR 0201).
#[must_use]
pub fn layer_index(layers: &[Layer], node: &OutlineNode, in_root: bool) -> usize {
    let name = owner_name(node);
    layers
        .iter()
        .position(|layer| layer.owns(name) || (in_root && layer.lists_root()))
        .unwrap_or(layers.len())
}

/// Whether a top-level type sits directly in the module of its file and that module is no
/// namespace: the type has no namespace and its namespace name is the path of the file.
pub fn in_file_module<S: BuildHasher>(
    node: &OutlineNode,
    names: &HashMap<SymbolId, &OutlineNode, S>,
) -> bool {
    node.parent
        .and_then(|parent| names.get(&parent))
        .is_some_and(|container| {
            container.kind == SymbolKind::Module && !is_namespace_module(container)
        })
}

/// How many members of each container are no rows of the tree: its functions, constants, fields
/// and aliases. The outline holds containers and types only, so they are the difference between
/// the member count and the nodes of the outline that have the container as parent.
#[must_use]
pub fn own_members(nodes: &[OutlineNode]) -> HashMap<SymbolId, u32> {
    let mut rows: HashMap<SymbolId, u32> = HashMap::new();
    for parent in nodes.iter().filter_map(|node| node.parent) {
        *rows.entry(parent).or_default() += 1;
    }
    nodes
        .iter()
        .map(|node| {
            let shown = rows.get(&node.id).copied().unwrap_or_default();
            (node.id, node.members.saturating_sub(shown))
        })
        .collect()
}

/// Whether a symbol holds functions or constants that need a row to hang on, apart from the
/// file module that is its own namespace: a namespace symbol, or the module of a file without a
/// namespace (ADR 0036) with members of its own.
pub fn holds_members<S: BuildHasher>(
    node: &OutlineNode,
    own: &HashMap<SymbolId, u32, S>,
    folders: &[LanguageId],
) -> bool {
    let holder = node.kind == SymbolKind::Namespace
        || (node.kind == SymbolKind::Module
            && (in_package(node, folders) || !is_namespace_module(node)));
    holder && own.get(&node.id).is_some_and(|count| *count > 0)
}

/// The name of the namespace whose members a module holds: the package of a module of a folder
/// language (the root package has no name), else the qualified name of the module.
#[must_use]
pub fn holder_name(node: &OutlineNode, folders: &[LanguageId]) -> String {
    if in_package(node, folders) && node.named_by_file {
        String::new()
    } else {
        node.qualified_name.to_string()
    }
}

/// The names the tree gives to the modules of files whose path keeps a part that the names inside
/// them leave out (ADR 0052, a Rust file in `src`): the start of the names inside the module, so
/// the code of the file and the inline modules in it (`tests`) hang under one row. A name that
/// two modules would share (`lib.rs` and `main.rs` of one crate) is not used.
#[must_use]
pub fn short_names(nodes: &[OutlineNode], folders: &[LanguageId]) -> HashMap<SymbolId, String> {
    let mut by_scope: HashMap<&String, Vec<SymbolId>> = HashMap::new();
    for node in nodes
        .iter()
        .filter(|node| is_namespace_module(node) && !in_package(node, folders))
    {
        if let Some(scope) = node.member_scope.as_ref() {
            by_scope.entry(scope).or_default().push(node.id);
        }
    }
    by_scope
        .into_iter()
        .filter_map(|(scope, ids)| match ids.as_slice() {
            [only] => Some((*only, scope.clone())),
            _ => None,
        })
        .collect()
}

/// The namespace a type is listed in: `namespace` as `namespace_of` found it, or the short name
/// of its file module if that is what the namespace is.
pub fn listed_namespace<S: BuildHasher, T: BuildHasher>(
    node: &OutlineNode,
    namespace: String,
    names: &HashMap<SymbolId, &OutlineNode, S>,
    short: &HashMap<SymbolId, String, T>,
) -> String {
    let Some(parent) = node.parent else {
        return namespace;
    };
    match (short.get(&parent), names.get(&parent)) {
        (Some(shown), Some(module)) if module.qualified_name.as_str() == namespace => shown.clone(),
        _ => namespace,
    }
}

/// The name of the entry that a namespace module has in the tree.
#[must_use]
pub fn entry_name<S: BuildHasher>(
    node: &OutlineNode,
    short: &HashMap<SymbolId, String, S>,
) -> String {
    short
        .get(&node.id)
        .cloned()
        .unwrap_or_else(|| node.qualified_name.to_string())
}
