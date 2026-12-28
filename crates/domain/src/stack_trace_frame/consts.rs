//! Fixed values of the stack trace frame reader (ADR 0311).

pub(crate) const DEBUG_FRAME: &str = "Frame";
pub(crate) const DEBUG_HAS_FILE: &str = "has_file";
pub(crate) const DEBUG_HAS_LINE: &str = "has_line";
pub(crate) const REFERENCE_MARKER: char = '&';
pub(crate) const ARRAY_OPEN: char = '[';
pub(crate) const NAMESPACE_SEPARATOR: char = '.';
pub(crate) const ARITY_MARKER: char = '`';
