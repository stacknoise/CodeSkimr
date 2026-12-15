//! The field `hints` of an answer (ADR 0234): the next useful call or the next thing to know,
//! derived from what the answer itself says. Fixed texts, never text of the code.

use codeskimr_codes::i18n::{
    MCP_HINT_CUT, MCP_HINT_LEVEL2, MCP_HINT_NEXT_PAGE, MCP_HINT_PRELIMINARY, MCP_HINT_STALE,
    MCP_HINT_SYNTAX_ERRORS,
};
use serde::Serialize;
use serde_json::Value;

use super::Tools;
use crate::consts::{
    ANSWER_CODE, ANSWER_HINTS, ANSWER_LEVEL2, ANSWER_NEXT_OFFSET, ANSWER_NOTICE,
    ANSWER_PRELIMINARY, ANSWER_RELIABILITY, ANSWER_SNAPSHOT, ANSWER_STALE,
    ANSWER_SYNTAX_ERROR_FILES, ANSWER_TRUTH_LANGUAGES, HINT_CUT, HINT_LEVEL2, HINT_NEXT_PAGE,
    HINT_PRELIMINARY, HINT_STALE, HINT_SYNTAX_ERRORS, LEVEL2_CHECKED, LEVEL2_NO_INDEXER,
    NOTICE_CUT_CODE,
};

/// One hint: a stable kind for programs and a fixed text for the reader.
#[derive(Debug, Serialize)]
struct Hint {
    kind: &'static str,
    text: String,
}

/// The value at `path` of nested objects.
fn at<'a>(value: &'a Value, path: &[&str]) -> Option<&'a Value> {
    path.iter().try_fold(value, |found, key| found.get(*key))
}

/// Whether `answer` has a level 2 state other than `checked` or `no_indexer` for some language.
fn level2_gap(answer: &Value) -> bool {
    at(answer, &[ANSWER_RELIABILITY, ANSWER_TRUTH_LANGUAGES])
        .and_then(Value::as_array)
        .is_some_and(|languages| {
            languages.iter().any(|language| {
                let state = language.get(ANSWER_LEVEL2);
                state != Some(&Value::from(LEVEL2_CHECKED))
                    && state != Some(&Value::from(LEVEL2_NO_INDEXER))
            })
        })
}

/// The kinds of hint an answer earns, in the order they are told.
pub(super) fn hint_kinds(answer: &Value) -> Vec<&'static str> {
    let mut kinds = Vec::new();
    if at(answer, &[ANSWER_SNAPSHOT, ANSWER_STALE]) == Some(&Value::Bool(true)) {
        kinds.push(HINT_STALE);
    }
    if at(answer, &[ANSWER_NEXT_OFFSET]).is_some_and(Value::is_number) {
        kinds.push(HINT_NEXT_PAGE);
    } else if at(answer, &[ANSWER_NOTICE, ANSWER_CODE]) == Some(&Value::from(NOTICE_CUT_CODE)) {
        kinds.push(HINT_CUT);
    }
    if level2_gap(answer) {
        kinds.push(HINT_LEVEL2);
    } else if at(answer, &[ANSWER_PRELIMINARY]) == Some(&Value::Bool(true)) {
        kinds.push(HINT_PRELIMINARY);
    }
    let broken = at(answer, &[ANSWER_RELIABILITY, ANSWER_SYNTAX_ERROR_FILES])
        .and_then(Value::as_u64)
        .unwrap_or_default();
    if broken > 0 {
        kinds.push(HINT_SYNTAX_ERRORS);
    }
    kinds
}

/// The key of the text of a kind.
fn text_key(kind: &str) -> &'static str {
    match kind {
        HINT_STALE => MCP_HINT_STALE,
        HINT_NEXT_PAGE => MCP_HINT_NEXT_PAGE,
        HINT_CUT => MCP_HINT_CUT,
        HINT_LEVEL2 => MCP_HINT_LEVEL2,
        HINT_PRELIMINARY => MCP_HINT_PRELIMINARY,
        _ => MCP_HINT_SYNTAX_ERRORS,
    }
}

impl Tools {
    /// The answer with its hints, if it earns any.
    pub(crate) fn with_hints(&self, mut answer: Value) -> Value {
        let hints: Vec<Hint> = hint_kinds(&answer)
            .into_iter()
            .map(|kind| Hint {
                kind,
                text: self.text(text_key(kind)),
            })
            .collect();
        if let (false, Some(fields), Ok(value)) = (
            hints.is_empty(),
            answer.as_object_mut(),
            serde_json::to_value(&hints),
        ) {
            fields.insert(ANSWER_HINTS.to_owned(), value);
        }
        answer
    }
}

#[cfg(test)]
#[path = "hints_tests.rs"]
mod tests;
