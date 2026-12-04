//! Source preparation that lets the grammar read the code of every branch of a preprocessor
//! conditional.
//!
//! The grammar of C and C++ puts the contents of `#if … #else … #endif` into nodes of their own, so
//! a function, a member or a constant inside a branch is no direct child of its namespace or class
//! any more, and the queries of the pack do not see it. The lines of `#if`, `#ifdef`, `#ifndef`,
//! `#elif`, `#else` and `#endif` are replaced by spaces of the same width: the code of all branches
//! stands next to each other, as the code of a project that is built in more than one
//! configuration. No byte offset, line or column of the file moves.

use std::borrow::Cow;
use std::ops::Range;

use crate::blanking::blank;
use crate::consts::{
    CARRIAGE_RETURN, CONDITIONAL_DIRECTIVES, DIRECTIVE_MARK, LINE_CONTINUATION, LINE_FEED,
    NAME_JOINER,
};

/// The source with the lines of the conditional directives blanked out; the source itself if there
/// is none.
pub fn prepare(source: &str) -> Cow<'_, str> {
    blank(source, directive_lines(source))
}

/// The byte ranges of the conditional directives, without their line ends. A directive that goes on
/// in the next line (backslash at the end) is blanked with it.
fn directive_lines(source: &str) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    let mut offset = 0;
    let mut continued = false;
    for line in source.split_inclusive(LINE_FEED) {
        let text = line.trim_end_matches([LINE_FEED, CARRIAGE_RETURN]);
        if continued || is_conditional(text) {
            found.push(offset..offset + text.len());
            continued = text.ends_with(LINE_CONTINUATION);
        }
        offset += line.len();
    }
    found
}

/// Whether the line is `#` and then one of the directives, whatever blanks stand between.
fn is_conditional(line: &str) -> bool {
    let Some(rest) = line.trim_start().strip_prefix(DIRECTIVE_MARK) else {
        return false;
    };
    let word: String = rest
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == NAME_JOINER)
        .collect();
    CONDITIONAL_DIRECTIVES.contains(&word.as_str())
}

#[cfg(test)]
#[path = "conditional_directives_tests.rs"]
mod tests;
