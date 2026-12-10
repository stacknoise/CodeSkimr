//! What the source preparations of the C family have in common: blanking byte ranges and reading
//! names in capitals.

use std::borrow::Cow;
use std::ops::Range;

use crate::consts::{BLANK, NAME_JOINER};

/// The source with every range replaced by spaces of the same width, so that no byte offset, line
/// or column moves; the source itself if there is no range.
pub fn blank(source: &str, spans: Vec<Range<usize>>) -> Cow<'_, str> {
    if spans.is_empty() {
        return Cow::Borrowed(source);
    }
    let mut blanked = source.to_owned();
    for span in spans {
        let width = span.len();
        blanked.replace_range(span, &BLANK.to_string().repeat(width));
    }
    Cow::Owned(blanked)
}

/// A name of capitals, digits and underscores that has a capital in it.
pub fn is_in_capitals(name: &str) -> bool {
    name.chars().any(|c| c.is_ascii_uppercase())
        && name
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == NAME_JOINER)
}

/// Whether the text is white space only, and not empty.
pub fn is_blank(text: &str) -> bool {
    !text.is_empty() && text.chars().all(char::is_whitespace)
}

/// The byte ranges of the identifiers of `source`, in order.
pub fn words_of(source: &str) -> Vec<Range<usize>> {
    let mut words = Vec::new();
    let mut start = None;
    for (at, c) in source.char_indices() {
        match (is_word_char(c), start) {
            (true, None) => start = Some(at),
            (false, Some(from)) => {
                words.push(from..at);
                start = None;
            }
            _ => {}
        }
    }
    if let Some(from) = start {
        words.push(from..source.len());
    }
    words
}

/// An ASCII character of an identifier, so that blanking keeps the byte width.
fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == NAME_JOINER
}
