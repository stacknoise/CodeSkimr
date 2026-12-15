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

/// The position of the layer that holds the node; `in_root` says that the node sits in no
/// namespace, which a layer that lists `(root)` holds (ADR 0201).
#[must_use]
pub fn layer_index(layers: &[Layer], node: &OutlineNode, in_root: bool) -> usize {
    layers
        .iter()
        .position(|layer| {
            layer.owns(node.qualified_name.as_str()) || (in_root && layer.lists_root())
        })
        .unwrap_or(layers.len())
}
