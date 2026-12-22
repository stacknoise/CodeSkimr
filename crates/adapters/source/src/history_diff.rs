//! The lines a commit changed in one file (ADR 0263, package 3).
//!
//! Only blobs that are regular text files within `MAX_DIFF_BLOB_BYTES` are compared, with the
//! algorithm of `imara-diff` that `gix` carries. No attribute, filter, text conversion or
//! external diff program is looked at, so a repository cannot make the reader start one
//! (blueprint S-07). What cannot be compared counts as changed with no line known.

use codeskimr_domain::{ChangedLines, GitFileChange};
use gix::ObjectId;
use gix::Repository;
use gix::bstr::ByteSlice;
use gix::diff::blob::{Algorithm, Diff, InternedInput};
use gix::object::tree::diff::Change;

use crate::consts::{BINARY_PROBE_BYTES, LINE_BREAK, MAX_DIFF_BLOB_BYTES, MAX_HISTORY_PATH_CHARS};
use crate::refs::{clean_text, readable};

/// The change of one entry of a tree comparison, with the lines as far as they can be known.
pub(crate) fn file_change(repository: &Repository, change: &Change<'_, '_, '_>) -> GitFileChange {
    let path = clean_text(&path_text(change), MAX_HISTORY_PATH_CHARS);
    let lines = match *change {
        Change::Addition { entry_mode, id, .. } if entry_mode.is_blob() => {
            text_of(repository, id.detach()).map(|after| added_file(&after))
        }
        Change::Deletion { entry_mode, id, .. } if entry_mode.is_blob() => {
            text_of(repository, id.detach()).map(|before| (0, line_count(&before), Vec::new()))
        }
        Change::Modification {
            previous_entry_mode,
            entry_mode,
            previous_id,
            id,
            ..
        } if entry_mode.is_blob() && previous_entry_mode.is_blob() => {
            let before = text_of(repository, previous_id.detach());
            let after = text_of(repository, id.detach());
            before
                .zip(after)
                .map(|(before, after)| modified(&before, &after))
        }
        _ => None,
    };
    let (added, removed, ranges) = lines.unwrap_or_default();
    GitFileChange {
        path,
        added,
        removed,
        ranges,
    }
}

fn path_text(change: &Change<'_, '_, '_>) -> String {
    change.location().to_str_lossy().into_owned()
}

/// The contents of the blob `id` if it is a text of a size that may be compared.
fn text_of(repository: &Repository, id: ObjectId) -> Option<Vec<u8>> {
    if !readable(repository, id, MAX_DIFF_BLOB_BYTES) {
        return None;
    }
    let data = repository.find_blob(id).ok()?.data.clone();
    let binary = data.iter().take(BINARY_PROBE_BYTES).any(|byte| *byte == 0);
    (!binary).then_some(data)
}

/// The number of lines of `text`; a last line without a line break counts.
fn line_count(text: &[u8]) -> u32 {
    let parts = text.split(|byte| *byte == LINE_BREAK).count();
    let closed = text.last().is_none_or(|byte| *byte == LINE_BREAK);
    u32::try_from(parts - usize::from(closed)).unwrap_or(u32::MAX)
}

/// A new file: every line is added.
fn added_file(after: &[u8]) -> (u32, u32, Vec<ChangedLines>) {
    let lines = line_count(after);
    (lines, 0, ChangedLines::new(1, lines).into_iter().collect())
}

/// The lines added and removed by the change from `before` to `after`, and the lines of `after`
/// that were touched. A removal is the line that stands where the removed lines stood.
fn modified(before: &[u8], after: &[u8]) -> (u32, u32, Vec<ChangedLines>) {
    let input = InternedInput::new(before, after);
    let diff = Diff::compute(Algorithm::Histogram, &input);
    let last = line_count(after).max(1);
    let (mut added, mut removed) = (0_u32, 0_u32);
    let mut ranges = Vec::new();
    for hunk in diff.hunks() {
        added = added.saturating_add(hunk.after.end - hunk.after.start);
        removed = removed.saturating_add(hunk.before.end - hunk.before.start);
        let (start, end) = if hunk.after.is_empty() {
            let at = (hunk.after.start + 1).min(last);
            (at, at)
        } else {
            (hunk.after.start + 1, hunk.after.end)
        };
        ranges.extend(ChangedLines::new(start, end));
    }
    (added, removed, ChangedLines::bounded(ranges))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str) -> Vec<u8> {
        text.as_bytes().to_vec()
    }

    fn range(start: u32, end: u32) -> ChangedLines {
        ChangedLines::new(start, end).unwrap()
    }

    #[test]
    fn lines_are_counted_with_and_without_a_last_line_break() {
        assert_eq!(line_count(b""), 0);
        assert_eq!(line_count(b"a\nb\n"), 2);
        assert_eq!(line_count(b"a\nb"), 2);
    }

    #[test]
    fn a_changed_line_is_the_line_in_the_new_file() {
        let (added, removed, ranges) = modified(&lines("a\nb\nc\n"), &lines("a\nB\nc\n"));
        assert_eq!((added, removed), (1, 1));
        assert_eq!(ranges, [range(2, 2)]);
    }

    #[test]
    fn added_lines_and_a_removal_each_have_their_place() {
        let before = lines("a\nb\nc\nd\ne\n");
        let after = lines("a\nb\nx\ny\nc\ne\n");
        let (added, removed, ranges) = modified(&before, &after);
        assert_eq!((added, removed), (2, 1));
        assert_eq!(ranges, [range(3, 4), range(6, 6)]);
    }

    #[test]
    fn a_removal_at_the_end_points_to_the_last_line() {
        let (_, removed, ranges) = modified(&lines("a\nb\nc\n"), &lines("a\nb\n"));
        assert_eq!(removed, 1);
        assert_eq!(ranges, [range(2, 2)]);
    }

    #[test]
    fn a_new_file_is_one_range_over_all_its_lines() {
        assert_eq!(added_file(&lines("a\nb\nc\n")), (3, 0, vec![range(1, 3)]));
        assert_eq!(added_file(b""), (0, 0, Vec::new()));
    }
}
