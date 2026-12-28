//! Maps a pasted stack trace onto the symbols of a snapshot (ADR 0311).
//!
//! Per frame, a file and a line decide first (the innermost callable that holds the line); the
//! qualified name decides where the trace has no file and line. What is not sure is reported as
//! such. Nothing is opened on the disk: a path of the text is only compared with the paths of
//! the snapshot.

use std::time::Duration;

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    Frame, FrameKind, FrameStatus, MappedFrame, MappedTrace, MatchBasis, RelativePath, SnapshotId,
    StackLanguage, StackTrace, Symbol, SymbolKind,
};

use crate::error::CodedError;
use crate::ports::CodeIndex;
use crate::stack_trace_files::{Deadline, files_of_frame};
use crate::stack_trace_name::{CALLABLE_KINDS, map_by_name, to_mapped};

mod consts;
use self::consts::HOLDER_KINDS;
pub use self::consts::TRACE_BUDGET;

/// Reads the text and maps its frames onto the snapshot.
///
/// # Errors
///
/// `TRC-101` if no language is given and none is recognised, `TRC-102` if the text holds no
/// frame, `TRC-501` if the time budget ends first, and a failure of the index.
pub fn map_stack_trace(
    index: &dyn CodeIndex,
    snapshot: SnapshotId,
    text: &str,
    language: Option<StackLanguage>,
    budget: Duration,
) -> Result<MappedTrace, CodedError> {
    let trace = StackTrace::read(text, language)
        .ok_or_else(|| CodedError::new(ErrorCode::StackTraceLanguageUnknown))?;
    if trace.frames.is_empty() {
        return Err(CodedError::new(ErrorCode::StackTraceWithoutFrames));
    }
    let deadline = Deadline::after(budget);
    let mut frames = Vec::with_capacity(trace.frames.len());
    for frame in &trace.frames {
        deadline.check()?;
        frames.push(map_frame(
            index,
            snapshot,
            (trace.language, deadline),
            frame,
        )?);
    }
    Ok(MappedTrace {
        language: trace.language,
        frames,
        cut: trace.cut,
    })
}

fn map_frame(
    index: &dyn CodeIndex,
    snapshot: SnapshotId,
    (language, deadline): (StackLanguage, Deadline),
    frame: &Frame,
) -> Result<MappedFrame, CodedError> {
    if let Some(found) = map_by_line(index, snapshot, deadline, frame)? {
        return Ok(found);
    }
    map_by_name(index, snapshot, language, frame)
}

/// The frame mapped by file and line, `None` where the trace has none or nothing fits.
fn map_by_line(
    index: &dyn CodeIndex,
    snapshot: SnapshotId,
    deadline: Deadline,
    frame: &Frame,
) -> Result<Option<MappedFrame>, CodedError> {
    let Some(line) = frame.line else {
        return Ok(None);
    };
    let files = files_of_frame(index, snapshot, frame, deadline)?;
    let mut found = Vec::new();
    for path in &files {
        deadline.check()?;
        let symbols = index.file_symbols(snapshot, path)?;
        if let Some(mapped) = map_in_file(frame, line, &symbols, path) {
            found.push(mapped);
        }
    }
    Ok(pick_one(found))
}

/// The one result among the files, or none where several files give different answers.
fn pick_one(mut found: Vec<MappedFrame>) -> Option<MappedFrame> {
    if found.len() > 1 {
        found.retain(|mapped| mapped.status == FrameStatus::Sure);
    }
    if found.len() == 1 { found.pop() } else { None }
}

/// The names a frame may be called by in the code: the member and, for a local function that the
/// scan does not know, the method around it.
fn expected_names(frame: &Frame) -> Vec<&str> {
    let mut names = vec![frame.member.as_str()];
    if let Some(enclosing) = &frame.enclosing {
        names.push(enclosing.as_str());
    }
    names
}

fn is_callable(symbol: &Symbol) -> bool {
    CALLABLE_KINDS.contains(&symbol.kind)
}

fn holds_line(symbol: &Symbol, line: u32) -> bool {
    let zero_based = line.saturating_sub(1);
    symbol.span.start().line <= zero_based && zero_based <= symbol.span.end().line
}

fn innermost<'a>(symbols: &'a [Symbol], line: u32, kinds: &[SymbolKind]) -> Option<&'a Symbol> {
    symbols
        .iter()
        .filter(|symbol| kinds.contains(&symbol.kind) && holds_line(symbol, line))
        .min_by_key(|symbol| symbol.span.end().line - symbol.span.start().line)
}

fn mapped_frame(
    status: FrameStatus,
    basis: MatchBasis,
    symbol: &Symbol,
    path: &RelativePath,
    frame: &Frame,
) -> MappedFrame {
    let line_in_symbol = frame.line.is_some_and(|line| holds_line(symbol, line));
    MappedFrame {
        name: frame.qualified_name(),
        status,
        basis: Some(basis),
        symbol: Some(to_mapped(symbol, path)),
        candidates: Vec::new(),
        line: frame.line,
        line_in_symbol,
    }
}

/// The frame mapped inside one file.
fn map_in_file(
    frame: &Frame,
    line: u32,
    symbols: &[Symbol],
    path: &RelativePath,
) -> Option<MappedFrame> {
    let names = expected_names(frame);
    if let Some(symbol) = innermost(symbols, line, &CALLABLE_KINDS) {
        if names.contains(&symbol.name.as_str()) {
            return Some(mapped_frame(
                FrameStatus::Sure,
                MatchBasis::Line,
                symbol,
                path,
                frame,
            ));
        }
        return same_name_elsewhere(frame, symbols, path, &names);
    }
    bridge_method(frame, line, symbols, path, &names)
}

/// The line holds another callable than the frame names, as when the file changed since the
/// trace: a callable of the expected name in the same file is probably the one.
fn same_name_elsewhere(
    frame: &Frame,
    symbols: &[Symbol],
    path: &RelativePath,
    names: &[&str],
) -> Option<MappedFrame> {
    let mut same = symbols
        .iter()
        .filter(|symbol| is_callable(symbol) && names.contains(&symbol.name.as_str()));
    let (first, second) = (same.next()?, same.next());
    second
        .is_none()
        .then(|| mapped_frame(FrameStatus::Probable, MatchBasis::Line, first, path, frame))
}

/// A bridge method of the compiler has the line of its class: the callable of that name inside
/// the class is the frame.
fn bridge_method(
    frame: &Frame,
    line: u32,
    symbols: &[Symbol],
    path: &RelativePath,
    names: &[&str],
) -> Option<MappedFrame> {
    let holder = innermost(symbols, line, &HOLDER_KINDS)?;
    let mut inside = symbols.iter().filter(|symbol| {
        is_callable(symbol)
            && names.contains(&symbol.name.as_str())
            && symbol.span.start() >= holder.span.start()
            && symbol.span.end() <= holder.span.end()
    });
    let (first, second) = (inside.next()?, inside.next());
    (second.is_none() && frame.kind == FrameKind::Method).then(|| {
        mapped_frame(
            FrameStatus::Probable,
            MatchBasis::Bridge,
            first,
            path,
            frame,
        )
    })
}
