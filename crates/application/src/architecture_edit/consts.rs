//! Fixed values of the editing of layers and rules by agents (ADR 0188).

use std::time::Duration;

/// At most this many `forbid` and `public_api` rules in one call.
/// Fixed limit (ADR 0221): bounds what one write call may carry.
pub const MAX_RULES: usize = 500;
/// At most this many layers in one call.
/// Fixed limit (ADR 0221): bounds what one write call may carry.
pub const MAX_LAYERS: usize = 100;
/// At most this many writes per project in the window.
/// Fixed limit (ADR 0221): the write limit that protects the project file.
pub const MAX_WRITES_PER_WINDOW: usize = 10;
/// The window of the limit of writes.
pub const WRITE_WINDOW: Duration = Duration::from_secs(60);
/// The longest `reason` of a rule, in characters.
/// Fixed limit (ADR 0221): bounds untrusted text that is written.
pub const MAX_REASON_CHARS: usize = 300;
/// Largest number of lines (of the old and of the new text together) that get a line diff; a
/// bigger file answers without one.
/// Fixed limit (ADR 0221): bounds the memory of a line diff.
pub const DIFF_MAX_LINES: usize = 3000;

/// The line of the diff that a line of both texts gets.
pub const DIFF_SAME: &str = "  ";
/// The line of the diff that only the old text has.
pub const DIFF_REMOVED: &str = "- ";
/// The line of the diff that only the new text has.
pub const DIFF_ADDED: &str = "+ ";
/// The line break of the diff.
pub const LINE_BREAK: char = '\n';
/// Between the two ends of a `forbid` rule in the name of a change.
pub const FORBID_ARROW: &str = " -> ";
/// The lines of unchanged text around a change that the diff keeps.
pub const DIFF_CONTEXT: usize = 2;
/// The mark in the diff for lines that were left out.
pub const DIFF_GAP: &str = "  ...";
