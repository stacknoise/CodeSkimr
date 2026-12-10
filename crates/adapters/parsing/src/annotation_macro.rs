//! Source preparation for a grammar that cannot read an annotation macro behind a signature.
//!
//! C++ code writes `void Run() GTEST_LOCK_EXCLUDED_(mutex_) { … }`: a macro with arguments between
//! the parameter list and the body. The grammar reads the function wrongly and its name is lost. The
//! macro and its arguments are replaced by spaces of the same width: no byte offset, line or column
//! of the file moves.

use std::borrow::Cow;
use std::ops::Range;

use crate::blanking::{blank, is_in_capitals, words_of};
use crate::consts::{BODY_OPEN, CALL_CLOSE, CALL_OPEN, SIGNATURE_QUALIFIERS};

/// The source with every annotation macro in front of a function body blanked out; the source
/// itself if there is none.
pub fn prepare(source: &str) -> Cow<'_, str> {
    let spans = words_of(source)
        .into_iter()
        .filter_map(|word| annotation_at(source, word))
        .collect();
    blank(source, spans)
}

/// The range of the macro call that starts with `word` if it stands behind a signature and in front
/// of a body.
fn annotation_at(source: &str, word: Range<usize>) -> Option<Range<usize>> {
    let name = source.get(word.clone())?;
    let rest = source.get(word.end..)?;
    if !is_in_capitals(name) || !rest.starts_with(CALL_OPEN) {
        return None;
    }
    let close = word.end + closing_paren(rest)?;
    let after = source.get(close..)?.trim_start();
    let before = source.get(..word.start)?.trim_end();
    (after.starts_with(BODY_OPEN) && ends_a_signature(before)).then_some(word.start..close)
}

/// The byte offset behind the parenthesis that closes the one `text` starts with.
fn closing_paren(text: &str) -> Option<usize> {
    let mut depth = 0usize;
    for (at, c) in text.char_indices() {
        if c == CALL_OPEN {
            depth += 1;
        } else if c == CALL_CLOSE {
            depth = depth.checked_sub(1)?;
            if depth == 0 {
                return Some(at + c.len_utf8());
            }
        }
    }
    None
}

/// Whether the text ends with the parameter list of a signature or one of its qualifiers.
fn ends_a_signature(before: &str) -> bool {
    before.ends_with(CALL_CLOSE)
        || SIGNATURE_QUALIFIERS
            .iter()
            .any(|qualifier| before.ends_with(qualifier))
}

#[cfg(test)]
#[path = "annotation_macro_tests.rs"]
mod tests;
