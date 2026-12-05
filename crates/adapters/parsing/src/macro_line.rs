//! Source preparation for a grammar that cannot read a macro call without a semicolon.
//!
//! C and C++ headers carry lines such as `GTEST_DISABLE_MSC_WARNINGS_PUSH_(4100)` or
//! `BEGIN_NAMESPACE(core)`: the macro expands to something that needs no semicolon. The grammar
//! expects a declaration and swallows the tokens after it, so the namespace or class that follows
//! is lost. A line that holds only such a call is replaced by spaces of the same width: no byte
//! offset, line or column of the file moves.
//!
//! The same holds for a call that starts in the first column and ends with a semicolon
//! (`GMOCK_DEFINE_DEFAULT_ACTION(bool, false);`): at file or namespace scope the grammar reads it as
//! a function and its arguments can make it swallow the declarations after it. Inside a function
//! such a call is indented and stays, so that the usage of the macro is found.

use std::borrow::Cow;
use std::ops::Range;

use crate::blanking::{blank, is_in_capitals};
use crate::consts::{
    CALL_CLOSE, CALL_OPEN, DEFINITION_OPENERS, LINE_COMMENT, LINE_FEED, LIST_SEPARATOR,
    STATEMENT_END,
};

/// The source with every line that holds only a macro call without a semicolon blanked out; the
/// source itself if there is none.
pub fn prepare(source: &str) -> Cow<'_, str> {
    blank(source, macro_lines(source))
}

/// The byte ranges of the macro calls that stand alone on their line.
fn macro_lines(source: &str) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    let mut offset = 0;
    for line in source.split_inclusive(LINE_FEED) {
        let trimmed = code_of(line.trim());
        if is_macro_call(without_end(line, trimmed))
            && !continues_the_call(&source[offset + line.len()..])
        {
            let start = offset + line.find(trimmed).unwrap_or_default();
            found.push(start..start + trimmed.len());
        }
        offset += line.len();
    }
    found
}

/// The line without a comment that ends it (`NAME(1, 2);  // NOLINT`).
fn code_of(trimmed: &str) -> &str {
    trimmed
        .split_once(LINE_COMMENT)
        .map_or(trimmed, |(code, _)| code.trim_end())
}

/// The line without the semicolon at its end if the line starts in the first column with a capital.
fn without_end<'t>(line: &str, trimmed: &'t str) -> &'t str {
    if line.starts_with(|c: char| c.is_ascii_uppercase()) {
        trimmed.strip_suffix(STATEMENT_END).unwrap_or(trimmed)
    } else {
        trimmed
    }
}

/// Whether the text is `NAME(…)` with a name in capitals, balanced parentheses and no semicolon.
fn is_macro_call(text: &str) -> bool {
    let Some((name, arguments)) = text.split_once(CALL_OPEN) else {
        return false;
    };
    is_in_capitals(name)
        && arguments.ends_with(CALL_CLOSE)
        && is_balanced(text)
        && !text.contains(STATEMENT_END)
}

/// Whether every parenthesis of the text closes and none closes too early.
fn is_balanced(text: &str) -> bool {
    let mut depth = 0usize;
    for c in text.chars() {
        if c == CALL_OPEN {
            depth += 1;
        } else if c == CALL_CLOSE {
            match depth.checked_sub(1) {
                Some(rest) => depth = rest,
                None => return false,
            }
        }
    }
    depth == 0
}

/// Whether the text after the line goes on with what the line began: a body or a base list
/// (`TEST(Suite, Name)` and then `{`) or an initializer list.
fn continues_the_call(rest: &str) -> bool {
    let next = rest.trim_start().chars().next();
    next.is_some_and(|c| DEFINITION_OPENERS.contains(&c) || c == CALL_OPEN || c == LIST_SEPARATOR)
}

#[cfg(test)]
#[path = "macro_line_tests.rs"]
mod tests;
