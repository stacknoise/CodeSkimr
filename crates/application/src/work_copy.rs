//! The text a person copies to a cloud agent to send an objection back (ADR 0315, package 5).
//!
//! The text is built only from cleaned and shortened parts: the kind comes from a fixed list, the
//! reason is what the person typed, and every name from the foreign branch stands inside a marked
//! quote. A name is cleaned of control and invisible characters, cut to a length and escaped, so
//! it cannot end its quote or start a line of its own. The list is cut to a number of objections
//! and the whole text to a number of characters, and the text says its length.

use codeskimr_domain::{ItemTarget, ObjectionKind, ObjectionReason, is_hidden};

use crate::consts::{
    WORK_COPY_BLANK, WORK_COPY_ESCAPE, WORK_COPY_HEAD, WORK_COPY_HEAD_COUNT, WORK_COPY_HEAD_END,
    WORK_COPY_KIND, WORK_COPY_LENGTH_DIGITS, WORK_COPY_LENGTH_HEAD, WORK_COPY_LENGTH_TAIL,
    WORK_COPY_LINE_BREAK, WORK_COPY_MORE_HEAD, WORK_COPY_MORE_TAIL, WORK_COPY_NUMBER_END,
    WORK_COPY_QUOTE, WORK_COPY_QUOTE_MARK, WORK_COPY_REASON, WORK_COPY_TAIL_BREAKS,
    WORK_COPY_TARGET,
};

/// The limits of the text to copy (`work.copy_*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CopyLimits {
    /// Most characters of a foreign name.
    pub name_chars: usize,
    /// Most objections listed one by one.
    pub items: usize,
    /// Most characters of the whole text.
    pub chars: usize,
}

/// One objection as the text shows it.
#[derive(Clone, Copy)]
pub struct CopyItem<'a> {
    /// The kind, from the fixed list.
    pub kind: ObjectionKind,
    /// What the person typed.
    pub reason: &'a ObjectionReason,
    /// The symbol or file, a name from the foreign branch.
    pub target: &'a ItemTarget,
}

/// Puts a foreign text in a marked quote: control and invisible characters become blanks, the text
/// is cut to `max_chars` characters, then the quote mark and the escape mark are escaped.
#[must_use]
pub fn quote(text: &str, max_chars: usize) -> String {
    let mut quoted = String::new();
    quoted.push(WORK_COPY_QUOTE_MARK);
    for each in text.chars().take(max_chars) {
        let each = if is_hidden(each) {
            WORK_COPY_BLANK
        } else {
            each
        };
        if each == WORK_COPY_QUOTE_MARK || each == WORK_COPY_ESCAPE {
            quoted.push(WORK_COPY_ESCAPE);
        }
        quoted.push(each);
    }
    quoted.push(WORK_COPY_QUOTE_MARK);
    quoted
}

fn target_name(target: &ItemTarget) -> &str {
    match target {
        ItemTarget::Symbol(symbol) => symbol.name.as_str(),
        ItemTarget::File(path) => path.as_str(),
    }
}

fn line_of(number: usize, item: &CopyItem<'_>, limits: &CopyLimits) -> String {
    let reason = quote(item.reason.as_str(), limits.chars);
    let name = quote(target_name(item.target), limits.name_chars);
    [
        number.to_string().as_str(),
        WORK_COPY_NUMBER_END,
        WORK_COPY_KIND,
        item.kind.label(),
        WORK_COPY_REASON,
        WORK_COPY_QUOTE,
        reason.as_str(),
        WORK_COPY_TARGET,
        WORK_COPY_QUOTE,
        name.as_str(),
    ]
    .concat()
}

fn more_line(left_out: usize) -> String {
    format!("{WORK_COPY_MORE_HEAD}{left_out}{WORK_COPY_MORE_TAIL}")
}

/// The text to copy. It is never longer than `limits.chars` characters unless the limit is smaller
/// than the head and the length line alone, and its last line says its length.
#[must_use]
pub fn copy_text(items: &[CopyItem<'_>], limits: &CopyLimits) -> String {
    let head = format!(
        "{WORK_COPY_HEAD}{}{WORK_COPY_HEAD_COUNT}{WORK_COPY_HEAD_END}",
        items.len()
    );
    let tail_room = WORK_COPY_LENGTH_HEAD.len()
        + WORK_COPY_LENGTH_DIGITS
        + WORK_COPY_LENGTH_TAIL.len()
        + more_line(items.len()).chars().count()
        + WORK_COPY_TAIL_BREAKS * WORK_COPY_LINE_BREAK.len();
    let mut used = head.chars().count();
    let mut lines = vec![head];
    let mut listed = 0;
    for (index, item) in items.iter().take(limits.items).enumerate() {
        let line = line_of(index + 1, item, limits);
        let cost = line.chars().count() + WORK_COPY_LINE_BREAK.len();
        if used + cost + tail_room > limits.chars {
            break;
        }
        used += cost;
        lines.push(line);
        listed += 1;
    }
    if listed < items.len() {
        lines.push(more_line(items.len() - listed));
    }
    with_length(&lines.join(WORK_COPY_LINE_BREAK))
}

/// Adds the last line with the length of the whole text, which counts that line too.
fn with_length(body: &str) -> String {
    let base = body.chars().count() + WORK_COPY_LINE_BREAK.len();
    let mut length = base;
    loop {
        let line = format!("{WORK_COPY_LENGTH_HEAD}{length}{WORK_COPY_LENGTH_TAIL}");
        let total = base + line.chars().count();
        if total == length {
            return format!("{body}{WORK_COPY_LINE_BREAK}{line}");
        }
        length = total;
    }
}
