//! The limits of the change coupling (ADR 0220).

/// The percent base of the coupling.
pub(super) const PERCENT: u32 = 100;
/// How many shared scans a pair names in its detail.
pub(super) const RECENT_SCANS: usize = 3;

/// Scans read if the caller names no window.
pub const WINDOW: u32 = 100;
/// Most scans read, whatever the caller asks for.
pub const WINDOW_MAX: u32 = 300;
/// Shared scans a pair needs if the caller names no minimum.
pub const MIN_SHARED: u32 = 5;
/// Scans with more changed files than this are skipped if the caller names no limit.
pub const MAX_FILES: u32 = 30;
/// Pairs of the answer if the caller names no limit.
pub const LIMIT: u32 = 200;
/// Most pairs of the answer, whatever the caller asks for.
pub const LIMIT_MAX: u32 = 1000;

/// No scan with more changed files than this is read, whatever the caller asks for: the pairs of
/// a scan grow with the square of its files.
pub const HARD_MAX_FILES: u32 = 100;
