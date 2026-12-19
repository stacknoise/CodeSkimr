//! The files of a module or a namespace for an AI code review (ADR 0257 point 3).
//!
//! The server decides which files exist: it walks the members of the unit in the newest scan and
//! collects the files they are declared in. The client only chooses from that set, by the number
//! of the file. Every file is read through the reader of the explorer, which does not follow a
//! link out of the root, and is judged on the text that would really be sent: by its name, by its
//! content (the masking of the log) and by whether it looks generated.

use std::collections::BTreeMap;

use crate::explain_pseudocode::numbered;
use crate::explain_review_text::{
    file_block, looks_generated, name_matches, path_is_plain, sensitive_patterns,
};
use codeskimr_application::config::ExplainAi;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{SymbolDetail, SymbolKey};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{FolderPath, LINE_OFFSET, RelativePath, SnapshotId, SymbolId, SymbolKind};

use crate::consts::{
    EXPLAIN_FILE_MAX_LINES, FILE_STATUS_GENERATED, FILE_STATUS_INCLUDED, FILE_STATUS_LEFT_OUT,
    LINE_JOIN, REASON_CONTENT, REASON_NAME, REASON_UNREADABLE, REVIEW_FILE_MAX_BYTES,
    REVIEW_UNIT_MAX_FILES, REVIEW_UNIT_MAX_MEMBERS,
};
use crate::review_ai_ports::{Redactor, ReviewAiPorts};

/// Whether a symbol is a unit that has no text of its own and is reviewed by its files.
pub(crate) const fn is_unit(kind: SymbolKind) -> bool {
    matches!(kind, SymbolKind::Module | SymbolKind::Namespace)
}

/// Whether a file is sent by default, and why a file is not sent at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FileStatus {
    /// Sent unless the user unticks it.
    Included,
    /// Looks generated: not sent unless the user ticks it.
    Generated,
    /// Never sent, for this reason.
    LeftOut(&'static str),
}

impl FileStatus {
    /// The word the answer names the status by.
    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Included => FILE_STATUS_INCLUDED,
            Self::Generated => FILE_STATUS_GENERATED,
            Self::LeftOut(_) => FILE_STATUS_LEFT_OUT,
        }
    }

    /// Why the file is left out, for a file that is.
    pub(crate) const fn reason(self) -> Option<&'static str> {
        match self {
            Self::LeftOut(reason) => Some(reason),
            _ => None,
        }
    }

    /// Whether the user may tick the file.
    pub(crate) const fn can_be_sent(self) -> bool {
        !matches!(self, Self::LeftOut(_))
    }
}

/// One file of the set of a unit.
#[derive(Debug, Clone)]
pub(crate) struct UnitFile {
    /// The number of the file in the set, counted from 0 in the order of the paths.
    pub(crate) id: u32,
    /// The path below the root of the project.
    pub(crate) path: String,
    /// The language of the file.
    pub(crate) language: String,
    /// Whether and why it is sent.
    pub(crate) status: FileStatus,
    /// The lines, empty for a file that is left out (its text is dropped at once).
    pub(crate) lines: Vec<String>,
}

impl UnitFile {
    /// The text that is sent for the file.
    pub(crate) fn block(&self) -> String {
        file_block(&self.path, &self.lines)
    }
}

/// The symbols that make up the unit: a namespace is declared in every file that names it, one
/// symbol each, so the unit is all symbols of the snapshot with its kind and its qualified name.
fn parts_of(
    ports: &ReviewAiPorts,
    snapshot: SnapshotId,
    unit: &SymbolDetail,
) -> Result<Vec<SymbolId>, CodedError> {
    let mut ids: Vec<SymbolId> = ports
        .outline
        .outline(snapshot)?
        .into_iter()
        .filter(|node| {
            node.kind == unit.symbol.kind && node.qualified_name == unit.symbol.qualified_name
        })
        .map(|node| node.id)
        .collect();
    if !ids.contains(&unit.symbol.id) {
        ids.push(unit.symbol.id);
    }
    Ok(ids)
}

/// The files of the members of `unit`: the members of all its parts and those of the modules and
/// namespaces inside them, each file once, in the order of the paths. A type is not entered: its
/// text is in the file it is declared in.
///
/// # Errors
/// `XPL-503` if the unit has more files than a review offers.
fn member_paths(
    ports: &ReviewAiPorts,
    snapshot: SnapshotId,
    unit: &SymbolDetail,
) -> Result<BTreeMap<String, String>, CodedError> {
    let mut found = BTreeMap::new();
    let mut queue: Vec<SymbolId> = Vec::new();
    for part in parts_of(ports, snapshot, unit)? {
        let full = ports.index.symbol(snapshot, &SymbolKey::Id(part))?;
        queue.extend(
            full.iter()
                .flat_map(|full| full.members.iter().map(|m| m.id)),
        );
    }
    let mut visited = usize::default();
    while let Some(id) = queue.pop() {
        visited += 1;
        if visited > REVIEW_UNIT_MAX_MEMBERS {
            return Err(CodedError::new(ErrorCode::ReviewTooLongToSend));
        }
        let Some(card) = ports.index.symbol_card(snapshot, id)? else {
            continue;
        };
        found
            .entry(card.path.to_string())
            .or_insert_with(|| card.language.to_string());
        if is_unit(card.symbol.kind) {
            let full = ports.index.symbol(snapshot, &SymbolKey::Id(id))?;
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
pub(crate) fn unit_files(
    ports: &ReviewAiPorts,
    (root, snapshot): (&FolderPath, SnapshotId),
    (unit, settings): (&SymbolDetail, &ExplainAi),
) -> Result<Vec<UnitFile>, CodedError> {
    let sensitive = sensitive_patterns();
    member_paths(ports, snapshot, unit)?
        .into_iter()
        .zip(u32::default()..)
        .map(|((path, language), id)| {
            let (status, lines) = judge(ports, root, &path, (&sensitive, settings));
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
    ports: &ReviewAiPorts,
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
    let Some(lines) = read_lines(ports, root, &relative) else {
        return (FileStatus::LeftOut(REASON_UNREADABLE), Vec::new());
    };
    if holds_secret(ports.redact, path, &lines) {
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
    ports: &ReviewAiPorts,
    root: &FolderPath,
    path: &RelativePath,
) -> Option<Vec<String>> {
    let excerpt = ports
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
pub(crate) fn holds_secret_text(redact: Redactor, text: &str) -> bool {
    redact(text) != text
}

/// Whether the text of the file, as it is sent, is one that the masking of the log would change
/// (ADR 0187 point 8). The plain lines and the numbered ones are both looked at.
pub(crate) fn holds_secret(redact: Redactor, path: &str, lines: &[String]) -> bool {
    let plain = lines.join(LINE_JOIN);
    let sent = file_block(path, lines);
    let numbered = numbered(lines, LINE_OFFSET);
    [plain, sent, numbered]
        .iter()
        .any(|text| holds_secret_text(redact, text))
}
