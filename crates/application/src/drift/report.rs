//! The report of the drift (ADR 0219): the series of the figures over the scans, the markers for
//! a new program version and for changed rules, and the table "now / 30 days ago / 6 months ago".
//!
//! `stats.drift`, `codeskimr drift` and the MCP tool `get_drift` give this one answer. It is a pure
//! function over the stored points, so every door can test it without a store.

use serde::{Deserialize, Serialize};

use super::{DriftHistory, DriftPoint};
use crate::consts::{
    DRIFT_DAYS_HALF_YEAR, DRIFT_DAYS_MONTH, DRIFT_FIGURE_COUNT, DRIFT_GROUP_DAY, DRIFT_GROUP_SCAN,
    DRIFT_GROUP_WEEK, DRIFT_PAIR, DRIFT_SAME_TOLERANCE_PERCENT, DRIFT_SCHEMA, PERCENT_BASE,
    SECONDS_PER_DAY, WEEK_DAYS,
};
use crate::error::CodedError;
use codeskimr_domain::ProjectId;

/// How the points of the series are put together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Grouping {
    /// One point for every scan.
    #[default]
    Scan,
    /// The last scan of each day.
    Day,
    /// The last scan of each week.
    Week,
}

impl Grouping {
    /// The word on the wire and the command line.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Scan => DRIFT_GROUP_SCAN,
            Self::Day => DRIFT_GROUP_DAY,
            Self::Week => DRIFT_GROUP_WEEK,
        }
    }

    /// The grouping with that word.
    #[must_use]
    pub fn from_label(label: &str) -> Option<Self> {
        [Self::Scan, Self::Day, Self::Week]
            .into_iter()
            .find(|grouping| grouping.label() == label)
    }

    /// The seconds a group spans; zero for one point per scan.
    fn span(self) -> i64 {
        match self {
            Self::Scan => 0,
            Self::Day => SECONDS_PER_DAY,
            Self::Week => SECONDS_PER_DAY * WEEK_DAYS,
        }
    }
}

/// What the caller asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriftRequest {
    /// The last days to show; all scans if `None`.
    pub window_days: Option<u32>,
    /// How the points are put together.
    pub grouping: Grouping,
    /// The time of the question, seconds since the epoch.
    pub now: i64,
}

/// A figure of the drift.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Figure {
    /// Layer violations that the baseline does not hold.
    LayerViolationsNew,
    /// Layer violations that the baseline holds: the old burdens.
    LayerViolationsOld,
    /// Rings of modules.
    ModuleCycles,
    /// The sum of the efferent coupling of all symbols.
    CouplingCe,
}

impl Figure {
    /// Every figure, in the order of the report.
    pub const ALL: [Self; DRIFT_FIGURE_COUNT] = [
        Self::LayerViolationsNew,
        Self::LayerViolationsOld,
        Self::ModuleCycles,
        Self::CouplingCe,
    ];

    fn of(self, point: &DriftPoint) -> Option<u32> {
        match self {
            Self::LayerViolationsNew => point.layer_violations_new,
            Self::LayerViolationsOld => point.layer_violations_old,
            Self::ModuleCycles => point.module_cycles,
            Self::CouplingCe => Some(point.ce_sum),
        }
    }
}

/// One point of a series. `value` is `None` where the figure could not be counted: a gap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SeriesPoint {
    /// The time of the scan, seconds since the epoch.
    pub at: i64,
    /// The figure at that scan.
    pub value: Option<u32>,
}

/// The series of one figure, oldest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Series {
    /// The figure.
    pub figure: Figure,
    /// Its points.
    pub points: Vec<SeriesPoint>,
}

/// What a marker says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MarkerKind {
    /// The scan was made by another version of the program.
    ProgramVersion,
    /// The layers, the rules or the baseline were not those of the scan before.
    RulesChanged,
}

/// A line in the chart at the time of a scan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Marker {
    /// The time of the scan, seconds since the epoch.
    pub at: i64,
    /// What changed.
    pub kind: MarkerKind,
    /// The version of the program for a marker of that kind.
    pub program_version: Option<String>,
}

/// How a figure moved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    /// Lower than before.
    Better,
    /// Higher than before.
    Worse,
    /// The same within the tolerance.
    Same,
    /// There is nothing to compare with.
    Unknown,
}

/// One row of the table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Row {
    /// The figure.
    pub figure: Figure,
    /// The newest value.
    pub now: Option<u32>,
    /// The value of the last scan 30 days ago or before.
    pub days_30: Option<u32>,
    /// The value of the last scan 180 days ago or before.
    pub days_180: Option<u32>,
    /// `now` against `days_30`, or against `days_180` if there is no value 30 days ago.
    pub verdict: Verdict,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DriftReport {
    /// The version of this answer.
    pub schema: u32,
    /// The grouping the series was made with.
    pub grouping: &'static str,
    /// How many scans are in the window.
    pub scans: u32,
    /// The time of the first scan that has a point at all; `None` before the first one.
    pub first_at: Option<i64>,
    /// One series for every figure.
    pub series: Vec<Series>,
    /// The markers inside the window.
    pub markers: Vec<Marker>,
    /// The table.
    pub rows: Vec<Row>,
}

/// The report of the points a project has stored.
///
/// # Errors
/// `PRJ-201` for an unknown project, otherwise a coded failure of the `STO` group.
pub fn drift_report(
    history: &dyn DriftHistory,
    project: ProjectId,
    request: &DriftRequest,
) -> Result<DriftReport, CodedError> {
    Ok(report_of(&history.drift_points(project)?, request))
}

/// The report of `points`, oldest first.
#[must_use]
pub fn report_of(points: &[DriftPoint], request: &DriftRequest) -> DriftReport {
    let since = request
        .window_days
        .map(|days| request.now - i64::from(days) * SECONDS_PER_DAY);
    let first = points
        .iter()
        .position(|point| since.is_none_or(|from| point.created >= from))
        .unwrap_or(points.len());
    let window = points.get(first..).unwrap_or_default();
    let grouped = grouped(window, request.grouping);
    DriftReport {
        schema: DRIFT_SCHEMA,
        grouping: request.grouping.label(),
        scans: u32::try_from(window.len()).unwrap_or(u32::MAX),
        first_at: points.first().map(|point| point.created),
        series: Figure::ALL
            .iter()
            .map(|figure| Series {
                figure: *figure,
                points: grouped
                    .iter()
                    .map(|point| SeriesPoint {
                        at: point.created,
                        value: figure.of(point),
                    })
                    .collect(),
            })
            .collect(),
        markers: markers(points, first),
        rows: Figure::ALL
            .iter()
            .map(|figure| row(*figure, points, request.now))
            .collect(),
    }
}

/// The points of the window with the last one of each group.
fn grouped(window: &[DriftPoint], grouping: Grouping) -> Vec<&DriftPoint> {
    let span = grouping.span();
    let mut kept: Vec<&DriftPoint> = Vec::new();
    for point in window {
        let same_group = span > 0
            && kept.last().is_some_and(|last| {
                last.created.div_euclid(span) == point.created.div_euclid(span)
            });
        if same_group {
            kept.pop();
        }
        kept.push(point);
    }
    kept
}

/// The markers of the points from `first` on; a point is compared with the one before it, also
/// when that one lies before the window.
fn markers(points: &[DriftPoint], first: usize) -> Vec<Marker> {
    let mut found = Vec::new();
    for (at, pair) in points.windows(DRIFT_PAIR).enumerate() {
        let [before, point] = pair else {
            continue;
        };
        if at + 1 < first {
            continue;
        }
        if before.program_version != point.program_version {
            found.push(Marker {
                at: point.created,
                kind: MarkerKind::ProgramVersion,
                program_version: Some(point.program_version.clone()),
            });
        }
        let known = before.rules_digest.is_some() && point.rules_digest.is_some();
        if known && before.rules_digest != point.rules_digest {
            found.push(Marker {
                at: point.created,
                kind: MarkerKind::RulesChanged,
                program_version: None,
            });
        }
    }
    found
}

/// The value of `figure` at the last scan at or before `at`.
fn value_at(figure: Figure, points: &[DriftPoint], at: i64) -> Option<u32> {
    points
        .iter()
        .rev()
        .find(|point| point.created <= at)
        .and_then(|point| figure.of(point))
}

fn row(figure: Figure, points: &[DriftPoint], now: i64) -> Row {
    let newest = points.last().and_then(|point| figure.of(point));
    let days_30 = value_at(figure, points, now - DRIFT_DAYS_MONTH * SECONDS_PER_DAY);
    let days_180 = value_at(figure, points, now - DRIFT_DAYS_HALF_YEAR * SECONDS_PER_DAY);
    Row {
        figure,
        now: newest,
        days_30,
        days_180,
        verdict: verdict(newest, days_30.or(days_180)),
    }
}

/// Lower is better for every figure; a change within the tolerance is the same.
pub(super) fn verdict(now: Option<u32>, before: Option<u32>) -> Verdict {
    let (Some(now), Some(before)) = (now, before) else {
        return Verdict::Unknown;
    };
    let moved = u64::from(now.abs_diff(before)) * PERCENT_BASE;
    if moved <= u64::from(before) * DRIFT_SAME_TOLERANCE_PERCENT {
        Verdict::Same
    } else if now < before {
        Verdict::Better
    } else {
        Verdict::Worse
    }
}
