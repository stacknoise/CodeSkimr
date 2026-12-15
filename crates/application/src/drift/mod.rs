//! The drift step (ADR 0219): after a scan, the layer violations and the cycles of the newest
//! snapshot are counted and stored next to the key figures of that scan (`trend_points`).
//!
//! The step is a read-model step like the alert step. It runs after the snapshot (and after the
//! second pass, which makes more references certain), a failure is the caller's to log, and it
//! never undoes the snapshot.

use std::sync::Arc;

use codeskimr_domain::{Project, ProjectId, Snapshot, SnapshotId};

use crate::error::CodedError;
use crate::rules::{Outcome, RuleKind, RulesReport};

/// The figures a scan adds to its point of the trend (ADR 0219 point 1). `None` is "could not be
/// counted" (no layers, the cycle rule is off, the rules could not be read), a gap in the chart and
/// never a 0.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DriftFigures {
    /// Violations of the layer rule that are not held in the baseline.
    pub layer_violations_new: Option<u32>,
    /// Violations of the layer rule that the baseline holds: the old burdens.
    pub layer_violations_old: Option<u32>,
    /// Rings of two or more modules.
    pub module_cycles: Option<u32>,
    /// Digest of the layer and rule configuration the scan was judged with.
    pub rules_digest: Option<String>,
}

impl DriftFigures {
    /// The figures that a judgement of the rules makes, with the digest of what it was made by.
    #[must_use]
    pub fn of(report: &RulesReport, digest: String) -> Self {
        let layers = outcomes_of(report, RuleKind::Layers);
        let cycles = outcomes_of(report, RuleKind::Cycles);
        Self {
            layer_violations_new: layers
                .as_deref()
                .map(|found| count(found, Outcome::new_violations)),
            layer_violations_old: layers.as_deref().map(|found| {
                count(found, |outcome| {
                    outcome.violations.len() - outcome.new_violations()
                })
            }),
            module_cycles: cycles
                .as_deref()
                .map(|found| count(found, |outcome| outcome.violations.len())),
            rules_digest: Some(digest),
        }
    }
}

/// The outcomes of one kind of rule; `None` if the report has no rule of that kind.
fn outcomes_of(report: &RulesReport, kind: RuleKind) -> Option<Vec<&Outcome>> {
    let found: Vec<&Outcome> = report
        .outcomes
        .iter()
        .filter(|outcome| outcome.kind == kind)
        .collect();
    (!found.is_empty()).then_some(found)
}

fn count(found: &[&Outcome], per_outcome: impl Fn(&Outcome) -> usize) -> u32 {
    let total: usize = found.iter().map(|outcome| per_outcome(outcome)).sum();
    u32::try_from(total).unwrap_or(u32::MAX)
}

/// Judges the rules of a project for the step. The adapter reads the project file next to the code.
pub trait DriftSource: Send + Sync {
    /// The digest of the layers, the rules and the baseline of `project` as they are now.
    ///
    /// # Errors
    /// `CFG-101` / `CFG-102` if the project file cannot be read.
    fn digest(&self, project: &Project) -> Result<String, CodedError>;

    /// The figures of `snapshot`, judged by the rules as they are now.
    ///
    /// # Errors
    /// A coded failure of the `STO` group or `CFG-101` / `CFG-102`.
    fn figures(&self, project: &Project, snapshot: SnapshotId) -> Result<DriftFigures, CodedError>;
}

/// Keeps the figures of the drift next to the point of the scan.
pub trait DriftStore: Send + Sync {
    /// The digest that the newest point of `snapshot` was judged with; `None` if it has none.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn stored_digest(&self, snapshot: SnapshotId) -> Result<Option<String>, CodedError>;

    /// Writes `figures` into the newest point of `snapshot`. A snapshot without a point (written
    /// before ADR 0189) gets none.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn record_drift(&self, snapshot: SnapshotId, figures: &DriftFigures) -> Result<(), CodedError>;
}

/// What one run of the step did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriftRun {
    /// The figures were counted and stored.
    Recorded,
    /// The scan found nothing changed and the rules are the same: the copied figures stand.
    Kept,
}

/// Counts the drift figures after a scan.
pub struct DriftStep {
    source: Arc<dyn DriftSource>,
    store: Arc<dyn DriftStore>,
}

impl DriftStep {
    /// A step that judges with `source` and writes to `store`.
    #[must_use]
    pub fn new(source: Arc<dyn DriftSource>, store: Arc<dyn DriftStore>) -> Self {
        Self { source, store }
    }

    /// Counts and stores the figures of `snapshot`. A scan that found nothing changed (`unchanged`)
    /// counts again only if the rules are not those of the copied figures (ADR 0219 point 2).
    ///
    /// # Errors
    /// The failure of the source or the store.
    pub fn run(
        &self,
        project: &Project,
        snapshot: &Snapshot,
        unchanged: bool,
    ) -> Result<DriftRun, CodedError> {
        if unchanged && self.store.stored_digest(snapshot.id)? == Some(self.source.digest(project)?)
        {
            return Ok(DriftRun::Kept);
        }
        let figures = self.source.figures(project, snapshot.id)?;
        self.store.record_drift(snapshot.id, &figures)?;
        Ok(DriftRun::Recorded)
    }
}

/// One point of the drift: the figures of a scan that the report draws.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriftPoint {
    /// The time of the scan, seconds since the epoch.
    pub created: i64,
    /// The version of the program that made the scan.
    pub program_version: String,
    /// Layer violations not held by the baseline; `None` if they could not be counted.
    pub layer_violations_new: Option<u32>,
    /// Layer violations held by the baseline.
    pub layer_violations_old: Option<u32>,
    /// Rings of modules.
    pub module_cycles: Option<u32>,
    /// The sum of the efferent coupling of the snapshot.
    pub ce_sum: u32,
    /// The digest of the rules the figures were judged by.
    pub rules_digest: Option<String>,
}

/// Reads the points of a project (adapter: `codeskimr_storage`).
pub trait DriftHistory: Send + Sync {
    /// Every point of `project`, one per scan, oldest first.
    ///
    /// # Errors
    /// `PRJ-201` for an unknown project, otherwise a coded failure of the `STO` group.
    fn drift_points(&self, project: ProjectId) -> Result<Vec<DriftPoint>, CodedError>;
}

pub use report::{
    DriftReport, DriftRequest, Figure, Grouping, Marker, MarkerKind, Row, Series, SeriesPoint,
    Verdict, drift_report, report_of,
};

mod report;
#[cfg(test)]
mod report_tests;
#[cfg(test)]
pub(crate) mod tests;
