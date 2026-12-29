//! The list of the kept snapshots of a project (ADR 0155, decision 7): `snapshots.list`,
//! `codeskimr snapshots` and the MCP tool `list_snapshots` give this one answer.
//!
//! The scan log has one row for every scan; a snapshot is what the rows share. This module folds
//! the rows of the retained history into one entry per snapshot: the facts of the scan that wrote
//! it, the scans that confirmed it since and the languages of its files.

use codeskimr_domain::{CommitHash, ProjectId, RefLabel, SnapshotId};
use serde::Serialize;

use super::wire::StepOut;
use crate::consts::COMPARE_SCHEMA;
use crate::error::CodedError;
use crate::ports::{CodeIndex, LanguageShare, ScanEntry};

/// The share of one language in a snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SnapshotLanguageOut {
    /// The language.
    pub language: String,
    /// Number of its files.
    pub files: u32,
    /// Lines of code of its files.
    pub loc: u32,
    /// Number of symbols declared in its files.
    pub symbols: u32,
}

impl From<&LanguageShare> for SnapshotLanguageOut {
    fn from(share: &LanguageShare) -> Self {
        Self {
            language: share.language.as_str().to_owned(),
            files: share.files,
            loc: share.loc,
            symbols: share.symbols,
        }
    }
}

/// One kept snapshot, with the scan that wrote it and the scans that confirmed it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SnapshotOut {
    /// Id of the snapshot; two of them can be compared (`scans.compare` takes it as `base` or
    /// `target`).
    pub snapshot: u64,
    /// The scan that wrote the snapshot.
    pub scan: u64,
    /// When the scan that wrote the snapshot ended, in seconds since the epoch.
    pub created: i64,
    /// Commit of that scan, if the source is a Git repository.
    pub commit: Option<String>,
    /// Branch of that scan, if the source is a Git repository on a branch (ADR 0263).
    pub branch: Option<String>,
    /// Tag that points at the commit of that scan, if there is one (ADR 0263).
    pub tag: Option<String>,
    /// `full` or `incremental`: the kind of the scan that wrote the snapshot.
    pub mode: &'static str,
    /// Number of files of the snapshot.
    pub files: u32,
    /// Number of symbols of the snapshot.
    pub symbols: u32,
    /// Files the scan that wrote the snapshot changed against the previous one; `None` for the
    /// first snapshot and for one written before this was stored.
    pub files_changed: Option<u32>,
    /// Wall time of the scan that wrote the snapshot in milliseconds; `None` for a snapshot
    /// written before the time was stored.
    pub duration_ms: Option<u64>,
    /// The version of the program that wrote the snapshot; `None` for one stored before it was
    /// kept.
    pub program_version: Option<String>,
    /// How many scans that are still in the scan log found nothing changed and so confirmed the
    /// snapshot.
    pub confirmed: u32,
    /// When the newest of those scans ended; `None` if no scan confirmed the snapshot.
    pub last_confirmed: Option<i64>,
    /// The ids of the scans of the scan log that wrote or confirmed the snapshot, newest first.
    pub scans: Vec<u64>,
    /// How long each step of writing the snapshot took, in the order of the write.
    pub steps: Vec<StepOut>,
    /// The languages of the files of the snapshot, the one with most lines first.
    pub languages: Vec<SnapshotLanguageOut>,
    /// The snapshot is a base scan, kept apart from the history (ADR 0305); sent only when true.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub base: bool,
}

/// The kept snapshots of a project (`snapshots.list`, `codeskimr snapshots`, `list_snapshots`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SnapshotListAnswer {
    /// Version of this format.
    pub schema: u32,
    /// The kept snapshots, newest first.
    pub snapshots: Vec<SnapshotOut>,
}

/// The rows of the scan log that name one snapshot, newest first.
struct Rows<'a> {
    id: SnapshotId,
    rows: Vec<&'a ScanEntry>,
}

impl Rows<'_> {
    /// The row of the scan that wrote the snapshot: the oldest one, which the log never drops.
    fn writer(&self) -> Option<&ScanEntry> {
        self.rows.iter().copied().min_by_key(|row| row.scan)
    }
}

/// Groups the rows of `history` (newest first) by snapshot, in the order the snapshots first show.
fn by_snapshot(history: &[ScanEntry]) -> Vec<Rows<'_>> {
    let mut groups: Vec<Rows<'_>> = Vec::new();
    for row in history {
        match groups.iter_mut().find(|group| group.id == row.snapshot) {
            Some(group) => group.rows.push(row),
            None => groups.push(Rows {
                id: row.snapshot,
                rows: vec![row],
            }),
        }
    }
    groups
}

fn snapshot_out(rows: &Rows<'_>, writer: &ScanEntry, languages: &[LanguageShare]) -> SnapshotOut {
    let confirming: Vec<&&ScanEntry> = rows
        .rows
        .iter()
        .filter(|row| row.scan != writer.scan)
        .collect();
    SnapshotOut {
        snapshot: writer.snapshot.get(),
        scan: writer.scan,
        created: writer.created.0,
        commit: writer.commit.as_ref().map(CommitHash::to_string),
        branch: writer.refs.branch.as_ref().map(RefLabel::to_string),
        tag: writer.refs.tag.as_ref().map(RefLabel::to_string),
        mode: writer.mode.label(),
        files: writer.files,
        symbols: writer.symbols,
        files_changed: writer.files_changed,
        duration_ms: writer.duration_ms,
        program_version: writer.program_version.clone(),
        confirmed: u32::try_from(confirming.len()).unwrap_or(u32::MAX),
        last_confirmed: confirming.first().map(|row| row.created.0),
        scans: rows.rows.iter().map(|row| row.scan).collect(),
        steps: writer.steps.iter().map(StepOut::from).collect(),
        languages: languages.iter().map(SnapshotLanguageOut::from).collect(),
        base: writer.base_scan,
    }
}

/// The kept snapshots of `project`, newest first, with their languages.
///
/// # Errors
/// A coded failure of the `STO` group, from the port that reads the scan log or the files.
pub fn snapshot_list(
    index: &dyn CodeIndex,
    project: ProjectId,
) -> Result<SnapshotListAnswer, CodedError> {
    let history = index.scan_history(project)?;
    let mut snapshots = Vec::new();
    for rows in by_snapshot(&history) {
        if let Some(writer) = rows.writer() {
            let languages = index.snapshot_languages(rows.id)?;
            snapshots.push(snapshot_out(&rows, writer, &languages));
        }
    }
    Ok(SnapshotListAnswer {
        schema: COMPARE_SCHEMA,
        snapshots,
    })
}
