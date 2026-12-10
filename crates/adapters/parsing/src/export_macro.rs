//! Source preparation for a grammar that reads an export macro in a type head as the type name.
//!
//! C++ code writes `class GTEST_API_ Test { … };` and C code `struct LUA_API state { … };`. The
//! grammar does not know the macro, reads `class GTEST_API_` as a type and the whole class as a
//! function named `Test`, so the class, its members and everything that follows are lost. The macro
//! is replaced by spaces of the same width: no byte offset, line or column of the file moves.

use std::borrow::Cow;
use std::ops::Range;

use crate::blanking::{blank, is_blank, is_in_capitals, words_of};
use crate::consts::{
    ATTRIBUTE_CLOSING, ATTRIBUTE_HEAD_WORDS, ATTRIBUTE_OPEN, ATTRIBUTE_OPENING, DEFINITION_OPENERS,
    FINAL_KEYWORD, TYPE_HEAD_KEYWORDS, TYPE_HEAD_WORDS,
};

/// The source with the export macro of every type head blanked out; the source itself if there is
/// none.
pub fn prepare(source: &str) -> Cow<'_, str> {
    let words = words_of(source);
    let spans = words
        .windows(TYPE_HEAD_WORDS)
        .filter(|three| is_macro_in_type_head(source, three))
        .filter_map(|three| three.get(1).cloned())
        .chain(
            words
                .windows(ATTRIBUTE_HEAD_WORDS)
                .filter(|four| is_macro_behind_attribute(source, four))
                .filter_map(|four| match four {
                    [_, _, name, _] => Some(name.clone()),
                    _ => None,
                }),
        )
        .collect();
    blank(source, spans)
}

/// Whether the middle of three words is an export macro: a type keyword, then a name in capitals,
/// then another name, each only a blank apart. `class RGB final` names a class, not a macro.
fn is_macro_in_type_head(source: &str, three: &[Range<usize>]) -> bool {
    let [keyword, name, next] = three else {
        return false;
    };
    let text = |range: &Range<usize>| source.get(range.clone()).unwrap_or_default();
    TYPE_HEAD_KEYWORDS.contains(&text(keyword))
        && is_in_capitals(text(name))
        && text(next) != FINAL_KEYWORD
        && is_blank(source.get(keyword.end..name.start).unwrap_or_default())
        && follows_in_the_head(source, name.end..next.start, next.end)
}

/// Whether the third of four words is an export macro behind an attribute: `class [[nodiscard]] API
/// Name`. The attribute stands between the keyword and the macro, each only a blank apart.
fn is_macro_behind_attribute(source: &str, four: &[Range<usize>]) -> bool {
    let [keyword, attribute, name, next] = four else {
        return false;
    };
    let text = |range: &Range<usize>| source.get(range.clone()).unwrap_or_default();
    let between = |from: usize, to: usize| source.get(from..to).unwrap_or_default();
    TYPE_HEAD_KEYWORDS.contains(&text(keyword))
        && between(keyword.end, attribute.start).trim() == ATTRIBUTE_OPENING
        && between(attribute.end, name.start).trim() == ATTRIBUTE_CLOSING
        && is_in_capitals(text(name))
        && text(next) != FINAL_KEYWORD
        && is_blank(between(name.end, next.start))
        && opens_a_definition(source, next.end)
}

/// Whether what stands between the macro and the next word belongs to a type head: an
/// attribute (`[[nodiscard]]`), or a name with a type body or a base list after it.
fn follows_in_the_head(source: &str, between: Range<usize>, word_end: usize) -> bool {
    let text = source.get(between).unwrap_or_default();
    if text.contains(ATTRIBUTE_OPEN) {
        return text
            .chars()
            .all(|c| c.is_whitespace() || c == ATTRIBUTE_OPEN);
    }
    is_blank(text) && opens_a_definition(source, word_end)
}

/// Whether a type body or a base list follows (`{` or `:`, or `final` before them). `struct A b;`
/// and `enum COLOR c = RED;` declare an object of a type with a name in capitals: no macro.
fn opens_a_definition(source: &str, from: usize) -> bool {
    let rest = source.get(from..).unwrap_or_default().trim_start();
    rest.starts_with(DEFINITION_OPENERS) || rest.starts_with(FINAL_KEYWORD)
}

#[cfg(test)]
#[path = "export_macro_tests.rs"]
mod tests;
