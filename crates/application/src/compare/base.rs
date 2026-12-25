//! The base of "change since" chosen by a tag, a commit or a branch (ADR 0263, package 1b).
//!
//! Every scan of the log knows the commit, branch and tag it read. A name that matches a scan of
//! the retained history gives the snapshot of that scan, and the comparison of ADR 0097 takes it
//! as its base. A name no scan matches is not guessed: the answer says so and the caller can scan
//! that state first.

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{CommitHash, ProjectId, RefLabel};
use serde::{Deserialize, Serialize};

use crate::consts::{BASE_COMMIT_MIN_CHARS, COMPARE_SCHEMA};
use crate::error::CodedError;
use crate::ports::{CodeIndex, ScanEntry};

/// What the name of a base names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BaseKind {
    /// A tag that pointed at the commit of a scan.
    Tag,
    /// A commit, whole or the start of its hash.
    Commit,
    /// A branch a scan was made on.
    Branch,
    /// The name of a release (ADR 0290).
    Release,
}

/// The snapshot a base name stands for, with what the matching scan knew.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BaseAnswer {
    /// Version of this format.
    pub schema: u32,
    /// The snapshot to compare against; the `base` of `scans.compare`.
    pub snapshot: u64,
    /// The scan that matched.
    pub scan: u64,
    /// When that scan ended, in seconds since the epoch.
    pub created: i64,
    /// The commit of that scan.
    pub commit: Option<String>,
    /// The branch of that scan.
    pub branch: Option<String>,
    /// The tag of that scan.
    pub tag: Option<String>,
}

fn matches(row: &ScanEntry, kind: BaseKind, name: &str) -> bool {
    match kind {
        BaseKind::Tag => row.refs.tag.as_ref().map(RefLabel::as_str) == Some(name),
        BaseKind::Branch => row.refs.branch.as_ref().map(RefLabel::as_str) == Some(name),
        BaseKind::Release => row.release.as_deref() == Some(name),
        BaseKind::Commit => row
            .commit
            .as_ref()
            .is_some_and(|commit| commit.to_string().starts_with(&name.to_lowercase())),
    }
}

fn answer(row: &ScanEntry) -> BaseAnswer {
    BaseAnswer {
        schema: COMPARE_SCHEMA,
        snapshot: row.snapshot.get(),
        scan: row.scan,
        created: row.created.0,
        commit: row.commit.as_ref().map(CommitHash::to_string),
        branch: row.refs.branch.as_ref().map(RefLabel::to_string),
        tag: row.refs.tag.as_ref().map(RefLabel::to_string),
    }
}

/// The snapshot of the newest scan of `project` whose tag, branch or commit is `name`.
///
/// A commit is given whole or as the start of its hash of at least
/// [`BASE_COMMIT_MIN_CHARS`] characters; a start that fits several commits is ambiguous.
///
/// # Errors
/// `CMP-403` if no retained scan matches, `CMP-404` if a commit start fits several commits, or
/// the code of the port that reads the scan log.
pub fn resolve_base(
    index: &dyn CodeIndex,
    project: ProjectId,
    (kind, name): (BaseKind, &str),
) -> Result<BaseAnswer, CodedError> {
    let name = name.trim();
    if name.is_empty() || (kind == BaseKind::Commit && name.chars().count() < BASE_COMMIT_MIN_CHARS)
    {
        return Err(CodedError::new(ErrorCode::BaseNotFound));
    }
    let history = index.scan_history(project)?;
    let mut found = history.iter().filter(|row| matches(row, kind, name));
    let newest = found
        .next()
        .ok_or_else(|| CodedError::new(ErrorCode::BaseNotFound))?;
    if kind == BaseKind::Commit && found.any(|row| row.commit != newest.commit) {
        return Err(CodedError::new(ErrorCode::BaseAmbiguous));
    }
    Ok(answer(newest))
}
