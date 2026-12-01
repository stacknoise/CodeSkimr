//! Which declarations are test code by what is written at them (ADR 0141).
//!
//! A declaration is a test if a decoration of it (an attribute, an annotation) holds one of the
//! words of the pack and none of its exceptions, or if its name has one of the prefixes of the pack.
//! The text is compared, nothing is evaluated: `#[cfg(feature = "test")]` is no test, `#[cfg(test)]`
//! and `#[cfg(all(test, unix))]` are, `#[cfg(not(test))]` is not.

use codeskimr_domain::SymbolKind;
use tree_sitter::Node;

use crate::consts::{
    CALLABLE_KINDS, DECORATION_DEPTH, HEADER_SEPARATOR, PAREN_CLOSE, PAREN_OPEN, STRING_QUOTE,
    WORD_JOINER,
};
use crate::manifest::TestCodeRules;
use crate::pack::LanguagePack;

/// The text of the decorations of the declaration `node`, joined by spaces; empty if the pack names
/// no decoration kinds or the declaration has none.
pub fn decoration_text(pack: &LanguagePack, node: Node<'_>, source: &str) -> String {
    let Some(rules) = &pack.test_code else {
        return String::new();
    };
    let mut found: Vec<Node<'_>> = Vec::new();
    let mut previous = node.prev_sibling();
    while let Some(sibling) = previous {
        if rules
            .decoration_kinds
            .iter()
            .any(|kind| kind == sibling.kind())
        {
            found.push(sibling);
        } else if !pack.comment_nodes.contains(sibling.kind()) {
            break;
        }
        previous = sibling.prev_sibling();
    }
    collect_inside(pack, rules, node, DECORATION_DEPTH, &mut found);
    found
        .iter()
        .filter_map(|decoration| source.get(decoration.byte_range()))
        .collect::<Vec<_>>()
        .join(HEADER_SEPARATOR)
}

/// The decorations among the descendants of `node` down to `depth` levels, outside its body.
fn collect_inside<'t>(
    pack: &LanguagePack,
    rules: &TestCodeRules,
    node: Node<'t>,
    depth: usize,
    found: &mut Vec<Node<'t>>,
) {
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if pack.body_nodes.contains(child.kind()) {
            continue;
        }
        if rules
            .decoration_kinds
            .iter()
            .any(|kind| kind == child.kind())
        {
            found.push(child);
        } else if depth > 1 {
            collect_inside(pack, rules, child, depth - 1, found);
        }
    }
}

impl TestCodeRules {
    /// Whether a declaration of `kind` and `name` with the decorations in `decoration` is a test.
    pub fn marks(&self, decoration: &str, kind: SymbolKind, name: &str) -> bool {
        self.marks_decoration(decoration) || self.marks_name(kind, name)
    }

    fn marks_decoration(&self, decoration: &str) -> bool {
        let mut hit = false;
        for word in words_of(decoration, self.ignore_arguments) {
            if self.contains(&self.except_words, word) {
                return false;
            }
            hit = hit || self.contains(&self.words, word);
        }
        hit
    }

    fn marks_name(&self, kind: SymbolKind, name: &str) -> bool {
        if CALLABLE_KINDS.contains(&kind) {
            self.callable_names
                .iter()
                .any(|listed| self.same(listed, name))
                || self
                    .callable_prefixes
                    .iter()
                    .any(|prefix| self.starts_with(name, prefix))
        } else if kind == SymbolKind::Class {
            self.type_prefixes
                .iter()
                .any(|prefix| self.starts_with(name, prefix))
                || self
                    .type_suffixes
                    .iter()
                    .any(|suffix| self.ends_with(name, suffix))
        } else {
            false
        }
    }

    fn contains(&self, list: &[String], word: &str) -> bool {
        list.iter().any(|listed| self.same(listed, word))
    }

    fn same(&self, left: &str, right: &str) -> bool {
        if self.ignore_case {
            left.eq_ignore_ascii_case(right)
        } else {
            left == right
        }
    }

    fn ends_with(&self, name: &str, suffix: &str) -> bool {
        name.len()
            .checked_sub(suffix.len())
            .and_then(|from| name.get(from..))
            .is_some_and(|end| self.same(end, suffix))
    }

    fn starts_with(&self, name: &str, prefix: &str) -> bool {
        name.get(..prefix.len())
            .is_some_and(|start| self.same(start, prefix))
    }
}

/// The words of a text: runs of letters, digits and underscores outside double quotes, and outside
/// parentheses if `outside_parentheses` is set.
fn words_of(text: &str, outside_parentheses: bool) -> impl Iterator<Item = &str> {
    let mut quoted = false;
    let mut depth: usize = 0;
    let mut start: Option<usize> = None;
    let mut words = Vec::new();
    for (at, ch) in text.char_indices() {
        let hidden = outside_parentheses && depth > 0;
        let counted = !quoted && !hidden;
        let in_word = counted && (ch.is_alphanumeric() || ch == WORD_JOINER);
        match (in_word, start) {
            (true, None) => start = Some(at),
            (false, Some(from)) => {
                words.extend(text.get(from..at));
                start = None;
            }
            _ => {}
        }
        if ch == STRING_QUOTE {
            quoted = !quoted;
        } else if !quoted && ch == PAREN_OPEN {
            depth += 1;
        } else if !quoted && ch == PAREN_CLOSE {
            depth = depth.saturating_sub(1);
        }
    }
    if let Some(from) = start {
        words.extend(text.get(from..));
    }
    words.into_iter()
}

#[cfg(test)]
#[path = "test_code_tests.rs"]
mod tests;
