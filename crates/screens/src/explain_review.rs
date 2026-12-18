//! The answer of an AI code review (ADR 0257 point 6).
//!
//! The model gets the numbered code of a symbol or of several files and answers a list of
//! findings. The answer is data from a model that read code the user did not necessarily write, so
//! it is read strictly and shown as plain text: an answer that is not that list is refused, text
//! is stripped of control characters, and every place a finding names is checked against what was
//! really sent. The key `file` is only a key into the sent files and is never opened as a path.

use codeskimr_application::error::CodedError;
use codeskimr_codes::ErrorCode;
use serde::{Deserialize, Serialize};

use crate::consts::{
    FENCE_MARK, LINE_JOIN, REVIEW_MAX_FINDINGS, REVIEW_MAX_TEXT_CHARS, REVIEW_MAX_TITLE_CHARS,
    SEVERITY_HIGH, SEVERITY_LOW, SEVERITY_MEDIUM, SEVERITY_NOTE, TEXT_LINE_END, TEXT_TAB,
};

/// How serious a finding is, as the model says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// A fault that should be fixed.
    High,
    /// A problem of middle weight.
    Medium,
    /// A minor problem.
    Low,
    /// A remark that is no fault.
    Note,
}

impl Severity {
    /// The word the answer names the severity by.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::High => SEVERITY_HIGH,
            Self::Medium => SEVERITY_MEDIUM,
            Self::Low => SEVERITY_LOW,
            Self::Note => SEVERITY_NOTE,
        }
    }
}

/// One finding as the model writes it.
#[derive(Debug, Deserialize)]
struct Written {
    severity: Severity,
    title: String,
    text: String,
    #[serde(default)]
    file: Option<String>,
    first_line: u32,
    last_line: u32,
}

/// One finding of the answer, checked against what was sent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    /// How serious it is.
    pub severity: Severity,
    /// A short title, plain text.
    pub title: String,
    /// The explanation, plain text.
    pub text: String,
    /// The path of the sent file it is about; `None` for a review of one symbol and for a file
    /// that was not sent.
    pub file: Option<String>,
    /// First line of the finding, counted from 1 in the file; `None` if the lines lie outside
    /// what was sent.
    pub first_line: Option<u32>,
    /// Last line of the finding; `None` with `first_line`.
    pub last_line: Option<u32>,
}

/// One run of lines that was sent: a file (with its path) or the one symbol (without), the lines
/// counted from 1 in the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SentRange {
    /// The path of the file as the header line names it; `None` for the code of one symbol.
    pub file: Option<String>,
    /// First line that was sent, counted from 1.
    pub first: u32,
    /// Last line that was sent, counted from 1.
    pub last: u32,
}

/// The findings of the answer `text`, with the places checked against `sent`.
///
/// # Errors
/// `XPL-602` if the text is not a list of findings.
pub fn parse(text: &str, sent: &[SentRange]) -> Result<Vec<Finding>, CodedError> {
    let refused = || CodedError::new(ErrorCode::AiProviderRefused);
    let written: Vec<Written> = serde_json::from_str(strip_fence(text)).map_err(|_| refused())?;
    if written.len() > REVIEW_MAX_FINDINGS {
        return Err(refused());
    }
    let too_long = written.iter().any(|entry| {
        entry.title.chars().count() > REVIEW_MAX_TITLE_CHARS
            || entry.text.chars().count() > REVIEW_MAX_TEXT_CHARS
    });
    if too_long {
        return Err(refused());
    }
    Ok(written
        .into_iter()
        .map(|entry| finding(entry, sent))
        .collect())
}

/// The finding with its place checked: the file is kept only if it was sent, the lines only if
/// they lie inside the sent lines of that file.
fn finding(entry: Written, sent: &[SentRange]) -> Finding {
    let named = entry.file.as_deref().map(str::trim);
    let range = sent.iter().find(|range| match (&range.file, named) {
        (None, _) => true,
        (Some(path), Some(name)) => path == name,
        (Some(_), None) => false,
    });
    let inside = range.is_some_and(|range| {
        entry.first_line >= range.first
            && entry.last_line <= range.last
            && entry.first_line <= entry.last_line
    });
    Finding {
        severity: entry.severity,
        title: plain(&entry.title),
        text: plain(&entry.text),
        file: range.and_then(|range| range.file.clone()),
        first_line: inside.then_some(entry.first_line),
        last_line: inside.then_some(entry.last_line),
    }
}

/// The text without control characters, except the line end and the tab.
fn plain(text: &str) -> String {
    text.chars()
        .filter(|letter| !letter.is_control() || matches!(*letter, TEXT_LINE_END | TEXT_TAB))
        .collect::<String>()
        .trim()
        .to_owned()
}

/// The text without a code fence around it, which some models add although they are told not to.
fn strip_fence(text: &str) -> &str {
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

    fn symbol() -> Vec<SentRange> {
        vec![SentRange {
            file: None,
            first: 10,
            last: 20,
        }]
    }

    fn files() -> Vec<SentRange> {
        ["a.cs", "b.cs"]
            .iter()
            .map(|name| SentRange {
                file: Some((*name).to_owned()),
                first: 1,
                last: 30,
            })
            .collect()
    }

    fn entry(file: &str, first: u32, last: u32) -> String {
        format!(
            r#"[{{"severity":"high","title":"t","text":"x","file":{file},"first_line":{first},"last_line":{last}}}]"#
        )
    }

    #[test]
    fn a_range_inside_the_sent_lines_is_linked_and_any_other_is_not() {
        let text = r#"[{"severity":"high","title":"A","text":"a","file":null,"first_line":10,"last_line":12},
            {"severity":"low","title":"B","text":"b","file":null,"first_line":9,"last_line":12},
            {"severity":"note","title":"C","text":"c","file":null,"first_line":20,"last_line":21},
            {"severity":"medium","title":"D","text":"d","file":null,"first_line":12,"last_line":11}]"#;
        let found = parse(text, &symbol()).unwrap();
        assert_eq!(found[0].first_line, Some(10));
        assert_eq!(found[0].last_line, Some(12));
        assert!(found[1..].iter().all(|item| item.first_line.is_none()));
        assert_eq!(found[3].title, "D");
    }

    #[test]
    fn the_file_is_only_a_key_into_the_sent_files() {
        let sent = files();
        let kept = parse(&entry("\"b.cs\"", 3, 4), &sent).unwrap();
        assert_eq!(kept[0].file.as_deref(), Some("b.cs"));
        assert_eq!(kept[0].first_line, Some(3));
        for foreign in [
            "\"c.cs\"",
            "\"../../.ssh/id_rsa\"",
            "\"/etc/passwd\"",
            "null",
        ] {
            let item = &parse(&entry(foreign, 3, 4), &sent).unwrap()[0];
            assert_eq!(item.file, None, "{foreign}");
            assert_eq!(item.first_line, None, "{foreign}");
        }
    }

    #[test]
    fn a_file_named_for_one_symbol_is_dropped_because_no_file_was_sent() {
        let item = &parse(&entry("\"x.cs\"", 10, 11), &symbol()).unwrap()[0];
        assert_eq!(item.file, None);
        assert_eq!(item.first_line, Some(10));
    }

    #[test]
    fn control_characters_are_taken_out_of_the_text() {
        let text = r#"[{"severity":"note","title":"a\u0007b","text":"x\u001b[31m\ny","file":null,"first_line":10,"last_line":10}]"#;
        let item = &parse(text, &symbol()).unwrap()[0];
        assert_eq!(item.title, "ab");
        assert_eq!(item.text, "x[31m\ny");
    }

    #[test]
    fn a_code_fence_around_the_list_is_taken_off_and_an_empty_list_is_an_answer() {
        let fenced = format!("```json\n{}\n```", entry("null", 10, 10));
        assert_eq!(parse(&fenced, &symbol()).unwrap().len(), 1);
        assert!(parse("[]", &symbol()).unwrap().is_empty());
    }

    #[test]
    fn too_many_or_too_long_findings_are_refused() {
        let one = entry("null", 10, 10);
        let one = one.trim_start_matches('[').trim_end_matches(']');
        let many = format!("[{}]", vec![one; REVIEW_MAX_FINDINGS + 1].join(","));
        let long = format!(
            r#"[{{"severity":"low","title":"t","text":"{}","file":null,"first_line":10,"last_line":10}}]"#,
            "a".repeat(REVIEW_MAX_TEXT_CHARS + 1)
        );
        for text in [many, long] {
            assert!(parse(&text, &symbol()).is_err());
        }
    }

    #[test]
    fn an_answer_that_is_not_a_list_of_findings_is_refused() {
        for text in [
            "Looks fine.",
            "{}",
            "",
            r#"[{"text":"a"}]"#,
            r#"[{"severity":"critical","title":"t","text":"x","first_line":1,"last_line":1}]"#,
        ] {
            let error = parse(text, &symbol()).unwrap_err();
            assert_eq!(error.code(), ErrorCode::AiProviderRefused, "{text}");
        }
    }
}
