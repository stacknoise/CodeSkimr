//! The files of a module or a namespace for an AI code review (ADR 0257 point 3).
//!
//! The server decides which files exist: it walks the members of the unit in the newest scan and
//! collects the files they are declared in. The client only chooses from that set, by the number
//! of the file. Every file is read through the reader of the explorer, which does not follow a
//! link out of the root, and is judged on the text that would really be sent: by its name, by its
//! content (the masking of the log) and by whether it looks generated.

use std::collections::BTreeMap;

use codeskimr_application::config::ExplainAi;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{SymbolDetail, SymbolKey};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{FolderPath, RelativePath, SnapshotId, SymbolId, SymbolKind};
use codeskimr_screens::explain_review_text::{
    file_block, looks_generated, name_matches, numbered_lines, path_is_plain, sensitive_patterns,
};

use super::consts::{
    EXPLAIN_FILE_MAX_LINES, FILE_STATUS_GENERATED, FILE_STATUS_INCLUDED, FILE_STATUS_LEFT_OUT,
    LINE_OFFSET, REASON_CONTENT, REASON_NAME, REASON_UNREADABLE, REVIEW_FILE_MAX_BYTES,
    REVIEW_UNIT_MAX_FILES, REVIEW_UNIT_MAX_MEMBERS,
};
use super::explorer::ExplorerPorts;
use crate::redact::redact;

/// Whether a symbol is a unit that has no text of its own and is reviewed by its files.
pub(super) const fn is_unit(kind: SymbolKind) -> bool {
    matches!(kind, SymbolKind::Module | SymbolKind::Namespace)
}

/// Whether a file is sent by default, and why a file is not sent at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum FileStatus {
    /// Sent unless the user unticks it.
    Included,
    /// Looks generated: not sent unless the user ticks it.
    Generated,
    /// Never sent, for this reason.
    LeftOut(&'static str),
}

impl FileStatus {
    /// The word the answer names the status by.
    pub(super) const fn label(self) -> &'static str {
        match self {
            Self::Included => FILE_STATUS_INCLUDED,
            Self::Generated => FILE_STATUS_GENERATED,
            Self::LeftOut(_) => FILE_STATUS_LEFT_OUT,
        }
    }

    /// Why the file is left out, for a file that is.
    pub(super) const fn reason(self) -> Option<&'static str> {
        match self {
            Self::LeftOut(reason) => Some(reason),
            _ => None,
        }
    }

    /// Whether the user may tick the file.
    pub(super) const fn can_be_sent(self) -> bool {
        !matches!(self, Self::LeftOut(_))
    }
}

/// One file of the set of a unit.
#[derive(Debug, Clone)]
pub(super) struct UnitFile {
    /// The number of the file in the set, counted from 0 in the order of the paths.
    pub(super) id: u32,
    /// The path below the root of the project.
    pub(super) path: String,
    /// The language of the file.
    pub(super) language: String,
    /// Whether and why it is sent.
    pub(super) status: FileStatus,
    /// The lines, empty for a file that is left out (its text is dropped at once).
    pub(super) lines: Vec<String>,
}

impl UnitFile {
    /// The text that is sent for the file.
    pub(super) fn block(&self) -> String {
        file_block(&self.path, &self.lines)
    }
}

/// The symbols that make up the unit: a namespace is declared in every file that names it, one
/// symbol each, so the unit is all symbols of the snapshot with its kind and its qualified name.
fn parts_of(
    explorer: &ExplorerPorts,
    snapshot: SnapshotId,
    unit: &SymbolDetail,
) -> Result<Vec<SymbolId>, CodedError> {
    let mut parts: Vec<SymbolId> = explorer
        .outline
        .outline(snapshot)?
        .into_iter()
        .filter(|node| {
            node.kind == unit.symbol.kind && node.qualified_name == unit.symbol.qualified_name
        })
        .map(|node| node.id)
        .collect();
    if !parts.contains(&unit.symbol.id) {
        parts.push(unit.symbol.id);
    }
    Ok(parts)
}

/// The files of the members of `unit`: the members of all its parts and those of the modules and
/// namespaces inside them, each file once, in the order of the paths. A type is not entered: its
/// text is in the file it is declared in.
///
/// # Errors
/// `XPL-503` if the unit has more files than a review offers.
fn member_paths(
    explorer: &ExplorerPorts,
    snapshot: SnapshotId,
    unit: &SymbolDetail,
) -> Result<BTreeMap<String, String>, CodedError> {
    let mut found = BTreeMap::new();
    let mut queue: Vec<SymbolId> = Vec::new();
    for part in parts_of(explorer, snapshot, unit)? {
        let full = explorer.index.symbol(snapshot, &SymbolKey::Id(part))?;
        queue.extend(
            full.iter()
                .flat_map(|full| full.members.iter().map(|m| m.id)),
        );
    }
    let mut visited = 0_usize;
    while let Some(id) = queue.pop() {
        visited += 1;
        if visited > REVIEW_UNIT_MAX_MEMBERS {
            return Err(CodedError::new(ErrorCode::ReviewTooLongToSend));
        }
        let Some(card) = explorer.index.symbol_card(snapshot, id)? else {
            continue;
        };
        found
            .entry(card.path.to_string())
            .or_insert_with(|| card.language.to_string());
        if is_unit(card.symbol.kind) {
            let full = explorer.index.symbol(snapshot, &SymbolKey::Id(id))?;
            queue.extend(
                full.iter()
                    .flat_map(|full| full.members.iter().map(|m| m.id)),
            );
        }
    }
    if found.len() > REVIEW_UNIT_MAX_FILES {
        return Err(CodedError::new(ErrorCode::ReviewTooLongToSend));
    }
    Ok(found)
}

/// The set of the files of `unit`, each read and judged.
///
/// # Errors
/// `XPL-503` if the unit has more files than a review offers; a coded failure of the index.
pub(super) fn unit_files(
    explorer: &ExplorerPorts,
    (root, snapshot): (&FolderPath, SnapshotId),
    (unit, settings): (&SymbolDetail, &ExplainAi),
) -> Result<Vec<UnitFile>, CodedError> {
    let sensitive = sensitive_patterns();
    member_paths(explorer, snapshot, unit)?
        .into_iter()
        .zip(0_u32..)
        .map(|((path, language), id)| {
            let (status, lines) = judge(explorer, root, &path, (&sensitive, settings));
            UnitFile {
                id,
                path,
                language,
                status,
                lines,
            }
        })
        .map(Ok)
        .collect()
}

/// Reads the file `path` and says whether it is sent. A file that is left out keeps no text.
fn judge(
    explorer: &ExplorerPorts,
    root: &FolderPath,
    path: &str,
    (sensitive, settings): (&[&str], &ExplainAi),
) -> (FileStatus, Vec<String>) {
    let Ok(relative) = RelativePath::new(path) else {
        return (FileStatus::LeftOut(REASON_UNREADABLE), Vec::new());
    };
    if !path_is_plain(path) {
        return (FileStatus::LeftOut(REASON_UNREADABLE), Vec::new());
    }
    if name_matches(path, sensitive) {
        return (FileStatus::LeftOut(REASON_NAME), Vec::new());
    }
    let Some(lines) = read_lines(explorer, root, &relative) else {
        return (FileStatus::LeftOut(REASON_UNREADABLE), Vec::new());
    };
    if holds_secret(path, &lines) {
        return (FileStatus::LeftOut(REASON_CONTENT), Vec::new());
    }
    let markers = (
        settings.review_generated_markers.as_slice(),
        settings.review_generated_suffixes.as_slice(),
    );
    if looks_generated(path, &lines, markers) {
        return (FileStatus::Generated, lines);
    }
    (FileStatus::Included, lines)
}

/// All lines of the file as it is now, or `None` if it cannot be read (it is gone, it is no
/// regular file inside the root, or it is too big).
fn read_lines(
    explorer: &ExplorerPorts,
    root: &FolderPath,
    path: &RelativePath,
) -> Option<Vec<String>> {
    let excerpt = explorer
        .text
        .excerpt(
            root,
            path,
            (LINE_OFFSET, EXPLAIN_FILE_MAX_LINES),
            (EXPLAIN_FILE_MAX_LINES, REVIEW_FILE_MAX_BYTES),
        )
        .ok()?;
    (!excerpt.truncated).then_some(excerpt.lines)
}

/// Whether the masking of the log would change `text` (ADR 0187 point 8).
pub(super) fn holds_secret_text(text: &str) -> bool {
    redact(text) != text
}

/// Whether the text of the file, as it is sent, is one that the masking of the log would change
/// (ADR 0187 point 8). The plain lines and the numbered ones are both looked at.
pub(super) fn holds_secret(path: &str, lines: &[String]) -> bool {
    let plain = lines.join(super::consts::LINE_JOIN);
    redact(&plain) != plain
        || {
            let sent = file_block(path, lines);
            redact(&sent) != sent
        }
        || {
            let numbered = numbered_lines(lines, LINE_OFFSET);
            redact(&numbered) != numbered
        }
}
