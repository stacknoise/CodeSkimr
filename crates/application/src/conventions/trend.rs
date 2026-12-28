//! The convention step (issue #1457, ADR 0189 point 5): after a scan, the findings of the convention
//! check are counted and stored next to the key figures of that scan (`trend_points`).
//!
//! Counts are kept next to the point: the findings that the baseline does not hold, the ones it
//! holds, and of the new ones those of severity error and warning. Beside them the places of the
//! findings that the baseline does not hold are kept with the snapshot (issue #2342), so that a
//! comparison can tell which findings are new. The step runs after the snapshot, a failure is the
//! caller's to log, and it never undoes the snapshot.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Instant;

use codeskimr_domain::{Project, Snapshot, SnapshotId};

use codeskimr_codes::{Coded, Severity};

use super::data_store::CheckDataStore;
use super::model::CheckReport;
use crate::cancel::CancelToken;
use crate::consts::{LOG_CHECK_DATA_NOT_SWEPT, LOG_CHECK_DATA_SWEPT};
use crate::error::CodedError;
use crate::ports::FindingPlace;

/// The figures the convention check adds to the point of a scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConventionFigures {
    /// Findings that the baseline does not hold.
    pub new: u32,
    /// Findings that the baseline holds: the old burdens.
    pub held: u32,
    /// Of the new findings, those of severity error.
    pub errors: u32,
    /// Of the new findings, those of severity warning.
    pub warnings: u32,
    /// Where the new findings sit, each place once.
    pub places: Vec<FindingPlace>,
}

impl ConventionFigures {
    /// The counts of a finished check.
    #[must_use]
    pub fn of(report: &CheckReport) -> Self {
        let of_severity = |wanted: Severity| {
            count(
                report
                    .findings
                    .iter()
                    .filter(|finding| report.severities.of(finding.code) == wanted)
                    .count(),
            )
        };
        Self {
            new: count(report.findings.len()),
            held: count(report.known.len()),
            errors: of_severity(Severity::Error),
            warnings: of_severity(Severity::Warning),
            places: places_of(report),
        }
    }
}

/// The places of the findings that the baseline does not hold, each once and in a fixed order.
fn places_of(report: &CheckReport) -> Vec<FindingPlace> {
    let places: BTreeSet<(String, String)> = report
        .findings
        .iter()
        .map(|finding| FindingPlace::of(finding.location.path.as_str(), &finding.location.symbol))
        .map(|place| (place.path, place.name))
        .collect();
    places
        .into_iter()
        .map(|(path, name)| FindingPlace { path, name })
        .collect()
}

fn count(total: usize) -> u32 {
    u32::try_from(total).unwrap_or(u32::MAX)
}

/// Runs the convention check of a project for the step. The adapter reads the project file and the
/// files next to it.
pub trait ConventionSource: Send + Sync {
    /// The figures of the check over the whole folder of `project`; `None` for a project that is
    /// no folder (a Git project is not checked).
    ///
    /// # Errors
    /// The coded failure of the configuration, the language packs or the file discovery.
    fn figures(
        &self,
        project: &Project,
        cancel: &CancelToken,
    ) -> Result<Option<ConventionFigures>, CodedError>;
}

/// Keeps the figures of the check next to the point of the scan.
pub trait ConventionStore: Send + Sync {
    /// Writes `figures` into the newest point of `snapshot`. A snapshot without a point (written
    /// before ADR 0189) gets none.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn record_conventions(
        &self,
        snapshot: SnapshotId,
        figures: &ConventionFigures,
    ) -> Result<(), CodedError>;

    /// Whether the figures of `snapshot` were stored by a finished check.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn has_figures(&self, snapshot: SnapshotId) -> Result<bool, CodedError>;
}

/// Counts the findings of the convention check after a scan.
pub struct ConventionStep {
    source: Arc<dyn ConventionSource>,
    store: Arc<dyn ConventionStore>,
    /// The store of the check data and the key of the data in use, to delete the rest (ADR 0303).
    sweep: Option<(Arc<dyn CheckDataStore>, String)>,
}

impl ConventionStep {
    /// A step that checks with `source` and writes to `store`.
    #[must_use]
    pub fn new(source: Arc<dyn ConventionSource>, store: Arc<dyn ConventionStore>) -> Self {
        Self {
            source,
            store,
            sweep: None,
        }
    }

    /// After a check, deletes the check data of `store` that has another key than `key` or that no
    /// stored snapshot holds (ADR 0303). The snapshot of the scan is stored by then, so the rows
    /// of its files stay.
    #[must_use]
    pub fn with_sweep(mut self, store: Arc<dyn CheckDataStore>, key: String) -> Self {
        self.sweep = Some((store, key));
        self
    }

    /// Deletes the unused check data; a failure is logged, the next scan tries again.
    fn sweep_check_data(&self, project: &Project) {
        let Some((store, key)) = &self.sweep else {
            return;
        };
        let started = Instant::now();
        match store.sweep_check_data(project.id, key) {
            Ok(rows) => tracing::info!(
                event = LOG_CHECK_DATA_SWEPT,
                rows,
                elapsed_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX)
            ),
            Err(error) => {
                tracing::warn!(event = LOG_CHECK_DATA_NOT_SWEPT, code = error.code().id());
            }
        }
    }

    /// Counts and stores the figures of `snapshot`. A scan that found nothing changed (`unchanged`)
    /// keeps the figures of its snapshot, the files are the same, unless no check has stored any
    /// yet (the earlier check failed or was cancelled): then the check runs again (issue #2422).
    ///
    /// # Errors
    /// The failure of the source or the store.
    pub fn run(
        &self,
        project: &Project,
        snapshot: &Snapshot,
        unchanged: bool,
        cancel: &CancelToken,
    ) -> Result<(), CodedError> {
        if unchanged && self.store.has_figures(snapshot.id)? {
            return Ok(());
        }
        if let Some(figures) = self.source.figures(project, cancel)? {
            self.store.record_conventions(snapshot.id, &figures)?;
        }
        self.sweep_check_data(project);
        Ok(())
    }
}

#[cfg(test)]
mod tests;
