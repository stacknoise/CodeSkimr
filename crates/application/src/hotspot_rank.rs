//! How the hotspots of the files are ranked and judged (ADR 0194): the one place that the
//! hotspot view, and the MCP tool `get_hotspots`, take their limits and their order from.

use std::cmp::{Ordering, Reverse};

use crate::ports::HotspotFile;

/// Scans the hotspots count over if the caller names no window.
pub const WINDOW: u32 = 30;
/// Most scans of the window, whatever the caller asks for.
pub const WINDOW_MAX: u32 = 100;
/// Files of the hotspot view if the caller names no limit.
pub const LIMIT: u32 = 300;
/// Most files of the hotspot view, whatever the caller asks for.
pub const LIMIT_MAX: u32 = 1000;
/// Fewer scans with a history than this give no picture, only a hint.
pub const MIN_SCANS: u32 = 5;
/// The whole in percent.
const PERCENT: u32 = 100;
/// A file counts as often changed from this share of the scans of the window, in percent.
const CHANGE_SHARE_PERCENT: u32 = 20;

/// How the complexity of a file moved since the start of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trend {
    /// Higher than at the start of the window.
    Worse,
    /// Lower than at the start of the window.
    Better,
    /// The same as at the start of the window.
    Same,
}

impl Trend {
    /// The word the answers use: `worse`, `better` or `same`.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Worse => "worse",
            Self::Better => "better",
            Self::Same => "same",
        }
    }
}

/// A file with its position in the ranking and its trend.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ranked {
    /// The file as the history reads it.
    pub file: HotspotFile,
    /// Position by changes times complexity, 1 for the file that heads the list.
    pub rank: u32,
    /// The move of the complexity; `None` if the file is younger than the window.
    pub trend: Option<Trend>,
}

/// The window of a request: the default if absent, between one and the maximum.
#[must_use]
pub fn window_of(window: Option<u32>) -> u32 {
    window.unwrap_or(WINDOW).clamp(1, WINDOW_MAX)
}

/// The number of files of a request: the default if absent, never more than the maximum.
#[must_use]
pub fn limit_of(limit: Option<u32>) -> u32 {
    limit.unwrap_or(LIMIT).min(LIMIT_MAX)
}

/// The number of changes, rounded up, from which a file counts as often changed in `scans`.
#[must_use]
pub fn change_limit(scans: u32) -> u32 {
    (scans * CHANGE_SHARE_PERCENT).div_ceil(PERCENT).max(1)
}

fn trend_of(file: &HotspotFile) -> Option<Trend> {
    file.complexity_before
        .map(|before| match file.complexity.cmp(&before) {
            Ordering::Greater => Trend::Worse,
            Ordering::Less => Trend::Better,
            Ordering::Equal => Trend::Same,
        })
}

fn score(file: &HotspotFile) -> u64 {
    u64::from(file.changes) * u64::from(file.complexity)
}

/// Orders the files by changes times complexity, the largest first (then by path), and gives
/// each its rank and trend.
#[must_use]
pub fn rank(mut files: Vec<HotspotFile>) -> Vec<Ranked> {
    files.sort_by_key(|file| (Reverse(score(file)), file.path.clone()));
    files
        .into_iter()
        .zip(1..)
        .map(|(file, rank)| Ranked {
            trend: trend_of(&file),
            file,
            rank,
        })
        .collect()
}
