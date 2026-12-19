//! The pseudocode as an output of the AI explanation (ADR 0187 point 12).
//!
//! The model gets the code with a line number in front of every line and answers a list of
//! entries, each with the lines it describes and one sentence. The model can be wrong about the
//! lines, so every range is checked against the symbol: an entry whose range is reversed or lies
//! outside the symbol is kept as text but without a link, so a wrong range never marks code that
//! is not part of the symbol.

use codeskimr_application::error::CodedError;
use codeskimr_codes::ErrorCode;
use serde::{Deserialize, Serialize};

use crate::consts::{
    FENCE_MARK, LINE_JOIN, NUMBER_SEPARATOR, PSEUDOCODE_MAX_ENTRIES, PSEUDOCODE_MAX_TEXT_CHARS,
};

/// One entry as the model writes it.
#[derive(Debug, Deserialize)]
struct Written {
    first_line: u32,
    last_line: u32,
    text: String,
}

/// One line of the pseudocode in the answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PseudoLine {
    /// First line of the code that the sentence describes, counted from 1 in the file; `None` if
    /// the model named lines outside the symbol.
    pub first_line: Option<u32>,
    /// Last line of the code that the sentence describes; `None` with `first_line`.
    pub last_line: Option<u32>,
    /// The sentence.
    pub text: String,
}

/// The lines of the symbol, `first` to `last`, counted from 1 in the file.
#[derive(Debug, Clone, Copy)]
pub struct Span {
    /// First line, counted from 1.
    pub first: u32,
    /// Last line, counted from 1.
    pub last: u32,
}

/// The text that is sent: every line with its number in the file and a separator.
#[must_use]
pub fn numbered(lines: &[String], first: u32) -> String {
    lines
        .iter()
        .zip(first..)
        .map(|(line, number)| format!("{number}{NUMBER_SEPARATOR}{line}"))
        .collect::<Vec<_>>()
        .join(LINE_JOIN)
}

/// The entries of the answer `text`, with the ranges checked against `span`.
///
/// # Errors
/// `XPL-602` if the text is not a list of entries.
pub fn parse(text: &str, span: Span) -> Result<Vec<PseudoLine>, CodedError> {
    let written: Vec<Written> = serde_json::from_str(strip_fence(text))
        .map_err(|_| CodedError::new(ErrorCode::AiProviderRefused))?;
    let too_many = written.len() > PSEUDOCODE_MAX_ENTRIES;
    let too_long = written
        .iter()
        .any(|entry| entry.text.chars().count() > PSEUDOCODE_MAX_TEXT_CHARS);
    if too_many || too_long {
        return Err(CodedError::new(ErrorCode::AiProviderRefused));
    }
    Ok(written
        .into_iter()
        .map(|entry| {
            let inside = entry.first_line >= span.first
                && entry.last_line <= span.last
                && entry.first_line <= entry.last_line;
            PseudoLine {
                first_line: inside.then_some(entry.first_line),
                last_line: inside.then_some(entry.last_line),
                text: entry.text,
            }
        })
        .collect())
}

/// The text without a code fence around it, which some models add although they are told not to.
pub(crate) fn strip_fence(text: &str) -> &str {
    let trimmed = text.trim();
    let Some(inner) = trimmed.strip_prefix(FENCE_MARK) else {
        return trimmed;
    };
    let body = inner.split_once(LINE_JOIN).map_or(inner, |(_, rest)| rest);
    body.trim_end().trim_end_matches(FENCE_MARK).trim()
}

#[cfg(test)]
mod tests {
    use super::*;
    use codeskimr_codes::Coded;

    const SPAN: Span = Span {
        first: 10,
        last: 12,
    };

    #[test]
    fn every_line_gets_its_number_in_the_file() {
        let lines = vec!["a".to_owned(), "b".to_owned()];
        assert_eq!(numbered(&lines, 10), "10: a\n11: b");
    }

    #[test]
    fn a_range_inside_the_symbol_is_linked_and_any_other_is_not() {
        let text = r#"[{"first_line":10,"last_line":11,"text":"a"},
            {"first_line":9,"last_line":10,"text":"b"},
            {"first_line":12,"last_line":13,"text":"c"},
            {"first_line":12,"last_line":11,"text":"d"}]"#;
        let lines = parse(text, SPAN).unwrap();
        assert_eq!(lines[0].first_line, Some(10));
        assert_eq!(lines[0].last_line, Some(11));
        assert!(lines[1..].iter().all(|line| line.first_line.is_none()));
        assert_eq!(lines[3].text, "d");
    }

    #[test]
    fn a_code_fence_around_the_list_is_taken_off() {
        let text = "```json\n[{\"first_line\":10,\"last_line\":10,\"text\":\"a\"}]\n```";
        assert_eq!(parse(text, SPAN).unwrap().len(), 1);
    }

    #[test]
    fn too_many_or_too_long_entries_are_refused() {
        let entry = r#"{"first_line":10,"last_line":10,"text":"a"}"#;
        let many = format!("[{}]", vec![entry; PSEUDOCODE_MAX_ENTRIES + 1].join(","));
        let long = format!(
            r#"[{{"first_line":10,"last_line":10,"text":"{}"}}]"#,
            "a".repeat(PSEUDOCODE_MAX_TEXT_CHARS + 1)
        );
        for text in [many, long] {
            assert!(parse(&text, SPAN).is_err());
        }
    }

    #[test]
    fn an_answer_that_is_not_a_list_is_refused() {
        for text in ["It adds.", "{}", "[{\"text\":\"a\"}]", ""] {
            let error = parse(text, SPAN).unwrap_err();
            assert_eq!(error.code(), ErrorCode::AiProviderRefused);
        }
    }
}
