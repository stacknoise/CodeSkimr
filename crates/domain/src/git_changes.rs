//! What a commit changed in a file, as lines, and the ticket numbers in its message (ADR 0263,
//! package 3).
//!
//! Only numbers and paths are kept, never source text. The lines are those of the file after the
//! commit; the query maps them onto the symbols of the newest scan, which is an approximation
//! that the screens say so.

use std::fmt::Write;

use crate::consts::{
    MAX_RANGES_PER_FILE, MAX_TICKET_DIGITS, MAX_TICKETS_PER_COMMIT, MIN_TICKET_KEY_CHARS,
    RANGE_DASH, RANGE_SEPARATOR, TICKET_DASH, TICKET_HASH,
};

/// A run of lines of a file, counted from one, both ends included.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChangedLines {
    /// The first line.
    pub start: u32,
    /// The last line; never before `start`.
    pub end: u32,
}

impl ChangedLines {
    /// The range from `start` to `end`; `None` if it is empty or does not start at line one or
    /// later.
    #[must_use]
    pub fn new(start: u32, end: u32) -> Option<Self> {
        (start >= 1 && end >= start).then_some(Self { start, end })
    }

    /// Whether the range and the lines `first` to `last` share a line.
    #[must_use]
    pub fn touches(&self, first: u32, last: u32) -> bool {
        self.start <= last && first <= self.end
    }

    /// The ranges as the text that is stored, for example `3-8,40-40`.
    #[must_use]
    pub fn list_text(ranges: &[Self]) -> String {
        let mut text = String::new();
        for range in ranges {
            if !text.is_empty() {
                text.push(RANGE_SEPARATOR);
            }
            // Writing to a string cannot fail.
            let _ = write!(text, "{}{RANGE_DASH}{}", range.start, range.end);
        }
        text
    }

    /// The ranges of a stored text; a part that is not a range is left out.
    #[must_use]
    pub fn parse_list(text: &str) -> Vec<Self> {
        text.split(RANGE_SEPARATOR)
            .filter_map(|part| {
                let (start, end) = part.split_once(RANGE_DASH)?;
                Self::new(start.parse().ok()?, end.parse().ok()?)
            })
            .collect()
    }

    /// `ranges` kept to `MAX_RANGES_PER_FILE`: if there are more, the last ones are joined into
    /// one range that reaches to the end of the last of them.
    #[must_use]
    pub fn bounded(mut ranges: Vec<Self>) -> Vec<Self> {
        if ranges.len() > MAX_RANGES_PER_FILE {
            let tail = ranges.split_off(MAX_RANGES_PER_FILE - 1);
            if let (Some(first), Some(last)) = (tail.first(), tail.last()) {
                ranges.push(Self {
                    start: first.start,
                    end: last.end,
                });
            }
        }
        ranges
    }
}

/// One file that a commit changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitFileChange {
    /// The path in the repository.
    pub path: String,
    /// The lines added; 0 if the file is binary, too big to compare or unknown.
    pub added: u32,
    /// The lines removed; 0 if the file is binary, too big to compare or unknown.
    pub removed: u32,
    /// The lines of the file after the commit that the commit touched; empty if unknown. A
    /// deletion of lines is the line where they stood.
    pub ranges: Vec<ChangedLines>,
}

impl GitFileChange {
    /// A change of which only the path is known.
    #[must_use]
    pub fn path_only(path: String) -> Self {
        Self {
            path,
            added: 0,
            removed: 0,
            ranges: Vec::new(),
        }
    }
}

/// How many ASCII digits start `rest`; 0 if there are none or more than a ticket number holds.
fn digits_in(rest: &[char]) -> usize {
    let count = rest.iter().take_while(|c| c.is_ascii_digit()).count();
    if count > MAX_TICKET_DIGITS { 0 } else { count }
}

/// The length of a ticket that starts `rest`, 0 if none does: `#412` anywhere, or a key and a
/// number such as `SHOP-377` at the start of a word (`before` is the character in front).
fn ticket_len(before: Option<char>, rest: &[char]) -> usize {
    let Some(first) = rest.first().copied() else {
        return 0;
    };
    if first == TICKET_HASH {
        return match digits_in(rest.get(1..).unwrap_or_default()) {
            0 => 0,
            digits => digits + 1,
        };
    }
    let starts_word = before.is_none_or(|c| !c.is_alphanumeric());
    if !starts_word || !first.is_ascii_uppercase() {
        return 0;
    }
    let key = rest
        .iter()
        .take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        .count();
    let after = rest.get(key..).unwrap_or_default();
    if key < MIN_TICKET_KEY_CHARS || after.first() != Some(&TICKET_DASH) {
        return 0;
    }
    match digits_in(after.get(1..).unwrap_or_default()) {
        0 => 0,
        digits => key + 1 + digits,
    }
}

/// The ticket numbers in a commit message, once each and in the order they stand: `#412` and
/// `SHOP-377`. Nothing is asked of a tracker; the number is all there is.
#[must_use]
pub fn tickets_in(message: &str) -> Vec<String> {
    let chars: Vec<char> = message.chars().collect();
    let mut found: Vec<String> = Vec::new();
    let mut at = 0;
    while found.len() < MAX_TICKETS_PER_COMMIT {
        let Some(rest) = chars.get(at..).filter(|rest| !rest.is_empty()) else {
            break;
        };
        let before = at
            .checked_sub(1)
            .and_then(|index| chars.get(index))
            .copied();
        let len = ticket_len(before, rest);
        if len == 0 {
            at += 1;
            continue;
        }
        let ticket: String = rest.iter().take(len).collect();
        if !found.contains(&ticket) {
            found.push(ticket);
        }
        at += len;
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tickets_are_found_once_in_the_order_they_stand() {
        let found = tickets_in("Fix #412 and SHOP-377 (see #412, also (PAY-9))");
        assert_eq!(found, ["#412", "SHOP-377", "PAY-9"]);
    }

    #[test]
    fn things_that_look_alike_are_no_tickets() {
        for text in ["issue #", "#abc", "a-1", "X-1", "fooSHOP-1", "#1234567890"] {
            assert_eq!(tickets_in(text), Vec::<String>::new(), "{text}");
        }
    }

    #[test]
    fn a_message_gives_at_most_a_few_tickets() {
        let text = (1..=30).fold(String::new(), |mut all, n| {
            let _ = write!(all, "#{n} ");
            all
        });
        assert_eq!(tickets_in(&text).len(), MAX_TICKETS_PER_COMMIT);
    }

    #[test]
    fn ranges_make_the_round_trip_and_a_bad_part_is_left_out() {
        let ranges = vec![
            ChangedLines::new(3, 8).unwrap(),
            ChangedLines::new(40, 40).unwrap(),
        ];
        let text = ChangedLines::list_text(&ranges);
        assert_eq!(text, "3-8,40-40");
        assert_eq!(ChangedLines::parse_list(&text), ranges);
        assert_eq!(
            ChangedLines::parse_list("0-3,5-2,x,7-9"),
            [ChangedLines::new(7, 9).unwrap()]
        );
    }

    #[test]
    fn too_many_ranges_are_joined_at_the_end() {
        let many: Vec<ChangedLines> = (1..=100)
            .map(|n| ChangedLines::new(n * 10, n * 10 + 1).unwrap())
            .collect();
        let kept = ChangedLines::bounded(many);
        assert_eq!(kept.len(), MAX_RANGES_PER_FILE);
        assert_eq!(kept.last().map(|r| r.end), Some(1001));
    }

    #[test]
    fn a_range_touches_the_lines_it_shares() {
        let range = ChangedLines::new(10, 20).unwrap();
        assert!(range.touches(20, 30) && range.touches(1, 10) && range.touches(12, 13));
        assert!(!range.touches(21, 30) && !range.touches(1, 9));
    }
}
