//! Source preparation for a grammar that reads the export macro of a function as its return type.
//!
//! C++ headers write `GTEST_API_ std::string Name(…) { … }` in the first column. The grammar takes
//! the macro for the type and the real type for a name, the function loses its name, and often the
//! text after it. The macro is replaced by spaces of the same width: no byte offset, line or column
//! of the file moves. Only a word in capitals that starts the line and names an export (`API` or
//! `EXPORT` as one of its parts) is blanked, and only if a word follows it on the same line.

use std::borrow::Cow;
use std::ops::Range;

use crate::blanking::{blank, is_in_capitals};
use crate::consts::{EXPORT_MACRO_PARTS, INLINE_BLANKS, LINE_FEED, NAME_JOINER};

/// The source with the export macro at the start of a line blanked out; the source itself if
/// there is none.
pub fn prepare(source: &str) -> Cow<'_, str> {
    blank(source, macros_of(source))
}

/// The byte ranges of the export macros that start a line.
fn macros_of(source: &str) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    let mut offset = 0;
    for line in source.split_inclusive(LINE_FEED) {
        if let Some(width) = macro_width(line) {
            found.push(offset..offset + width);
        }
        offset += line.len();
    }
    found
}

/// The width of the export macro at the start of the line, if there is one.
fn macro_width(line: &str) -> Option<usize> {
    let word = line
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == NAME_JOINER))
        .next()?;
    let rest = line.get(word.len()..)?;
    let follows_on_the_line = rest.starts_with(char::is_whitespace)
        && rest
            .trim_start_matches(INLINE_BLANKS)
            .starts_with(|c: char| c.is_ascii_alphabetic() || c == NAME_JOINER);
    (is_in_capitals(word) && names_an_export(word) && follows_on_the_line).then_some(word.len())
}

/// Whether a part of the name, split at the underscores, is `API` or `EXPORT`.
fn names_an_export(word: &str) -> bool {
    word.split(NAME_JOINER)
        .any(|part| EXPORT_MACRO_PARTS.contains(&part))
}

#[cfg(test)]
#[path = "function_export_macro_tests.rs"]
mod tests;
