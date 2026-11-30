//! Source preparation for a grammar that reads an annotated function type as a call (ADR 0137).
//!
//! Kotlin writes `content: @Composable () -> Unit`. The Kotlin grammar reads `@Composable ()` as an
//! annotation with arguments and fails at the arrow, so the symbols after it are lost. The annotation
//! name in front of such a function type is replaced by spaces of the same width: no byte offset,
//! line or column of the file moves, and the type itself stays.

use std::borrow::Cow;

use crate::consts::{
    ANNOTATION_MARK, BLANK, FUNCTION_ARROW, MEMBER_DOT, NAME_JOINER, PAREN_CLOSE, PAREN_OPEN,
};

/// The source with the `@Name` of every annotated function type blanked out; the source itself if
/// there is none.
pub fn prepare(source: &str) -> Cow<'_, str> {
    let spans: Vec<(usize, usize)> = source
        .match_indices(ANNOTATION_MARK)
        .filter_map(|(at, _)| annotation_of_function_type(source, at))
        .collect();
    if spans.is_empty() {
        return Cow::Borrowed(source);
    }
    let mut blanked = source.to_owned();
    for (start, end) in spans {
        let width = end - start;
        blanked.replace_range(start..end, &BLANK.to_string().repeat(width));
    }
    Cow::Owned(blanked)
}

/// The byte range of `@Name` at `at` if it is followed by a space, a parameter list and `->`.
fn annotation_of_function_type(source: &str, at: usize) -> Option<(usize, usize)> {
    let after_mark = at + ANNOTATION_MARK.len_utf8();
    let rest = source.get(after_mark..)?;
    let name_len = rest.find(|c: char| !is_name_char(c)).unwrap_or(rest.len());
    if name_len == 0 {
        return None;
    }
    let after_name = rest.get(name_len..)?;
    let spaced = after_name.trim_start();
    // Without a space the parentheses are the arguments of a real annotation.
    if spaced.len() == after_name.len() || !spaced.starts_with(PAREN_OPEN) {
        return None;
    }
    let after_list = after_closing_paren(spaced)?;
    after_list
        .trim_start()
        .starts_with(FUNCTION_ARROW)
        .then_some((at, after_mark + name_len))
}

/// The text after the parenthesis that closes the one `text` starts with.
fn after_closing_paren(text: &str) -> Option<&str> {
    let mut depth = 0usize;
    for (at, c) in text.char_indices() {
        if c == PAREN_OPEN {
            depth += 1;
        } else if c == PAREN_CLOSE {
            depth = depth.checked_sub(1)?;
            if depth == 0 {
                return text.get(at + c.len_utf8()..);
            }
        }
    }
    None
}

/// An ASCII character of an annotation name, so that blanking keeps the byte width.
fn is_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == NAME_JOINER || c == MEMBER_DOT
}

#[cfg(test)]
#[path = "function_type_annotation_tests.rs"]
mod tests;
