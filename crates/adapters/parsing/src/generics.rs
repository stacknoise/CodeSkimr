//! The number of type parameters a type declares and of type arguments a name is written with
//! (ADR 0274).
//!
//! Read from the syntax tree with the node kinds of the pack: nothing is evaluated. Where a pack
//! lists no kinds nothing is counted, and no type is ruled out for its number of type parameters.

use tree_sitter::Node;

use crate::manifest::GenericRules;

impl GenericRules {
    /// The number of type parameters the declaration `declaration` lists; none listed is none.
    pub fn declared(&self, declaration: Node<'_>) -> Option<u16> {
        let mut cursor = declaration.walk();
        let list = declaration
            .named_children(&mut cursor)
            .find(|child| child.kind() == self.declaration_list);
        let Some(list) = list else {
            return Some(0);
        };
        count_named(list, &self.declaration_item)
    }

    /// The number of type arguments written at the name `name`: those of the list next to it if
    /// the name is the head of a generic name, none if it stands alone. One more than the
    /// separators of the list, so that an unbound name (`Pair<,>`) counts its parameters too.
    /// `None` if the generic name has no list.
    pub fn written(&self, name: Node<'_>) -> Option<u16> {
        let Some(parent) = name.parent() else {
            return Some(0);
        };
        if parent.kind() != self.use_node {
            return Some(0);
        }
        let mut cursor = parent.walk();
        let list = parent
            .named_children(&mut cursor)
            .find(|child| child.kind() == self.use_list)?;
        let mut inside = list.walk();
        let separators = list
            .children(&mut inside)
            .filter(|child| child.kind() == self.use_separator)
            .count();
        u16::try_from(separators.checked_add(1)?).ok()
    }
}

/// The children of `list` of kind `item`.
fn count_named(list: Node<'_>, item: &str) -> Option<u16> {
    let mut cursor = list.walk();
    let count = list
        .named_children(&mut cursor)
        .filter(|child| child.kind() == item)
        .count();
    u16::try_from(count).ok()
}
