//! The order of texts in a sorted list (ADR 0205, #1572): the server sorts like the browser does
//! with the collation strength `base` and numeric digits. The case and the marks of a letter
//! have no weight, and a run of digits counts by its value (`item2` before `item10`).

use crate::consts::{
    ACCENT_FOLDS, LEADING_ZERO, LETTER_PAIR_FOLDS, MARK_FIRST_RANK, MARK_ORDER, MARK_OTHER_CLASS,
    NUL, NUMBER_CLASS, UTF8_MAX_BYTES,
};

/// The key of a text in a sorted list; keys compare in the order the browser sorts the texts.
///
/// The key is a byte string that compares as bytes (`memcmp`), so a key is built once for each
/// row and the sort compares plain bytes. A mark takes one byte below `NUMBER_CLASS`, a run of
/// digits takes `NUMBER_CLASS`, its length and its digits, and a letter takes its UTF-8 bytes,
/// which are above `NUMBER_CLASS`.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct TextKey(Vec<u8>);

/// The letter a marked letter sorts like, if it is one.
fn base_of(letter: char) -> Option<char> {
    ACCENT_FOLDS
        .iter()
        .find(|(_, marked)| marked.contains(letter))
        .map(|(base, _)| *base)
}

/// The letters a letter sorts like: the letter in lower case without its mark, or two letters.
fn folded(letter: char) -> Vec<char> {
    if let Some((_, pair)) = LETTER_PAIR_FOLDS.iter().find(|(one, _)| *one == letter) {
        return pair.chars().collect();
    }
    let lower: Vec<char> = letter.to_lowercase().collect();
    lower
        .into_iter()
        .map(|one| base_of(one).unwrap_or(one))
        .collect()
}

/// Where a mark stands among the marks: white space first, then the marks of `MARK_ORDER`.
/// `None` for every other mark, which follows them by its code point.
fn mark_rank(mark: char) -> Option<u8> {
    if mark.is_whitespace() {
        return Some(MARK_FIRST_RANK);
    }
    MARK_ORDER
        .chars()
        .position(|one| one == mark)
        .and_then(|at| u8::try_from(at).ok())
        .map(|at| at + MARK_FIRST_RANK + 1)
}

/// Writes a mark.
fn push_mark(bytes: &mut Vec<u8>, mark: char) {
    if let Some(rank) = mark_rank(mark) {
        bytes.push(rank);
        return;
    }
    bytes.push(MARK_OTHER_CLASS);
    push_char(bytes, mark);
}

/// Writes a character as its UTF-8 bytes, which compare like the code points.
fn push_char(bytes: &mut Vec<u8>, letter: char) {
    let mut buffer = [NUL; UTF8_MAX_BYTES];
    bytes.extend_from_slice(letter.encode_utf8(&mut buffer).as_bytes());
}

/// Writes the run of digits that is open (without its leading zeros: the longer run is the
/// larger number) and closes it.
fn close_run(bytes: &mut Vec<u8>, run: &mut String) {
    if run.is_empty() {
        return;
    }
    let digits = run.trim_start_matches(LEADING_ZERO);
    bytes.push(NUMBER_CLASS);
    bytes.extend_from_slice(
        &u32::try_from(digits.len())
            .unwrap_or(u32::MAX)
            .to_be_bytes(),
    );
    bytes.extend_from_slice(digits.as_bytes());
    run.clear();
}

/// The key of `text` for a sort without regard to the case, to the marks of the letters, and
/// with the digits by their value.
#[must_use]
pub fn text_key(text: &str) -> TextKey {
    let mut bytes = Vec::with_capacity(text.len());
    let mut run = String::new();
    for letter in text.chars() {
        if letter.is_ascii_digit() {
            run.push(letter);
            continue;
        }
        close_run(&mut bytes, &mut run);
        if letter.is_ascii_alphabetic() {
            bytes.push(letter.to_ascii_lowercase() as u8);
        } else if letter.is_alphanumeric() {
            for one in folded(letter) {
                push_char(&mut bytes, one);
            }
        } else {
            push_mark(&mut bytes, letter);
        }
    }
    close_run(&mut bytes, &mut run);
    TextKey(bytes)
}

#[cfg(test)]
mod tests {
    use super::text_key;
    use std::cmp::Ordering;

    fn order(a: &str, b: &str) -> Ordering {
        text_key(a).cmp(&text_key(b))
    }

    #[test]
    fn digits_count_by_value() {
        assert_eq!(order("item2", "item10"), Ordering::Less);
        assert_eq!(order("item010", "item10"), Ordering::Equal);
        assert_eq!(order("a1b", "a1c"), Ordering::Less);
    }

    #[test]
    fn case_and_marks_have_no_weight() {
        assert_eq!(order("Ärger", "arger"), Ordering::Equal);
        assert_eq!(order("Éa", "eb"), Ordering::Less);
        assert_eq!(order("straße", "STRASSE"), Ordering::Equal);
    }

    #[test]
    fn marks_come_before_digits_and_letters() {
        for mark in [".", "_", "-", "/"] {
            assert_eq!(order(&format!("a{mark}b"), "a1"), Ordering::Less);
        }
        assert_eq!(order("a~", "aa"), Ordering::Less);
        assert_eq!(order("a_b", "a-b"), Ordering::Less);
    }

    #[test]
    fn digits_come_before_letters() {
        assert_eq!(order("1a", "a1"), Ordering::Less);
        assert_eq!(order("", "a"), Ordering::Less);
    }
}
