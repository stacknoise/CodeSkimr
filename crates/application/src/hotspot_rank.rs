//! How the hotspots of the files are ranked and judged (ADR 0194): the one place that the
//! hotspot view, and the MCP tool `get_hotspots`, take their limits and their order from.

use std::cmp::{Ordering, Reverse};
use std::collections::HashSet;
use std::sync::Arc;

use codeskimr_domain::ProjectId;

use crate::consts::{
    HOTSPOT_CHANGE_SHARE_PERCENT as CHANGE_SHARE_PERCENT, HOTSPOT_PERCENT_BASE as PERCENT,
    HOTSPOT_TREND_BETTER, HOTSPOT_TREND_SAME, HOTSPOT_TREND_WORSE,
};
pub use crate::consts::{
    HOTSPOT_LIMIT as LIMIT, HOTSPOT_LIMIT_MAX as LIMIT_MAX, HOTSPOT_MIN_SCANS as MIN_SCANS,
    HOTSPOT_WINDOW as WINDOW, HOTSPOT_WINDOW_MAX as WINDOW_MAX,
};
use crate::error::CodedError;
use crate::ports::{FileHistory, HotFiles, HotspotFile};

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
            Self::Worse => HOTSPOT_TREND_WORSE,
            Self::Better => HOTSPOT_TREND_BETTER,
            Self::Same => HOTSPOT_TREND_SAME,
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

/// Whether a file is a hotspot: changed in at least `change_limit` scans and more complex than
/// `complexity_limit`. The hotspot view and the level of attention of a change judge alike.
#[must_use]
pub const fn is_hot(file: &HotspotFile, change_limit: u32, complexity_limit: u32) -> bool {
    file.changes >= change_limit && file.complexity > complexity_limit
}

/// The hot files of a project, judged over the default window of its history.
pub struct JudgedHotFiles {
    history: Arc<dyn FileHistory>,
    complexity_limit: u32,
}

impl JudgedHotFiles {
    /// Judges the files that `history` reads; `complexity_limit` is `metrics.cyclomatic_medium_max`.
    #[must_use]
    pub fn new(history: Arc<dyn FileHistory>, complexity_limit: u32) -> Self {
        Self {
            history,
            complexity_limit,
        }
    }
}

impl HotFiles for JudgedHotFiles {
    fn hot_paths(&self, project: ProjectId) -> Result<HashSet<String>, CodedError> {
        let found = self.history.hotspots(project, WINDOW, LIMIT_MAX, None)?;
        if found.scans < MIN_SCANS {
            return Ok(HashSet::new());
        }
        let change_limit = change_limit(found.scans);
        Ok(found
            .files
            .into_iter()
            .filter(|file| is_hot(file, change_limit, self.complexity_limit))
            .map(|file| file.path)
            .collect())
    }
}
