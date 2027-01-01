//! The code of an item of a review, before and after (ADR 0291, working mode): the lines of the
//! symbol or the file at the commit of the base and at the commit of the newest target, side by
//! side. It only works for a Git project whose scans know their commit, because only then the old
//! text can be read again (the snapshots hold hashes, no source text).
//!
//! The text is source text: whoever calls this needs `Permission::ReadSource`, and the lines must
//! not go into a log or an error.

use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{
    CommitHash, FolderPath, ItemTarget, LineDiff, Project, ProjectId, ProjectSource, QualifiedName,
    RelativePath, ReviewScope, SnapshotId, diff_lines,
};

use crate::consts::{
    CODE_FIRST_LINE as FIRST_LINE, CODE_MAX_BYTES, CODE_MAX_LINE_BYTES, CODE_MAX_LINES,
};
use crate::error::CodedError;
use crate::ports::{CodeIndex, Excerpt, ScanEntry, SourceAtCommit, SourceRoots, SymbolKey};

/// What the code of an item is read with.
#[derive(Clone, Copy)]
pub struct CodeReads<'a> {
    /// The symbols and the scans of a project.
    pub index: &'a dyn CodeIndex,
    /// Where the code of a project is.
    pub roots: &'a dyn SourceRoots,
    /// The lines of a file at a commit.
    pub at: &'a dyn SourceAtCommit,
    /// Scans that are no part of the history of the project, such as the states of a work
    /// (ADR 0315); their commits are looked up first.
    pub states: &'a [ScanEntry],
}

/// Why the code cannot be shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unavailable {
    /// The project is a folder, not a Git repository: the old text cannot be read again.
    NotGit,
    /// The base or the newest target was scanned without a commit.
    NoCommit,
    /// The clone is not there, or neither the old nor the new text could be found in it.
    NoCode,
}

/// One side of the code: where it stands and its lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeSide {
    /// The file.
    pub path: RelativePath,
    /// The line of the file the first line of `lines` is, counted from 1.
    pub first_line: u32,
    /// The lines without line ends.
    pub lines: Vec<String>,
    /// Whether the side was cut at the limit.
    pub truncated: bool,
}

/// The code before and after. A side is missing where the symbol or the file did not exist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeDiff {
    /// The code at the commit of the base.
    pub old: Option<CodeSide>,
    /// The code at the commit of the newest target.
    pub new: Option<CodeSide>,
    /// The rows of the difference.
    pub diff: LineDiff,
}

/// What `code_diff` found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodeAnswer {
    /// The code before and after.
    Diff(CodeDiff),
    /// Why there is none.
    Unavailable(Unavailable),
}

/// Where the code of an item stands in one snapshot: the file and the lines.
struct Place {
    path: RelativePath,
    range: (u32, u32),
}

/// The commit a scan of `snapshot` saw, if any scan of it has one.
fn commit_of(
    reads: &CodeReads<'_>,
    project: ProjectId,
    snapshot: SnapshotId,
) -> Result<Option<CommitHash>, CodedError> {
    let of_snapshot = |entry: &&ScanEntry| entry.snapshot == snapshot;
    if let Some(commit) = reads
        .states
        .iter()
        .filter(of_snapshot)
        .find_map(|entry| entry.commit.clone())
    {
        return Ok(Some(commit));
    }
    Ok(reads
        .index
        .scan_history(project)?
        .into_iter()
        .filter(|entry| entry.snapshot == snapshot)
        .find_map(|entry| entry.commit))
}

/// The place of a symbol in `snapshot`, `None` if the snapshot has no such symbol.
fn symbol_place(
    index: &dyn CodeIndex,
    snapshot: SnapshotId,
    name: &QualifiedName,
) -> Result<Option<Place>, CodedError> {
    let found = index.symbol(snapshot, &SymbolKey::Qualified(name.clone()))?;
    Ok(found.map(|detail| Place {
        path: detail.path,
        range: (
            detail.symbol.span.start().line + FIRST_LINE,
            detail.symbol.span.end().line + FIRST_LINE,
        ),
    }))
}

/// The place of the code of `target` in `snapshot`.
fn place_of(
    index: &dyn CodeIndex,
    snapshot: SnapshotId,
    target: &ItemTarget,
) -> Result<Option<Place>, CodedError> {
    match target {
        ItemTarget::Symbol(symbol) => symbol_place(index, snapshot, &symbol.name),
        ItemTarget::File(path) => Ok(Some(Place {
            path: path.clone(),
            range: (FIRST_LINE, CODE_MAX_LINES),
        })),
    }
}

/// The lines with none longer than the limit (cut at a character, never inside one), and whether
/// one was cut.
fn cut_long_lines(lines: Vec<String>) -> (Vec<String>, bool) {
    let mut cut = false;
    let kept = lines
        .into_iter()
        .map(|mut line| {
            if line.len() > CODE_MAX_LINE_BYTES {
                let end = (0..=CODE_MAX_LINE_BYTES)
                    .rev()
                    .find(|at| line.is_char_boundary(*at))
                    .unwrap_or(0);
                line.truncate(end);
                cut = true;
            }
            line
        })
        .collect();
    (kept, cut)
}

/// The lines of a place at a commit; `None` if the file is not there (the symbol or file is new
/// or gone), a failure of another kind (too large) is the answer.
fn side_at(
    reads: &CodeReads<'_>,
    at: (&FolderPath, &CommitHash),
    place: Option<Place>,
) -> Result<Option<CodeSide>, CodedError> {
    let Some(place) = place else {
        return Ok(None);
    };
    let limits = (CODE_MAX_LINES, CODE_MAX_BYTES);
    match reads.at.excerpt_at(at, &place.path, place.range, limits) {
        Ok(Excerpt { lines, truncated }) => {
            let (lines, cut) = cut_long_lines(lines);
            Ok(Some(CodeSide {
                path: place.path,
                first_line: place.range.0,
                lines,
                truncated: truncated || cut,
            }))
        }
        Err(error) if error.code() == ErrorCode::SourcePathNotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// The two commits the code is read at: of the base and of the newest target.
fn commits_of(
    reads: &CodeReads<'_>,
    project: ProjectId,
    scope: &ReviewScope,
) -> Result<Option<(CommitHash, CommitHash)>, CodedError> {
    let Some(newest) = scope.targets.last() else {
        return Ok(None);
    };
    let old = commit_of(reads, project, scope.base)?;
    let new = commit_of(reads, project, *newest)?;
    Ok(old.zip(new))
}

/// The code of `target` at the commit of the base and at the commit of the newest target of
/// `scope`, with the difference of the lines.
///
/// # Errors
/// A coded failure of the reads, `SRC-501` if a file is larger than `CODE_MAX_BYTES`.
pub fn code_diff(
    reads: &CodeReads<'_>,
    project: &Project,
    scope: &ReviewScope,
    target: &ItemTarget,
) -> Result<CodeAnswer, CodedError> {
    if !matches!(project.source, ProjectSource::Git { .. }) {
        return Ok(CodeAnswer::Unavailable(Unavailable::NotGit));
    }
    let (Some(root), Some(newest)) = (reads.roots.root_of(project), scope.targets.last()) else {
        return Ok(CodeAnswer::Unavailable(Unavailable::NoCode));
    };
    let Some((old_commit, new_commit)) = commits_of(reads, project.id, scope)? else {
        return Ok(CodeAnswer::Unavailable(Unavailable::NoCommit));
    };
    let old_place = place_of(reads.index, scope.base, target)?;
    let new_place = place_of(reads.index, *newest, target)?;
    let old = side_at(reads, (&root.code, &old_commit), old_place)?;
    let new = side_at(reads, (&root.code, &new_commit), new_place)?;
    if old.is_none() && new.is_none() {
        return Ok(CodeAnswer::Unavailable(Unavailable::NoCode));
    }
    let lines = |side: &Option<CodeSide>| side.as_ref().map(|each| each.lines.clone());
    let diff = diff_lines(
        &lines(&old).unwrap_or_default(),
        &lines(&new).unwrap_or_default(),
        false,
    );
    Ok(CodeAnswer::Diff(CodeDiff { old, new, diff }))
}
