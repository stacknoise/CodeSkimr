//! The commands of the hotspot view (ADR 0194): the files that change often and are complex, and
//! the series of one file over the scans. "Changed" means that the file had other content in a
//! scan than in the scan before; Git is not read.

use std::cmp::Reverse;
use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::config::MetricThresholds;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{FileHistory, HotspotFile, ProjectRepository};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_domain::{Permission, ProjectId};
use serde::{Deserialize, Serialize};

use super::consts::{
    HOTSPOT_CHANGE_SHARE_PERCENT, HOTSPOT_LIMIT, HOTSPOT_LIMIT_MAX, HOTSPOT_MIN_SCANS,
    HOTSPOT_SERIES, HOTSPOT_SERIES_DESCRIPTION, HOTSPOT_SERIES_TITLE, HOTSPOT_WINDOW,
    HOTSPOT_WINDOW_MAX, PERCENT, STATS_HOTSPOTS, STATS_HOTSPOTS_DESCRIPTION, STATS_HOTSPOTS_TITLE,
    TREND_BETTER, TREND_SAME, TREND_WORSE,
};

/// What the hotspot commands read, and the thresholds they judge by.
pub struct HotspotPorts {
    pub(super) projects: Arc<dyn ProjectRepository>,
    pub(super) history: Arc<dyn FileHistory>,
    pub(super) thresholds: MetricThresholds,
}

/// The input of `stats.hotspots`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct HotspotsInput {
    /// Id of the project.
    pub project: u64,
    /// The number of last scans to count the changes over; the default if left out.
    #[serde(default)]
    pub window: Option<u32>,
    /// Most files of the answer; the default if left out, and never more than the maximum.
    #[serde(default)]
    pub limit: Option<u32>,
}

/// One file of the hotspot view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HotspotOut {
    /// Path of the file.
    pub path: String,
    /// In how many scans of the window the file changed.
    pub changes: u32,
    /// The highest cyclomatic complexity of its callables now.
    pub complexity: u32,
    /// The same at the start of the window; `None` if the file is younger than the window.
    pub complexity_before: Option<u32>,
    /// `worse`, `better` or `same` against the start of the window; `None` without one.
    pub trend: Option<&'static str>,
    /// Lines of the file.
    pub loc: u32,
    /// The first type of the file, which the explorer opens; `None` for a file without a type.
    pub first_type: Option<u64>,
    /// Often changed and complex: in the red field of the picture.
    pub hot: bool,
    /// Position by changes times complexity, 1 for the file that heads the list.
    pub rank: u32,
}

/// The output of `stats.hotspots`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct HotspotsOut {
    /// The number of scans of the window that have a history.
    pub scans: u32,
    /// Whether there are enough scans for a picture; the screen shows a hint if not.
    pub enough: bool,
    /// How many scans the picture needs at least.
    pub min_scans: u32,
    /// The number of changes from which a file counts as often changed.
    pub change_limit: u32,
    /// The complexity above which a file counts as complex.
    pub complexity_limit: u32,
    /// The files, by changes times complexity, the largest first.
    pub files: Vec<HotspotOut>,
    /// How many files have a history, also those beyond the limit.
    pub total: u32,
    /// How many of the files in the answer are hot.
    pub hot: u32,
}

/// The descriptor of a command that only reads: no shortcut, the right `Read`.
const fn read_command(
    id: &'static str,
    title_key: &'static str,
    description_key: &'static str,
) -> CommandDescriptor {
    CommandDescriptor {
        id: CommandId::new(id),
        title_key,
        description_key,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    }
}

fn window_of(window: Option<u32>) -> u32 {
    window
        .unwrap_or(HOTSPOT_WINDOW)
        .clamp(1, HOTSPOT_WINDOW_MAX)
}

/// The share of the scans of the window, rounded up, from which a file counts as often changed.
fn change_limit(scans: u32) -> u32 {
    (scans * HOTSPOT_CHANGE_SHARE_PERCENT)
        .div_ceil(PERCENT)
        .max(1)
}

fn trend_of(file: &HotspotFile) -> Option<&'static str> {
    file.complexity_before
        .map(|before| match file.complexity.cmp(&before) {
            std::cmp::Ordering::Greater => TREND_WORSE,
            std::cmp::Ordering::Less => TREND_BETTER,
            std::cmp::Ordering::Equal => TREND_SAME,
        })
}

fn score(file: &HotspotFile) -> u64 {
    u64::from(file.changes) * u64::from(file.complexity)
}

/// Lists the files by how often they change and how complex they are.
pub struct StatsHotspots {
    pub(super) ports: Arc<HotspotPorts>,
}

impl Command for StatsHotspots {
    type Input = HotspotsInput;
    type Output = HotspotsOut;

    const DESCRIPTOR: CommandDescriptor = read_command(
        STATS_HOTSPOTS,
        STATS_HOTSPOTS_TITLE,
        STATS_HOTSPOTS_DESCRIPTION,
    );

    fn execute(&self, request: Request<'_, Self>) -> Result<HotspotsOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let input = request.input;
        let project = ProjectId::new(input.project);
        self.ports.projects.project(project)?;
        let limit = input.limit.unwrap_or(HOTSPOT_LIMIT).min(HOTSPOT_LIMIT_MAX);
        let found = self
            .ports
            .history
            .hotspots(project, window_of(input.window), limit)?;
        let change_limit = change_limit(found.scans);
        let complexity_limit = self.ports.thresholds.cyclomatic_medium_max;
        let mut files = found.files;
        files.sort_by_key(|file| (Reverse(score(file)), file.path.clone()));
        let files: Vec<HotspotOut> = files
            .iter()
            .zip(1..)
            .map(|(file, rank)| HotspotOut {
                path: file.path.clone(),
                changes: file.changes,
                complexity: file.complexity,
                complexity_before: file.complexity_before,
                trend: trend_of(file),
                loc: file.loc,
                first_type: file.first_type,
                hot: file.changes >= change_limit && file.complexity > complexity_limit,
                rank,
            })
            .collect();
        Ok(HotspotsOut {
            scans: found.scans,
            enough: found.scans >= HOTSPOT_MIN_SCANS,
            min_scans: HOTSPOT_MIN_SCANS,
            change_limit,
            complexity_limit,
            hot: u32::try_from(files.iter().filter(|file| file.hot).count()).unwrap_or(u32::MAX),
            files,
            total: found.total,
        })
    }
}

/// The input of `stats.hotspot_series`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SeriesInput {
    /// Id of the project.
    pub project: u64,
    /// Path of the file.
    pub path: String,
    /// The number of last scans; the default if left out.
    #[serde(default)]
    pub window: Option<u32>,
}

/// One scan in the series of a file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SeriesPointOut {
    /// The time of the scan, seconds since the epoch.
    pub created: i64,
    /// The highest complexity of the file at that scan; `None` before it was first seen.
    pub complexity: Option<u32>,
    /// The file had other content in this scan than before.
    pub changed: bool,
}

/// The output of `stats.hotspot_series`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SeriesOut {
    /// The scans of the window, oldest first.
    pub points: Vec<SeriesPointOut>,
}

/// Gives the series of one file over the last scans.
pub struct StatsHotspotSeries {
    pub(super) ports: Arc<HotspotPorts>,
}

impl Command for StatsHotspotSeries {
    type Input = SeriesInput;
    type Output = SeriesOut;

    const DESCRIPTOR: CommandDescriptor = read_command(
        HOTSPOT_SERIES,
        HOTSPOT_SERIES_TITLE,
        HOTSPOT_SERIES_DESCRIPTION,
    );

    fn execute(&self, request: Request<'_, Self>) -> Result<SeriesOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let input = request.input;
        let project = ProjectId::new(input.project);
        self.ports.projects.project(project)?;
        let points =
            self.ports
                .history
                .file_series(project, &input.path, window_of(input.window))?;
        Ok(SeriesOut {
            points: points
                .into_iter()
                .map(|point| SeriesPointOut {
                    created: point.created,
                    complexity: point.complexity,
                    changed: point.changed,
                })
                .collect(),
        })
    }
}
