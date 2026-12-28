//! Fixed values of the stack trace reader (ADR 0311).

/// The most bytes of text that are read; the rest is cut.
pub const MAX_TRACE_BYTES: usize = 256 * 1024;
/// The most lines that are read.
pub const MAX_TRACE_LINES: usize = 4_000;
/// The most bytes of one line that are read.
pub const MAX_TRACE_LINE_BYTES: usize = 2 * 1024;
/// The most frames that are read.
pub const MAX_TRACE_FRAMES: usize = 200;
pub(crate) const DEBUG_TRACE: &str = "StackTrace";
pub(crate) const DEBUG_LANGUAGE: &str = "language";
pub(crate) const DEBUG_FRAMES: &str = "frames";
pub(crate) const DEBUG_CUT: &str = "cut";
