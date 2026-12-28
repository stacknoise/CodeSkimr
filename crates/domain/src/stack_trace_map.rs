//! The answer to a stack trace mapped onto the symbols of a snapshot (ADR 0311).

use std::fmt;

use crate::{QualifiedName, RelativePath, Span, StackLanguage, SymbolId, SymbolKind};

mod consts;
use self::consts::{
    DEBUG_BASIS, DEBUG_CANDIDATES, DEBUG_LINE, DEBUG_MAPPED_FRAME, DEBUG_STATUS, DEBUG_SYMBOL,
};

/// How sure the mapping of one frame is. Never `Sure` for a guess.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FrameStatus {
    /// One symbol: the line lies in it and the name agrees, or the name left exactly one candidate.
    Sure,
    /// A symbol that is probably the one: the name agrees but the line does not lie in it
    /// (the file changed since the trace), or a bridge method of the compiler was resolved.
    Probable,
    /// Several symbols fit; the person chooses.
    Choice,
    /// The code of the project, but no symbol of the snapshot fits.
    NotFound,
    /// Code of a framework or a library: it is not part of the snapshot.
    Outside,
}

/// On what the mapping of a frame rests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MatchBasis {
    /// File and line: the innermost callable that holds the line.
    Line,
    /// The qualified name, narrowed by the parameters where the trace prints them.
    Name,
    /// A bridge method of the compiler: the line is the one of its class, the callable of that
    /// name inside the class is the frame.
    Bridge,
}

/// A symbol of the snapshot that a frame was mapped to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MappedSymbol {
    /// The symbol.
    pub id: SymbolId,
    /// Its qualified name.
    pub name: QualifiedName,
    /// Its kind.
    pub kind: SymbolKind,
    /// The file that declares it.
    pub path: RelativePath,
    /// Where it is declared.
    pub span: Span,
    /// The number of its parameters as its signature writes them, if known.
    pub parameter_count: Option<u16>,
}

/// One frame of the trace and what was found for it. `Debug` prints no name of the trace, so that
/// a pasted text cannot reach a log through a debug print.
#[derive(Clone, PartialEq, Eq)]
pub struct MappedFrame {
    /// The qualified name the frame prints in the trace (owner and member, no parameters).
    pub name: String,
    /// How sure the mapping is.
    pub status: FrameStatus,
    /// What it rests on, `None` where nothing was found.
    pub basis: Option<MatchBasis>,
    /// The symbol, for `Sure` and `Probable`.
    pub symbol: Option<MappedSymbol>,
    /// The symbols to choose from, for `Choice`; the best first.
    pub candidates: Vec<MappedSymbol>,
    /// The one-based line of the frame, if the trace has one.
    pub line: Option<u32>,
    /// Whether the line of the trace lies inside the symbol.
    pub line_in_symbol: bool,
}

impl fmt::Debug for MappedFrame {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct(DEBUG_MAPPED_FRAME)
            .field(DEBUG_STATUS, &self.status)
            .field(DEBUG_BASIS, &self.basis)
            .field(DEBUG_SYMBOL, &self.symbol)
            .field(DEBUG_CANDIDATES, &self.candidates)
            .field(DEBUG_LINE, &self.line)
            .finish_non_exhaustive()
    }
}

/// A stack trace mapped onto a snapshot, frames in the order of the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MappedTrace {
    /// The language the text was read in.
    pub language: StackLanguage,
    /// The frames.
    pub frames: Vec<MappedFrame>,
    /// Whether text, lines or frames of the paste were cut at a limit.
    pub cut: bool,
}
