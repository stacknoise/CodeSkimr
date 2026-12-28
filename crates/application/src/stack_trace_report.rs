//! The answer of a mapped stack trace as the console and later the interface show it (ADR 0311).
//!
//! The report holds what the snapshot knows (names, paths, lines of symbols) and the one-based
//! line of each frame, never the pasted text itself.

use std::time::Duration;

use codeskimr_domain::{
    FrameStatus, MappedFrame, MappedSymbol, MappedTrace, MatchBasis, SnapshotId, StackLanguage,
};
use serde::Serialize;

use crate::error::CodedError;
use crate::ports::CodeIndex;
use crate::stack_trace::map_stack_trace;

mod consts;
use self::consts::{
    BASIS_BRIDGE, BASIS_LINE, BASIS_NAME, DEBUG_FRAME_REPORT, DEBUG_INDEX, DEBUG_STATUS,
    LANGUAGE_CSHARP, LANGUAGE_JAVA, STATUS_LABELS, STATUS_NOT_FOUND,
};

/// A symbol of the snapshot that a frame points to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SymbolReport {
    /// Its identity in the snapshot.
    pub id: u64,
    /// Its qualified name.
    pub name: String,
    /// Its kind.
    pub kind: String,
    /// Its file.
    pub path: String,
    /// The first line of its declaration, one-based.
    pub first_line: u32,
    /// The last line of its declaration, one-based.
    pub last_line: u32,
}

/// One frame of the trace. `Debug` prints no name of the trace, so that a pasted text cannot reach
/// a log through a debug print.
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct FrameReport {
    /// The place of the frame in the trace, from zero (the newest call).
    pub index: usize,
    /// The qualified name the frame prints in the trace, also where nothing was found.
    pub name: String,
    /// `sure`, `probable`, `choice`, `not_found` or `outside`.
    pub status: String,
    /// `line`, `name` or `bridge`; absent if nothing was found.
    pub basis: Option<String>,
    /// The line of the trace in the file, one-based, if it names one.
    pub line: Option<u32>,
    /// Whether the line lies inside the symbol.
    pub line_in_symbol: bool,
    /// The symbol, for a sure or probable frame.
    pub symbol: Option<SymbolReport>,
    /// The symbols to choose from, for a choice.
    pub candidates: Vec<SymbolReport>,
}

/// A mapped stack trace.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TraceReport {
    /// The snapshot the trace was mapped onto.
    pub snapshot: u64,
    /// `csharp` or `java`.
    pub language: String,
    /// Whether text, lines or frames were cut at a limit.
    pub cut: bool,
    /// The frames in the order of the text.
    pub frames: Vec<FrameReport>,
}

const fn language_label(language: StackLanguage) -> &'static str {
    match language {
        StackLanguage::CSharp => LANGUAGE_CSHARP,
        StackLanguage::Java => LANGUAGE_JAVA,
    }
}

fn status_label(status: FrameStatus) -> &'static str {
    STATUS_LABELS
        .iter()
        .find(|(known, _)| *known == status)
        .map_or(STATUS_NOT_FOUND, |(_, label)| *label)
}

const fn basis_label(basis: MatchBasis) -> &'static str {
    match basis {
        MatchBasis::Line => BASIS_LINE,
        MatchBasis::Name => BASIS_NAME,
        MatchBasis::Bridge => BASIS_BRIDGE,
    }
}

fn symbol_report(symbol: &MappedSymbol) -> SymbolReport {
    SymbolReport {
        id: symbol.id.get(),
        name: symbol.name.as_str().to_owned(),
        kind: symbol.kind.label().to_owned(),
        path: symbol.path.as_str().to_owned(),
        first_line: symbol.span.start().line.saturating_add(1),
        last_line: symbol.span.end().line.saturating_add(1),
    }
}

impl std::fmt::Debug for FrameReport {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct(DEBUG_FRAME_REPORT)
            .field(DEBUG_INDEX, &self.index)
            .field(DEBUG_STATUS, &self.status)
            .finish_non_exhaustive()
    }
}

fn frame_report(index: usize, frame: &MappedFrame) -> FrameReport {
    FrameReport {
        index,
        name: frame.name.clone(),
        status: status_label(frame.status).to_owned(),
        basis: frame.basis.map(|basis| basis_label(basis).to_owned()),
        line: frame.line,
        line_in_symbol: frame.line_in_symbol,
        symbol: frame.symbol.as_ref().map(symbol_report),
        candidates: frame.candidates.iter().map(symbol_report).collect(),
    }
}

/// The report of a mapped trace.
#[must_use]
pub fn report_of(snapshot: SnapshotId, mapped: &MappedTrace) -> TraceReport {
    TraceReport {
        snapshot: snapshot.get(),
        language: language_label(mapped.language).to_owned(),
        cut: mapped.cut,
        frames: mapped
            .frames
            .iter()
            .enumerate()
            .map(|(index, frame)| frame_report(index, frame))
            .collect(),
    }
}

/// Reads the text, maps it onto the snapshot and reports it.
///
/// # Errors
///
/// The ones of [`map_stack_trace`].
pub fn trace_report(
    index: &dyn CodeIndex,
    snapshot: SnapshotId,
    text: &str,
    language: Option<StackLanguage>,
    budget: Duration,
) -> Result<TraceReport, CodedError> {
    let mapped = map_stack_trace(index, snapshot, text, language, budget)?;
    Ok(report_of(snapshot, &mapped))
}
