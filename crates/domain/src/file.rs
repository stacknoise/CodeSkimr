//! Source files of a snapshot.

use crate::consts::PATH_SEPARATOR;
use crate::snapshot::SnapshotId;
use crate::vocabulary::{id_type, text_type};

id_type!(
    /// Identifies a file within a snapshot.
    FileId
);
text_type!(
    /// Path of a file relative to the project root, with forward slashes.
    RelativePath
);
text_type!(
    /// Id of a language pack, such as the folder name under `languages/`.
    LanguageId
);
text_type!(
    /// Hash of the file content, used to skip unchanged files.
    ContentHash
);

impl RelativePath {
    /// This path below `folder` (`a.rs` in `cli` is `cli/a.rs`); `None` if the joined text would
    /// be empty, which two non-empty paths never give.
    #[must_use]
    pub fn in_folder(&self, folder: &Self) -> Option<Self> {
        let mut joined = folder.as_str().to_owned();
        joined.push(PATH_SEPARATOR);
        joined.push_str(self.as_str());
        Self::new(joined).ok()
    }

    /// Whether this path lies below `folder` (`cli/a.rs` is below `cli`, `client/a.rs` is not).
    #[must_use]
    pub fn is_below(&self, folder: &Self) -> bool {
        self.as_str()
            .strip_prefix(folder.as_str())
            .is_some_and(|rest| rest.starts_with(PATH_SEPARATOR))
    }
}

/// Lines of code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Loc(pub u32);

/// A source file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFile {
    /// Identity.
    pub id: FileId,
    /// Owning snapshot.
    pub snapshot: SnapshotId,
    /// Path inside the project.
    pub path: RelativePath,
    /// Language of the file.
    pub language: LanguageId,
    /// Hash of the content.
    pub content_hash: ContentHash,
    /// Lines of code.
    pub loc: Loc,
    /// The places where the parser read the file with syntax errors (`PRS-103`), in the order of
    /// the file and cut at a limit; empty for a file without errors. Symbols and usages after an
    /// error may be missing.
    pub syntax_problems: Vec<SyntaxProblem>,
    /// Whether the file was read as Windows-1252 because it is neither UTF-8 nor UTF-16
    /// (`PRS-105`); its columns are bytes of the decoded text (ADR 0214).
    pub legacy_text: bool,
}

impl SourceFile {
    /// Whether the parser read the file with syntax errors (`PRS-103`).
    #[must_use]
    pub fn has_syntax_errors(&self) -> bool {
        !self.syntax_problems.is_empty()
    }
}

/// What kind of problem the parser found at a place of a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyntaxProblemKind {
    /// Text that no rule of the grammar fits (an `ERROR` node of the syntax tree).
    Unexpected,
    /// A token the grammar expects and the file lacks (a `MISSING` node).
    Missing,
}

/// One syntax problem of a file: where it is, what the parser expected or met, and the line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntaxProblem {
    /// Whether text is unexpected or a token is missing.
    pub kind: SyntaxProblemKind,
    /// Line of the problem, zero-based as symbol spans are.
    pub line: u32,
    /// Column of the problem in bytes within its line, zero-based.
    pub column: u32,
    /// For a missing token the kind of the token the grammar expects (`;`, `)`, `identifier`); for
    /// unexpected text the start of that text, cut at the end of its line.
    pub detail: String,
    /// The line of the file that holds the problem, without its line break and cut at a limit.
    pub snippet: String,
}
