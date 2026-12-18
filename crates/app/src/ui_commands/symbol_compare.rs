//! The command behind the screen "Compare" (ADR 0154): the code of two symbols, or of two places
//! of a project, side by side with the lines that differ. A side is a symbol of the newest scan or
//! a place (file and lines), because a finding of the convention check names a place. The text is
//! read from the project folder as it is now, so the command needs `read_source`.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{SimilarityIndex, SymbolDetail, SymbolKey};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    DiffRow, FolderPath, Permission, Principal, Project, ProjectId, QualifiedName, RelativePath,
    RowKind, SymbolId, diff_lines, similarity_percent,
};
use serde::{Deserialize, Serialize};

use super::consts::{
    LINE_OFFSET, ROW_ADDED, ROW_CHANGED, ROW_EQUAL, ROW_REMOVED, SOURCE_MAX_BYTES, SYMBOLS_COMPARE,
    SYMBOLS_COMPARE_DESCRIPTION, SYMBOLS_COMPARE_TITLE,
};
use super::explorer::ExplorerPorts;
use super::source::{TokenOut, token_outs};
use super::symbol::MetricRow;
use crate::project_roots::ProjectRoots;

/// One side of the comparison: a symbol of the newest scan, or a place in a file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum SideInput {
    /// A symbol, a type or a member.
    Symbol {
        /// Id of the symbol.
        symbol: u64,
    },
    /// A symbol by its qualified name; the first one with that name if several have it.
    Name {
        /// The qualified name.
        name: String,
    },
    /// The lines of a file, counted from 1 and including both ends.
    Place {
        /// Path of the file, relative to the project folder.
        path: String,
        /// First line.
        first_line: u32,
        /// Last line.
        last_line: u32,
    },
}

/// The input of `symbols.compare`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CompareSymbolsInput {
    /// Id of the project; both sides belong to it.
    pub project: u64,
    /// The left side.
    pub left: SideInput,
    /// The right side.
    pub right: SideInput,
    /// Whether lines that differ only in white space count as equal.
    #[serde(default)]
    pub ignore_whitespace: bool,
}

/// One side of the answer.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SideOut {
    /// Id of the symbol, `None` for a place.
    pub symbol: Option<u64>,
    /// Qualified name, `None` for a place.
    pub name: Option<String>,
    /// Kind label, `None` for a place.
    pub kind: Option<&'static str>,
    /// Path of the file.
    pub path: String,
    /// Id of the language pack, `None` for a place.
    pub language: Option<String>,
    /// First line, counted from 1.
    pub first_line: u32,
    /// Last line, counted from 1.
    pub last_line: u32,
    /// The lines from `first_line` on, without line ends.
    pub lines: Vec<String>,
    /// The runs of `lines` that have a colour.
    pub tokens: Vec<TokenOut>,
    /// Measured values; none for a place.
    pub metrics: Vec<MetricRow>,
    /// Whether the file changed since the scan, so that the lines may not fit the symbol any
    /// more; `None` if that cannot be told (ADR 0214).
    pub stale: Option<bool>,
}

impl SideOut {
    /// Takes over what is known of the symbol of a side; a place has none.
    fn take_symbol(&mut self, symbol: Option<LocatedSymbol>) {
        if let Some((id, name, kind, language, metrics)) = symbol {
            self.symbol = Some(id.get());
            self.name = Some(name);
            self.kind = Some(kind);
            self.language = Some(language);
            self.metrics = metrics;
        }
    }
}

/// One row of the side-by-side view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct RowOut {
    /// `equal`, `removed`, `added` or `changed`.
    pub kind: &'static str,
    /// Index into the lines of the left side.
    pub left: Option<usize>,
    /// Index into the lines of the right side.
    pub right: Option<usize>,
}

/// The answer of `symbols.compare`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CompareSymbolsOut {
    /// The left side.
    pub left: SideOut,
    /// The right side.
    pub right: SideOut,
    /// Similarity of the two symbols in whole percent, the measure of `CHK-102`; `None` unless
    /// both sides are symbols with stored fingerprints.
    pub similarity_percent: Option<u32>,
    /// The rows in the order of the text; empty if `rows_skipped`.
    pub rows: Vec<RowOut>,
    /// A side is longer than `compare.max_lines`, so the lines are not compared one by one.
    pub rows_skipped: bool,
    /// Rows with a line on the left only.
    pub removed: usize,
    /// Rows with a line on the right only.
    pub added: usize,
    /// Rows with different lines on both sides.
    pub changed: usize,
}

/// What the command reads.
pub struct SymbolComparePorts {
    pub(super) explorer: Arc<ExplorerPorts>,
    pub(super) similarity: Arc<dyn SimilarityIndex>,
    /// `compare.max_lines`.
    pub(super) max_lines: u32,
}

/// A side before its text is read.
/// What is known of the symbol of a side: id, qualified name, kind, language and figures.
type LocatedSymbol = (SymbolId, String, &'static str, String, Vec<MetricRow>);

struct Located {
    symbol: Option<LocatedSymbol>,
    path: RelativePath,
    range: (u32, u32),
}

/// The code of two symbols or places side by side.
pub struct SymbolCompare {
    pub(super) ports: Arc<SymbolComparePorts>,
}

impl Command for SymbolCompare {
    type Input = CompareSymbolsInput;
    type Output = CompareSymbolsOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(SYMBOLS_COMPARE),
        title_key: SYMBOLS_COMPARE_TITLE,
        description_key: SYMBOLS_COMPARE_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::ReadSource,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<CompareSymbolsOut, CodedError> {
        self.answer(*request.principal, &request.input)
    }
}

impl SymbolCompare {
    /// The answer of the command; the console asks it without a request of the registry.
    pub(super) fn answer(
        &self,
        principal: Principal,
        input: &CompareSymbolsInput,
    ) -> Result<CompareSymbolsOut, CodedError> {
        access::require(&principal, Permission::ReadSource)?;
        let ports = &self.ports;
        let project = ports
            .explorer
            .projects
            .project(ProjectId::new(input.project))?;
        let root = folder_of(&ports.explorer.roots, &project)?;
        let snapshot = ports.explorer.newest(input.project)?.id;
        let left = self.locate(snapshot, &input.left)?;
        let right = self.locate(snapshot, &input.right)?;
        if same_side(&left, &right) {
            return Err(CodedError::new(ErrorCode::SymbolComparedWithItself));
        }
        let similarity = self.similarity_of(snapshot, &left, &right)?;
        let (left, right) = (
            self.read(&root, snapshot, left)?,
            self.read(&root, snapshot, right)?,
        );
        Ok(assemble(
            left,
            right,
            similarity,
            ports.max_lines,
            input.ignore_whitespace,
        ))
    }
}

/// A symbol of the newest scan with its figures.
fn located_symbol(detail: &SymbolDetail) -> Located {
    let span = &detail.symbol.span;
    let metrics = detail
        .metrics
        .iter()
        .map(|metric| MetricRow {
            kind: metric.kind.label(),
            value: metric.value.get(),
            rating: None,
        })
        .collect();
    Located {
        symbol: Some((
            detail.symbol.id,
            detail.symbol.qualified_name.to_string(),
            detail.symbol.kind.label(),
            detail.language.to_string(),
            metrics,
        )),
        path: detail.path.clone(),
        range: (
            span.start().line + LINE_OFFSET,
            span.end().line + LINE_OFFSET,
        ),
    }
}

/// Whether both sides name the same symbol or the same lines.
fn same_side(left: &Located, right: &Located) -> bool {
    left.path == right.path && left.range == right.range
}

/// The folder of the project: its own, or for a Git source the clone of the last fetch.
fn folder_of(roots: &ProjectRoots, project: &Project) -> Result<FolderPath, CodedError> {
    roots
        .of(&project.source)
        .ok_or_else(|| CodedError::new(ErrorCode::NoCodeToCompare))
}

impl SymbolCompare {
    /// Where a side is and what is known about it.
    fn locate(
        &self,
        snapshot: codeskimr_domain::SnapshotId,
        side: &SideInput,
    ) -> Result<Located, CodedError> {
        let explorer = &self.ports.explorer;
        match side {
            SideInput::Symbol { symbol } => Ok(located_symbol(
                &explorer.lookup(snapshot, SymbolId::new(*symbol))?,
            )),
            SideInput::Name { name } => self.locate_named(snapshot, name),
            SideInput::Place {
                path,
                first_line,
                last_line,
            } => {
                let path = RelativePath::new(path.clone())
                    .map_err(|_| CodedError::new(ErrorCode::ToolArgumentsInvalid))?;
                // Only a file that the scan read: not `.git`, not an excluded folder, nothing
                // that `.gitignore` leaves out. `SRC-201` as for a file that is not there.
                if !explorer.index.file_in_snapshot(snapshot, &path)? {
                    return Err(CodedError::new(ErrorCode::SourcePathNotFound));
                }
                Ok(Located {
                    symbol: None,
                    path,
                    range: (*first_line, (*last_line).max(*first_line)),
                })
            }
        }
    }

    /// The symbol with a qualified name; `MCP-202` if the newest scan has none.
    fn locate_named(
        &self,
        snapshot: codeskimr_domain::SnapshotId,
        name: &str,
    ) -> Result<Located, CodedError> {
        let key = QualifiedName::new(name)
            .map(SymbolKey::Qualified)
            .map_err(|_| CodedError::new(ErrorCode::ToolArgumentsInvalid))?;
        let detail = self
            .ports
            .explorer
            .index
            .symbol(snapshot, &key)?
            .ok_or_else(|| CodedError::new(ErrorCode::SymbolNotFound))?;
        Ok(located_symbol(&detail))
    }

    /// The similarity of two symbols from their stored fingerprints.
    fn similarity_of(
        &self,
        snapshot: codeskimr_domain::SnapshotId,
        left: &Located,
        right: &Located,
    ) -> Result<Option<u32>, CodedError> {
        let (Some((a, ..)), Some((b, ..))) = (&left.symbol, &right.symbol) else {
            return Ok(None);
        };
        let index = &self.ports.similarity;
        let (Some(first), Some(second)) = (
            index.fingerprints_of(snapshot, *a)?,
            index.fingerprints_of(snapshot, *b)?,
        ) else {
            return Ok(None);
        };
        Ok(Some(similarity_percent(&first, &second)))
    }

    /// Reads the text of a side, at most `compare.max_lines` lines of it.
    fn read(
        &self,
        root: &FolderPath,
        snapshot: codeskimr_domain::SnapshotId,
        located: Located,
    ) -> Result<(SideOut, bool), CodedError> {
        let explorer = &self.ports.explorer;
        let excerpt = explorer.text.excerpt(
            root,
            &located.path,
            located.range,
            (self.ports.max_lines, SOURCE_MAX_BYTES),
        )?;
        if excerpt.lines.is_empty() {
            return Err(CodedError::new(ErrorCode::NoCodeToCompare));
        }
        let tokens = token_outs(
            &explorer
                .highlighter
                .highlight(&located.path, &excerpt.lines),
            &excerpt.lines,
        );
        let mut side = SideOut {
            symbol: None,
            name: None,
            kind: None,
            path: located.path.to_string(),
            language: None,
            first_line: located.range.0,
            last_line: located.range.1,
            lines: excerpt.lines,
            tokens,
            metrics: Vec::new(),
            stale: explorer.stale(root, snapshot, &located.path)?,
        };
        side.take_symbol(located.symbol);
        Ok((side, excerpt.truncated))
    }
}

/// The label of a kind of row.
fn row_label(kind: RowKind) -> &'static str {
    match kind {
        RowKind::Equal => ROW_EQUAL,
        RowKind::Removed => ROW_REMOVED,
        RowKind::Added => ROW_ADDED,
        RowKind::Changed => ROW_CHANGED,
    }
}

fn row_out(row: &DiffRow) -> RowOut {
    RowOut {
        kind: row_label(row.kind),
        left: row.left,
        right: row.right,
    }
}

/// Puts the answer together; sides cut at the limit are not compared line by line.
fn assemble(
    (left, left_cut): (SideOut, bool),
    (right, right_cut): (SideOut, bool),
    similarity_percent: Option<u32>,
    limit: u32,
    ignore_whitespace: bool,
) -> CompareSymbolsOut {
    let too_long = left_cut || right_cut || exceeds(&left, limit) || exceeds(&right, limit);
    let diff = (!too_long).then(|| diff_lines(&left.lines, &right.lines, ignore_whitespace));
    let (rows, counts) = diff.map_or((Vec::new(), (0, 0, 0)), |diff| {
        (
            diff.rows.iter().map(row_out).collect(),
            (diff.removed, diff.added, diff.changed),
        )
    });
    CompareSymbolsOut {
        left,
        right,
        similarity_percent,
        rows,
        rows_skipped: too_long,
        removed: counts.0,
        added: counts.1,
        changed: counts.2,
    }
}

fn exceeds(side: &SideOut, limit: u32) -> bool {
    u32::try_from(side.lines.len()).map_or(true, |lines| lines > limit)
}
