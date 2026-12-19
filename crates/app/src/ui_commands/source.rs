//! The command behind the source column of the explorer: the lines of one declaration, read from
//! the project folder (for a Git project its clone) as it is now. It hands out source text and therefore needs `read_source`
//! and, like every command that changes something, the installation token (ADR 0035).

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{CodeSpan, TokenSpan};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_domain::{Permission, ProjectId, RelativePath, SnapshotId, SymbolId};
use serde::{Deserialize, Serialize};

use super::consts::{
    EXPLORER_SOURCE, LINE_OFFSET, SOURCE_DESCRIPTION, SOURCE_MAX_BYTES, SOURCE_MAX_LINES,
    SOURCE_MAX_SPANS, SOURCE_TITLE,
};
use super::explorer::ExplorerPorts;

/// The input of `explorer.source`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct SourceInput {
    /// Id of the project.
    pub project: u64,
    /// Id of the symbol, a type or a member.
    pub symbol: u64,
}

/// A place in the code where a symbol is named: the text between `start` and `end` of the line
/// stands for `symbol`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SpanOut {
    /// Index of the line within `lines`, counted from 0.
    pub line: u32,
    /// First UTF-16 unit of the name in that line, counted from 0 (what a browser counts).
    pub start: u32,
    /// Position right after the last unit of the name.
    pub end: u32,
    /// Id of the symbol that is named.
    pub symbol: u64,
}

/// A run of code of one class, for the colours: the text between `start` and `end` of the line is
/// a `class` (a word such as `keyword` or `string`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct TokenOut {
    /// Index of the line within `lines`, counted from 0.
    pub line: u32,
    /// First UTF-16 unit of the run in that line, counted from 0.
    pub start: u32,
    /// Position right after the last unit of the run.
    pub end: u32,
    /// What the run is.
    pub class: &'static str,
}

/// The answer of `explorer.source`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SourceOut {
    /// Path of the declaring file.
    pub path: String,
    /// First line of the declaration, counted from 1.
    pub first_line: u32,
    /// Last line of the declaration, counted from 1.
    pub last_line: u32,
    /// Whether the code could be read: a folder project, or a Git project whose clone is there.
    pub available: bool,
    /// The lines from `first_line` on, without line ends.
    pub lines: Vec<String>,
    /// Whether the declaration is longer than the lines returned.
    pub truncated: bool,
    /// The places in `lines` where a symbol is named, in the order of the text. Used for Alt+click
    /// on a name; a project whose scan holds no references has none.
    pub spans: Vec<SpanOut>,
    /// The runs of `lines` that have a colour, in the order of the text and without overlaps. A
    /// language without `highlights.scm` has none.
    pub tokens: Vec<TokenOut>,
    /// Whether the highlighter ran out of time, so that the code is plain although its language
    /// has colours (#1386).
    pub colours_gave_up: bool,
    /// Whether the file changed since the scan, so that the lines and marks may not fit the
    /// symbol any more; `None` if that cannot be told (ADR 0214).
    pub stale: Option<bool>,
}

impl SourceOut {
    /// The answer for a declaration whose text was not read: no lines, nothing known.
    fn unread(path: &RelativePath, (first_line, last_line): (u32, u32)) -> Self {
        Self {
            path: path.to_string(),
            first_line,
            last_line,
            available: false,
            lines: Vec::new(),
            truncated: false,
            spans: Vec::new(),
            tokens: Vec::new(),
            colours_gave_up: false,
            stale: None,
        }
    }
}

/// The positions in UTF-16 units of the bytes `from` and `to` of `text`; `None` if they do not
/// lie inside the line on character borders.
fn utf16_range(text: &str, from: u32, to: u32) -> Option<(u32, u32)> {
    let units = |column: u32| {
        let head = text.get(..usize::try_from(column).ok()?)?;
        u32::try_from(head.encode_utf16().count()).ok()
    };
    Some((units(from)?, units(to)?))
}

/// Turns the places of the index (zero-based lines of the file, columns in bytes) into places in
/// the lines that were read (UTF-16 units). A place that does not fit its line is left out: the file
/// has changed since the scan.
fn span_outs(spans: &[CodeSpan], first_line: u32, lines: &[String]) -> Vec<SpanOut> {
    spans
        .iter()
        .filter_map(|found| {
            let line = found.span.start().line.checked_sub(first_line)?;
            let text = lines.get(usize::try_from(line).ok()?)?;
            let (start, end) =
                utf16_range(text, found.span.start().column, found.span.end().column)?;
            Some(SpanOut {
                line,
                start,
                end,
                symbol: found.to.get(),
            })
        })
        .take(SOURCE_MAX_SPANS)
        .collect()
}

/// Turns the runs of the highlighter (bytes) into runs in the lines that were read (UTF-16 units).
pub(super) fn token_outs(tokens: &[TokenSpan], lines: &[String]) -> Vec<TokenOut> {
    tokens
        .iter()
        .filter_map(|token| {
            let text = lines.get(usize::try_from(token.line).ok()?)?;
            let (start, end) = utf16_range(text, token.start, token.end)?;
            Some(TokenOut {
                line: token.line,
                start,
                end,
                class: token.class.label(),
            })
        })
        .collect()
}

impl ExplorerPorts {
    /// The places in the lines read (the first of them is line `first` of the file, counted from
    /// 1) where a symbol is named.
    fn spans_of(
        &self,
        snapshot: SnapshotId,
        path: &RelativePath,
        first: u32,
        lines: &[String],
    ) -> Result<Vec<SpanOut>, CodedError> {
        let from = first - LINE_OFFSET;
        let shown = u32::try_from(lines.len()).unwrap_or(u32::MAX);
        let found = self.index.code_spans(
            snapshot,
            path,
            (from, from.saturating_add(shown.saturating_sub(1))),
        )?;
        Ok(span_outs(&found, from, lines))
    }
}

/// The lines of the declaration of one symbol.
pub struct ExplorerSource {
    pub(super) ports: Arc<ExplorerPorts>,
}

impl Command for ExplorerSource {
    type Input = SourceInput;
    type Output = SourceOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(EXPLORER_SOURCE),
        title_key: SOURCE_TITLE,
        description_key: SOURCE_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::ReadSource,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<SourceOut, CodedError> {
        access::require(request.principal, Permission::ReadSource)?;
        let ports = &self.ports;
        let project = ports
            .projects
            .project(ProjectId::new(request.input.project))?;
        let snapshot = ports.newest(request.input.project)?.id;
        let detail = ports.lookup(snapshot, SymbolId::new(request.input.symbol))?;
        let first = detail.symbol.span.start().line + LINE_OFFSET;
        let last = detail.symbol.span.end().line + LINE_OFFSET;
        let mut out = SourceOut::unread(&detail.path, (first, last));
        let Some(root) = ports.roots.of_project(&project) else {
            return Ok(out);
        };
        let excerpt = ports.text.excerpt(
            &root,
            &detail.path,
            (first, last),
            (SOURCE_MAX_LINES, SOURCE_MAX_BYTES),
        )?;
        out.available = true;
        out.stale = ports.stale(&root, snapshot, &detail.path)?;
        out.spans = ports.spans_of(snapshot, &detail.path, first, &excerpt.lines)?;
        let coloured = ports.highlighter.colour(&detail.path, &excerpt.lines);
        out.tokens = token_outs(&coloured.spans, &excerpt.lines);
        out.colours_gave_up = coloured.gave_up;
        out.lines = excerpt.lines;
        out.truncated = excerpt.truncated;
        Ok(out)
    }
}
