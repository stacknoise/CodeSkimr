//! The literals a project allows besides the exceptions of the language packs (ADR 0246).

use tree_sitter::Node;

use crate::consts::{
    DECIMAL_POINT, EXTRA_QUOTES, FIELD_KIND_PART, NEGATIVE_BYTE, NEGATIVE_MARK, NUMBER_SEPARATOR,
    PACK_DEFAULT_NUMBERS, QUOTE_MARKS, STRING_KIND_PART, ZERO_DIGIT,
};
use crate::location::text_of;

/// The entries of `conventions.allowed_numbers` and `conventions.allowed_strings`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct AllowedLiterals {
    numbers: Vec<String>,
    strings: Vec<String>,
    /// Whether the lists come from a project (and so replace the standard values 0, 1 and the
    /// empty text, ADR 0246); without lists the pack exceptions stand as they are.
    listed: bool,
}

impl AllowedLiterals {
    /// The lists of a project.
    #[must_use]
    pub(crate) fn new(numbers: &[String], strings: &[String]) -> Self {
        Self {
            numbers: numbers.to_vec(),
            strings: strings.to_vec(),
            listed: true,
        }
    }

    /// Whether the project took the literal `node` out of the standard exceptions of the packs:
    /// it is a plain 0, a plain 1 or the empty text (not a field number such as `.0`) and the
    /// lists do not name it.
    #[must_use]
    pub(crate) fn withdraws(&self, node: Node<'_>, source: &str) -> bool {
        if !self.listed
            || node
                .parent()
                .is_some_and(|p| p.kind().contains(FIELD_KIND_PART))
        {
            return false;
        }
        let text = text_of(node, source);
        if node.kind().contains(STRING_KIND_PART) {
            return string_content(text).is_empty() && !self.strings.iter().any(String::is_empty);
        }
        let plain = plain_number(text);
        PACK_DEFAULT_NUMBERS.contains(&plain.as_str())
            && ![
                plain.clone(),
                number_of(node, source, text),
                text.to_owned(),
            ]
            .iter()
            .any(|key| self.numbers.contains(key))
    }

    /// Whether the project allows the literal `node`: a string whose text is listed, or a number
    /// written as listed (with its minus sign, without separators and type suffix).
    #[must_use]
    pub(crate) fn allows(&self, node: Node<'_>, source: &str) -> bool {
        let text = text_of(node, source);
        if node.kind().contains(STRING_KIND_PART) {
            let content = string_content(text);
            return self.strings.iter().any(|entry| entry == content);
        }
        let number = number_of(node, source, text);
        self.numbers.contains(&number)
    }
}

/// The text between the quotes of a string literal (also of a triple-quoted one); the text itself
/// if it has no quotes.
fn string_content(text: &str) -> &str {
    let Some(open) = text.find(QUOTE_MARKS) else {
        return text;
    };
    let mark = text[open..].chars().next().unwrap_or_default();
    let Some(close) = text.rfind(mark).filter(|close| *close > open) else {
        return text;
    };
    let inner = &text[open + mark.len_utf8()..close];
    let extra: String = std::iter::repeat_n(mark, EXTRA_QUOTES).collect();
    if inner.len() >= EXTRA_QUOTES + EXTRA_QUOTES
        && inner.starts_with(&extra)
        && inner.ends_with(&extra)
    {
        return &inner[EXTRA_QUOTES..inner.len() - EXTRA_QUOTES];
    }
    inner
}

/// A number as the lists write it: digits and point, with `-` if a minus sign stands directly
/// before it.
fn number_of(node: Node<'_>, source: &str, text: &str) -> String {
    let digits = digits_of(text);
    let negative = node.start_byte() > 0
        && source.as_bytes().get(node.start_byte() - 1) == Some(&NEGATIVE_BYTE)
        && node
            .parent()
            .is_some_and(|parent| parent.start_byte() < node.start_byte());
    if negative {
        format!("{NEGATIVE_MARK}{digits}")
    } else {
        digits
    }
}

/// A number without separators, type suffix, minus sign and trailing zeros of the fraction: `1.0`
/// and `1u32` are `1`.
fn plain_number(text: &str) -> String {
    let digits = digits_of(text);
    if digits.contains(DECIMAL_POINT) {
        digits
            .trim_end_matches(ZERO_DIGIT)
            .trim_end_matches(DECIMAL_POINT)
            .to_owned()
    } else {
        digits
    }
}

/// The digits and the point at the start of a number, without separators.
fn digits_of(text: &str) -> String {
    text.chars()
        .filter(|ch| *ch != NUMBER_SEPARATOR)
        .take_while(|ch| ch.is_ascii_digit() || *ch == DECIMAL_POINT)
        .collect()
}
