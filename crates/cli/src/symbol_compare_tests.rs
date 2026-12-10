//! The head of the text of `compare-symbols`: one line is told in the singular.

use codeskimr_i18n::Messages;
use serde_json::json;

use super::{Speaker, compare_symbols_lines};

/// The head of the text for an answer with `removed` lines only on the left.
fn head(language: &'static str, removed: u32) -> String {
    let messages = Messages::load().unwrap();
    let speak = Speaker {
        messages: &messages,
        language,
    };
    let answer = json!({
        "left": {"name": "A", "path": "a.cs", "first_line": 1, "last_line": 2},
        "right": {"name": "B", "path": "b.cs", "first_line": 1, "last_line": 2},
        "removed": removed, "added": 0, "changed": 0, "rows": [],
    });
    compare_symbols_lines(&speak, &answer).unwrap().remove(0)
}

#[test]
fn one_line_is_told_in_the_singular() {
    assert!(head("en", 1).contains("1 line only on the left"));
    assert!(head("de", 1).contains("1 Zeile nur links"));
}

#[test]
fn several_lines_and_none_are_told_in_the_plural() {
    assert!(head("en", 2).contains("2 lines only on the left"));
    assert!(head("en", 0).contains("0 lines only on the left"));
    assert!(head("de", 3).contains("3 Zeilen nur links"));
}
