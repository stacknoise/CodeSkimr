//! Whether a constant changed its value and nothing else (ADR 0225, decision 6).
//!
//! The signature of a constant reads `NAME: Type = value`. If everything in front of the `=` and
//! the kind of the value are the same, a place that uses the constant cannot break: it only reads
//! another value. The kinds are a text, a number, a truth value, a list and an object whose top-level
//! keys stay the same; any other value (a call, an expression, an object with other keys) is not
//! judged, because a changed shape can break a use.

use crate::consts::{
    CONST_ASSERTION, DIGIT_SEPARATOR, GROUP_CLOSERS, GROUP_OPENERS, INITIALIZER_MARK, KEY_MARK,
    LIST_CLOSE, LIST_OPEN, NO_TAIL, NUMBER_STARTS, OBJECT_CLOSE, OBJECT_OPEN, PART_SEPARATOR,
    STATEMENT_END, TEXT_QUOTES, TRUTH_WORDS,
};
use crate::symbol::SymbolKind;

/// The kinds of value that are told apart.
#[derive(Debug, Clone, PartialEq, Eq)]
enum ValueKind {
    Text,
    Number,
    Truth,
    List,
    /// An object, with the names of its top-level keys in the order of the text.
    Object(Vec<String>),
}

/// The names of the top-level keys of the text between the braces of an object. A part without a
/// colon is a shorthand and names itself.
fn object_keys(inner: &str) -> Vec<String> {
    let (mut parts, mut depth, mut quote) = (vec![String::new()], usize::default(), None);
    for c in inner.chars() {
        match quote {
            Some(open) if c == open => quote = None,
            None if TEXT_QUOTES.contains(&c) => quote = Some(c),
            None if GROUP_OPENERS.contains(&c) => depth += 1,
            None if GROUP_CLOSERS.contains(&c) => depth = depth.saturating_sub(1),
            None if c == PART_SEPARATOR && depth == 0 => {
                parts.push(String::new());
                continue;
            }
            _ => {}
        }
        if let Some(part) = parts.last_mut() {
            part.push(c);
        }
    }
    parts
        .iter()
        .map(|part| part.split(KEY_MARK).next().unwrap_or_default())
        .map(|key| key.trim().trim_matches(TEXT_QUOTES.as_slice()).to_owned())
        .filter(|key| !key.is_empty())
        .collect()
}

/// The declared part, the value and its frozen tail of a signature, `None` without an initializer.
fn split(signature: &str) -> Option<(&str, &str, &str)> {
    let (declared, initializer) = signature.split_once(INITIALIZER_MARK)?;
    let initializer = initializer
        .trim()
        .trim_end_matches(STATEMENT_END)
        .trim_end();
    let (value, tail) = initializer
        .strip_suffix(CONST_ASSERTION)
        .map_or((initializer, NO_TAIL), |value| (value, CONST_ASSERTION));
    Some((declared.trim_end(), value.trim(), tail))
}

/// A text is one quoted piece: the quote that opens it closes it and appears nowhere between, so
/// `'a' + 'b'` is no text.
fn is_text(value: &str) -> bool {
    let (Some(first), Some(last)) = (value.chars().next(), value.chars().next_back()) else {
        return false;
    };
    value.len() > 1
        && first == last
        && TEXT_QUOTES.contains(&first)
        && value
            .get(first.len_utf8()..value.len() - last.len_utf8())
            .is_some_and(|inner| !inner.contains(first))
}

/// A number starts with a digit, a sign or a point; `inf` and `nan` read as numbers to the parser
/// and are not.
fn is_number(value: &str) -> bool {
    value
        .chars()
        .next()
        .is_some_and(|first| first.is_ascii_digit() || NUMBER_STARTS.contains(&first))
        && value
            .replace(DIGIT_SEPARATOR, NO_TAIL)
            .parse::<f64>()
            .is_ok()
}

fn kind_of(value: &str) -> Option<ValueKind> {
    let first = value.chars().next()?;
    let last = value.chars().next_back()?;
    if is_text(value) {
        Some(ValueKind::Text)
    } else if value.len() > 1 && first == LIST_OPEN && last == LIST_CLOSE {
        Some(ValueKind::List)
    } else if value.len() > 1 && first == OBJECT_OPEN && last == OBJECT_CLOSE {
        value
            .get(1..value.len() - 1)
            .map(|inner| ValueKind::Object(object_keys(inner)))
    } else if TRUTH_WORDS.contains(&value) {
        Some(ValueKind::Truth)
    } else if is_number(value) {
        Some(ValueKind::Number)
    } else {
        None
    }
}

/// Whether the two signatures of a constant or field differ in the value alone: the same declared
/// part, the same tail and the same kind of value.
#[must_use]
pub fn differs_in_value_only(kind: SymbolKind, base: &str, target: &str) -> bool {
    if !matches!(kind, SymbolKind::Constant | SymbolKind::Field) {
        return false;
    }
    let (Some((before, base_value, base_tail)), Some((after, target_value, target_tail))) =
        (split(base), split(target))
    else {
        return false;
    };
    before == after
        && base_tail == target_tail
        && kind_of(base_value).is_some_and(|found| Some(found) == kind_of(target_value))
}
