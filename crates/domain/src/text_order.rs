//! The order of texts in a sorted list (ADR 0205, #1572): the server sorts like the browser does
//! with the collation strength `base` and numeric digits. The case and the marks of a letter
//! have no weight, and a run of digits counts by its value (`item2` before `item10`).

use crate::consts::{ACCENT_FOLDS, LEADING_ZERO, LETTER_PAIR_FOLDS, MARK_ORDER};

/// One piece of a text: a run of digits compares by its value and comes before any letter.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Piece {
    /// A space, a punctuation or a symbol: before every digit and letter, in the order of the
    /// collation of the browser, then by its code point.
    Mark(usize, char),
    /// A run of digits without leading zeros: the longer run is the larger number.
    Number(usize, String),
    /// Any other character, in its lower case and without its mark.
    Letter(char),
}

/// The key of a text in a sorted list; keys compare in the order the browser sorts the texts.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct TextKey(Vec<Piece>);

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

/// Where a mark stands among the marks: white space first, then the marks of `MARK_ORDER`, then
/// every other mark (by its code point).
fn mark_rank(mark: char) -> usize {
    if mark.is_whitespace() {
        return 0;
    }
    MARK_ORDER
        .chars()
        .position(|one| one == mark)
        .map_or(MARK_ORDER.len() + 1, |at| at + 1)
}

/// Closes the run of digits that is open.
fn close_run(pieces: &mut Vec<Piece>, run: &mut String) {
    if run.is_empty() {
        return;
    }
    let digits = run.trim_start_matches(LEADING_ZERO).to_owned();
    pieces.push(Piece::Number(digits.len(), digits));
    run.clear();
}

/// The key of `text` for a sort without regard to the case, to the marks of the letters, and
/// with the digits by their value.
#[must_use]
pub fn text_key(text: &str) -> TextKey {
    let mut pieces = Vec::new();
    let mut run = String::new();
    for letter in text.chars() {
        if letter.is_ascii_digit() {
            run.push(letter);
            continue;
        }
        close_run(&mut pieces, &mut run);
        if letter.is_alphanumeric() {
            pieces.extend(folded(letter).into_iter().map(Piece::Letter));
        } else {
            pieces.push(Piece::Mark(mark_rank(letter), letter));
        }
    }
    close_run(&mut pieces, &mut run);
    TextKey(pieces)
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
