//! The text of a type that is sent to the AI (ADR 0228): the type itself, or, if that is too long,
//! an outline of it.
//!
//! The outline holds the first line of the type and the first line of each direct member, in the
//! order of the file, with their indentation. Nothing of the bodies is sent, so a large class
//! stays below the limit of `explain.ai.max_chars` and the user sees in the preview that it is an
//! outline.

use codeskimr_application::ports::{AiSubject, CodeIndex, SymbolKey};
use codeskimr_domain::{SnapshotId, SymbolId, SymbolKind};

use crate::consts::{LINE_JOIN, SUBJECT_DECLARATION, SUBJECT_MODULE, SUBJECT_TYPE};

/// The first line (counted from 0) of every direct member of the type `id` in `snapshot`; a member
/// that cannot be read is left out.
#[must_use]
pub fn member_starts(index: &dyn CodeIndex, snapshot: SnapshotId, id: SymbolId) -> Vec<u32> {
    let members = index
        .symbol(snapshot, &SymbolKey::Id(id))
        .ok()
        .flatten()
        .map(|detail| detail.members)
        .unwrap_or_default();
    members
        .iter()
        .filter_map(|member| index.symbol_card(snapshot, member.id).ok().flatten())
        .map(|detail| detail.symbol.span.start().line)
        .collect()
}

/// The text to send for a type and whether it is an outline: `full` if it is not longer than
/// `max_chars`, else the outline of `file` (the lines of the whole file) for the type that starts at
/// line `first` and the members that start at `members` (all counted from 0).
#[must_use]
pub fn type_text(
    full: String,
    max_chars: usize,
    shape: (&[String], u32, &[u32]),
) -> (String, bool) {
    if full.chars().count() <= max_chars {
        return (full, false);
    }
    let (file, first, members) = shape;
    let mut starts: Vec<u32> = members
        .iter()
        .copied()
        .filter(|line| *line > first)
        .collect();
    starts.push(first);
    starts.sort_unstable();
    starts.dedup();
    let lines: Vec<&str> = starts
        .into_iter()
        .filter_map(|line| file.get(usize::try_from(line).ok()?))
        .map(String::as_str)
        .collect();
    (lines.join(LINE_JOIN), true)
}

/// What the text of a symbol of this kind is (ADR 0228).
#[must_use]
pub const fn subject_of(kind: SymbolKind) -> AiSubject {
    match (kind.is_type(), kind.is_callable()) {
        (true, _) => AiSubject::Type,
        (_, true) => AiSubject::Body,
        _ if kind.is_container() => AiSubject::Module,
        _ => AiSubject::Declaration,
    }
}

/// The word that goes into the digest for a subject other than a body; a body keeps the digest it
/// had before the subject existed.
#[must_use]
pub const fn subject_word(subject: AiSubject) -> Option<&'static str> {
    match subject {
        AiSubject::Body => None,
        AiSubject::Type => Some(SUBJECT_TYPE),
        AiSubject::Declaration => Some(SUBJECT_DECLARATION),
        AiSubject::Module => Some(SUBJECT_MODULE),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file() -> Vec<String> {
        [
            "class A {",
            "  int x;",
            "  void F() {",
            "    body();",
            "  }",
            "}",
        ]
        .map(str::to_owned)
        .to_vec()
    }

    #[test]
    fn the_subject_follows_the_kind() {
        assert_eq!(subject_of(SymbolKind::Method), AiSubject::Body);
        assert_eq!(subject_of(SymbolKind::Enum), AiSubject::Type);
        assert_eq!(subject_of(SymbolKind::Field), AiSubject::Declaration);
        assert_eq!(subject_of(SymbolKind::Namespace), AiSubject::Module);
        assert_eq!(subject_word(AiSubject::Body), None);
    }

    #[test]
    fn a_short_type_is_sent_whole() {
        let (text, outline) = type_text("class A {}".to_owned(), 100, (&file(), 0, &[1, 2]));
        assert_eq!(text, "class A {}");
        assert!(!outline);
    }

    #[test]
    fn a_long_type_is_sent_as_its_first_line_and_the_first_lines_of_its_members() {
        let (text, outline) = type_text("x".repeat(50), 10, (&file(), 0, &[2, 1, 2]));
        assert_eq!(text, "class A {\n  int x;\n  void F() {");
        assert!(outline);
    }

    #[test]
    fn a_line_outside_the_file_is_left_out() {
        let (text, _) = type_text("x".repeat(50), 10, (&file(), 0, &[99]));
        assert_eq!(text, "class A {");
    }
}
