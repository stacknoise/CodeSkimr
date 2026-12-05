//! Conversion of tree-sitter positions into domain spans and text.

use codeskimr_domain::{Position, Span};
use tree_sitter::{Node, Point};

use crate::consts::{CONVERSION_OPERATOR_NODE, DECLARATOR_FIELD};
use crate::error::ParsingError;

/// Domain span of `node`. Columns are byte offsets within the line, as Tree-sitter reports them.
///
/// Positions beyond `u32::MAX` saturate; no real file reaches them.
///
/// # Errors
/// A model error if the span is inverted, which Tree-sitter never produces.
pub fn span_of(node: Node<'_>) -> Result<Span, ParsingError> {
    Ok(Span::new(
        position(node.start_position()),
        position(node.end_position()),
    )?)
}

/// Domain span from the start of `first` to the end of `last`.
///
/// # Errors
/// A model error if `last` ends before `first` starts.
pub fn span_between(first: Node<'_>, last: Node<'_>) -> Result<Span, ParsingError> {
    Ok(Span::new(
        position(first.start_position()),
        position(last.end_position()),
    )?)
}

fn position(point: Point) -> Position {
    Position {
        line: saturate(point.row),
        column: saturate(point.column),
    }
}

fn saturate(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

/// Text of `node`, or an empty string if it is not valid UTF-8 (it is, as the source is a `str`).
#[must_use]
pub fn text_of<'s>(node: Node<'_>, source: &'s str) -> &'s str {
    source.get(node.byte_range()).unwrap_or_default()
}

/// The name a declaration is captured with. A conversion operator (`operator bool() const`) has no
/// name node of its own: its name is the text in front of its declarator (`operator bool`).
#[must_use]
pub fn name_text<'s>(node: Node<'_>, source: &'s str) -> &'s str {
    if node.kind() != CONVERSION_OPERATOR_NODE {
        return text_of(node, source);
    }
    let end = node
        .child_by_field_name(DECLARATOR_FIELD)
        .map_or(node.end_byte(), |declarator| declarator.start_byte());
    source
        .get(node.start_byte()..end)
        .unwrap_or_default()
        .trim_end()
}
