//! Fixed values of the stack trace files module (ADR 0311).

/// The most segments of a path that are tried as a tail.
pub(crate) const MAX_TAIL_SEGMENTS: usize = 8;
/// The most files that one tail may give; more is ambiguous and taken as none (ADR 0311 allows
/// up to 1,000).
pub(crate) const MAX_FILES_PER_TAIL: u32 = 50;
pub(crate) const SEPARATORS: [char; 2] = ['/', '\\'];
pub(crate) const SEGMENT_SEPARATOR: &str = "/";
pub(crate) const CURRENT: &str = ".";
pub(crate) const PARENT: &str = "..";
pub(crate) const DRIVE_MARK: char = ':';
