//! The places where the parser read a file with syntax errors (`PRS-103`): the `ERROR` and
//! `MISSING` nodes of the syntax tree, with their position, what is expected and the line.

use codeskimr_domain::{SyntaxProblem, SyntaxProblemKind};
use tree_sitter::{Node, TreeCursor};

use crate::consts::{MAX_PROBLEM_TEXT_CHARS, MAX_SYNTAX_PROBLEMS};

/// The first problems of the tree below `root` in the order of the file; empty if the tree has no
/// error. The places come from the tree, which was parsed from the prepared text; `source` is the
/// original text of the file with the same offsets, so a blanked annotation stays in the stored lines.
pub fn problems_of(root: Node<'_>, source: &str) -> Vec<SyntaxProblem> {
    let mut found = Vec::new();
    if root.has_error() {
        let mut cursor = root.walk();
        collect(&mut cursor, source, &mut found);
    }
    found
}

/// Walks the nodes that hold an error and collects the error nodes, stopping at the limit. The
/// children of an error node are not read: the error is the place, not what it swallowed.
fn collect(cursor: &mut TreeCursor<'_>, source: &str, found: &mut Vec<SyntaxProblem>) {
    loop {
        let node = cursor.node();
        if node.is_error() || node.is_missing() {
            found.push(problem_of(node, source));
        } else if node.has_error() && cursor.goto_first_child() {
            collect(cursor, source, found);
            cursor.goto_parent();
        }
        if found.len() >= MAX_SYNTAX_PROBLEMS || !cursor.goto_next_sibling() {
            return;
        }
    }
}

fn problem_of(node: Node<'_>, source: &str) -> SyntaxProblem {
    let start = node.start_position();
    let missing = node.is_missing();
    let detail = if missing {
        node.kind().to_owned()
    } else {
        cut(first_line(node_text(node, source)))
    };
    SyntaxProblem {
        kind: if missing {
            SyntaxProblemKind::Missing
        } else {
            SyntaxProblemKind::Unexpected
        },
        line: saturate(start.row),
        column: saturate(start.column),
        detail,
        snippet: cut(source.lines().nth(start.row).unwrap_or_default()),
    }
}

fn node_text<'s>(node: Node<'_>, source: &'s str) -> &'s str {
    source.get(node.byte_range()).unwrap_or_default()
}

fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or_default()
}

/// The text cut at the limit of characters, without trailing white space.
fn cut(text: &str) -> String {
    text.chars()
        .take(MAX_PROBLEM_TEXT_CHARS)
        .collect::<String>()
        .trim_end()
        .to_owned()
}

fn saturate(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}
