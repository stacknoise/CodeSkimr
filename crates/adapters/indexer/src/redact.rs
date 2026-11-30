//! Redacting and shortening text that came from an indexer or a tool.

use crate::consts::{EXCERPT_GAP, EXCERPT_PARTS};

/// Masks secrets in text that is about to be logged or shown.
pub type Redact = fn(&str) -> String;

/// `text` after redaction, shortened to at most `max_bytes` bytes. A longer text keeps its
/// beginning and its end with a gap mark between them: the message of a failure stands at the
/// beginning, the place where it stopped at the end. Redaction comes first: a secret that crosses
/// a cut would otherwise be cut in half and no longer be recognised.
#[must_use]
pub fn excerpt(text: &str, max_bytes: usize, redact: Redact) -> String {
    let masked = redact(text);
    if masked.len() <= max_bytes {
        return masked;
    }
    if max_bytes <= EXCERPT_GAP.len() {
        return masked
            .get(..char_floor(&masked, max_bytes))
            .unwrap_or_default()
            .to_owned();
    }
    let room = max_bytes - EXCERPT_GAP.len();
    let head_end = char_floor(&masked, room.div_ceil(EXCERPT_PARTS));
    let tail_start = char_ceil(&masked, masked.len().saturating_sub(room / EXCERPT_PARTS));
    let head = masked.get(..head_end).unwrap_or_default();
    let tail = masked.get(tail_start..).unwrap_or_default();
    [head, EXCERPT_GAP, tail].concat()
}

/// The largest char boundary of `text` that is at most `index`.
fn char_floor(text: &str, index: usize) -> usize {
    (0..=index.min(text.len()))
        .rev()
        .find(|at| text.is_char_boundary(*at))
        .unwrap_or_default()
}

/// The smallest char boundary of `text` that is at least `index`.
fn char_ceil(text: &str, index: usize) -> usize {
    (index..=text.len())
        .find(|at| text.is_char_boundary(*at))
        .unwrap_or(text.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn same(text: &str) -> String {
        text.to_owned()
    }

    #[test]
    fn a_short_text_stays_whole() {
        assert_eq!(excerpt("abc", 100, same), "abc");
    }

    #[test]
    fn a_long_text_keeps_beginning_and_end_within_the_limit() {
        let text = format!("start{}end", "x".repeat(500));
        let cut = excerpt(&text, 100, same);
        assert!(cut.len() <= 100, "{}", cut.len());
        assert!(cut.starts_with("start") && cut.ends_with("end"), "{cut}");
        assert!(cut.contains(EXCERPT_GAP), "{cut}");
    }

    #[test]
    fn a_cut_never_splits_a_multibyte_char() {
        let text = "ä".repeat(300);
        let cut = excerpt(&text, 101, same);
        assert!(cut.len() <= 101, "{}", cut.len());
    }

    #[test]
    fn a_limit_below_the_gap_mark_does_not_panic() {
        assert!(excerpt(&"y".repeat(50), 1, same).len() <= 1);
    }
}
