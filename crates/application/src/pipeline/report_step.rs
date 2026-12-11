//! Stores what a scan says about itself, after its snapshot is written (ADR 0072, decision 9).

use std::sync::Arc;

use codeskimr_codes::{Coded, ErrorCode};

use crate::consts::LOG_REPORT_NOT_READ;
use codeskimr_domain::{ScanLevel, ScanOrigin, Snapshot, Timestamp};

use crate::level2::{LanguageReport, Level2Outcome, Skipped};
use crate::ports::{
    Clock, LanguageLine, LanguageOutcome, LastScan, Level2Report, ReportWrite, ScanReportStore,
};
use codeskimr_domain::SkipReason;

/// Writes the report of a finished scan. A failure never undoes the snapshot: the caller turns it
/// into the warning `PRJ-502`.
pub struct ReportStep {
    store: Arc<dyn ScanReportStore>,
    clock: Arc<dyn Clock>,
}

impl ReportStep {
    /// A step that writes to `store` and reads the time of the pass from `clock`.
    #[must_use]
    pub fn new(store: Arc<dyn ScanReportStore>, clock: Arc<dyn Clock>) -> Self {
        Self { store, clock }
    }

    /// Stores the report of the scan that wrote `snapshot`. `level2` is `Some` only if the second
    /// pass ran, so a scan without it leaves the earlier level 2 report as it is. `changed` is
    /// false for a scan that found nothing changed and for a pass of level 2 on a snapshot that is
    /// already stored: they do not move the time of the last change.
    ///
    /// # Errors
    /// `PRJ-502` if the report could not be stored.
    pub fn store(
        &self,
        snapshot: &Snapshot,
        origin: ScanOrigin,
        level2: Option<&[LanguageReport]>,
        (changed, partial): (bool, bool),
    ) -> Result<(), ErrorCode> {
        self.store_lines(snapshot, origin, level2.map(lines_of), (changed, partial))
    }

    /// Like [`ReportStep::store`], with the lines of the second pass already made.
    ///
    /// # Errors
    /// `PRJ-502` if the report could not be stored.
    pub fn store_lines(
        &self,
        snapshot: &Snapshot,
        origin: ScanOrigin,
        lines: Option<Vec<LanguageLine>>,
        (changed, partial): (bool, bool),
    ) -> Result<(), ErrorCode> {
        let now = self.clock.now();
        let lines = lines.map(|fresh| stamped(fresh, now));
        let lines = match lines {
            Some(fresh) if partial => Some(self.merged(snapshot, fresh)),
            other => other,
        };
        let checked = lines.as_deref().is_some_and(any_checked);
        let write = ReportWrite {
            project: snapshot.project,
            last: LastScan {
                at: snapshot.created,
                changed_at: self.changed_at(snapshot, changed),
                level: if checked {
                    ScanLevel::Two
                } else {
                    ScanLevel::One
                },
                origin,
            },
            level2: lines.map(|languages| Level2Report {
                at: now,
                origin,
                languages,
            }),
        };
        self.store
            .store_report(&write)
            .map_err(|_| ErrorCode::ScanReportNotStored)
    }
}

impl ReportStep {
    /// The time of the last change: the snapshot's own if the scan changed something or nothing
    /// is stored, else the stored one.
    fn changed_at(&self, snapshot: &Snapshot, changed: bool) -> Timestamp {
        if changed {
            return snapshot.created;
        }
        let stored = self.store.report(snapshot.project).unwrap_or_else(|cause| {
            tracing::warn!(event = LOG_REPORT_NOT_READ, code = cause.code().id());
            None
        });
        stored.map_or(snapshot.created, |report| report.last.changed_at)
    }

    /// The lines of the stored report with those of `fresh` in place of the same languages: a run
    /// for one language leaves what the report says about the others as it is.
    fn merged(&self, snapshot: &Snapshot, fresh: Vec<LanguageLine>) -> Vec<LanguageLine> {
        let stored = self.store.report(snapshot.project).unwrap_or_else(|cause| {
            tracing::warn!(event = LOG_REPORT_NOT_READ, code = cause.code().id());
            None
        });
        let mut lines = stored
            .and_then(|report| report.level2)
            .map(|level2| level2.languages)
            .unwrap_or_default();
        for line in fresh {
            match lines.iter_mut().find(|old| old.language == line.language) {
                Some(old) => *old = line,
                None => lines.push(line),
            }
        }
        lines
    }
}

/// The lines of the run that ends at `now`: each gets that time unless it has one already.
fn stamped(mut lines: Vec<LanguageLine>, now: Timestamp) -> Vec<LanguageLine> {
    for line in &mut lines {
        line.at.get_or_insert(now);
    }
    lines
}

fn any_checked(lines: &[LanguageLine]) -> bool {
    lines
        .iter()
        .any(|line| matches!(line.outcome, LanguageOutcome::Checked { .. }))
}

fn lines_of(reports: &[LanguageReport]) -> Vec<LanguageLine> {
    reports
        .iter()
        .map(|report| LanguageLine {
            language: report.language.clone(),
            outcome: outcome_of(&report.outcome),
            at: None,
        })
        .collect()
}

/// The stored form of an outcome: counts and keys only, no tool problem text.
fn outcome_of(outcome: &Level2Outcome) -> LanguageOutcome {
    match outcome {
        Level2Outcome::Checked {
            files,
            stale,
            failed_workspaces,
            ..
        } => LanguageOutcome::Checked {
            files: *files,
            stale: *stale,
            failed_workspaces: *failed_workspaces,
        },
        Level2Outcome::Skipped(skipped) => skipped_outcome(skipped),
    }
}

fn skipped_outcome(skipped: &Skipped) -> LanguageOutcome {
    match (skipped.reason(), skipped) {
        (Some(reason), _) => LanguageOutcome::Skipped(reason),
        (None, Skipped::Failed(code)) => LanguageOutcome::Failed(*code),
        // `reason` is `None` only for a failure.
        (None, _) => LanguageOutcome::Skipped(SkipReason::Cancelled),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use codeskimr_domain::{LanguageId, ProjectId, ScanMode, SnapshotId, SnapshotStats, Timestamp};

    use super::*;
    use crate::error::CodedError;
    use crate::ports::{ReportWrite, ScanReport, ToolIssue, ToolProblem};

    /// What was written, and the lines of the second pass that the store already holds.
    struct Keep(Mutex<Vec<ReportWrite>>, Vec<LanguageLine>);

    impl ScanReportStore for Keep {
        fn store_report(&self, write: &ReportWrite) -> Result<(), CodedError> {
            self.0.lock().unwrap().push(write.clone());
            Ok(())
        }

        fn report(&self, _: ProjectId) -> Result<Option<ScanReport>, CodedError> {
            let held = |languages: &Vec<LanguageLine>| ScanReport {
                level2: Some(Level2Report {
                    languages: languages.clone(),
                    at: Timestamp(900),
                    origin: ScanOrigin::Terminal,
                }),
                last: LastScan {
                    level: ScanLevel::One,
                    at: Timestamp(900),
                    changed_at: Timestamp(800),
                    origin: ScanOrigin::Terminal,
                },
            };
            Ok((!self.1.is_empty()).then(|| held(&self.1)))
        }
    }

    struct Noon;

    impl Clock for Noon {
        fn now(&self) -> Timestamp {
            Timestamp(1200)
        }
    }

    fn snapshot() -> Snapshot {
        Snapshot {
            id: SnapshotId::new(3),
            project: ProjectId::new(1),
            commit: None,
            created: Timestamp(1000),
            mode: ScanMode::Full,
            stats: SnapshotStats::default(),
        }
    }

    fn report(language: &str, outcome: Level2Outcome) -> LanguageReport {
        LanguageReport {
            language: LanguageId::new(language).unwrap(),
            outcome,
        }
    }

    fn stored(level2: Option<&[LanguageReport]>) -> ReportWrite {
        let keep = Arc::new(Keep(Mutex::default(), Vec::new()));
        let step = ReportStep::new(keep.clone(), Arc::new(Noon));
        step.store(&snapshot(), ScanOrigin::Browser, level2, (true, false))
            .unwrap();
        let writes = keep.0.lock().unwrap();
        writes[0].clone()
    }

    #[test]
    fn a_scan_that_changed_nothing_keeps_the_time_of_the_last_change() {
        let held = vec![LanguageLine {
            language: LanguageId::new("rust").unwrap(),
            outcome: LanguageOutcome::Skipped(SkipReason::Stale),
            at: Some(Timestamp(850)),
        }];
        let keep = Arc::new(Keep(Mutex::default(), held));
        let step = ReportStep::new(keep.clone(), Arc::new(Noon));
        step.store(&snapshot(), ScanOrigin::Browser, None, (false, false))
            .unwrap();
        step.store(&snapshot(), ScanOrigin::Browser, None, (true, false))
            .unwrap();
        let writes = keep.0.lock().unwrap();
        assert_eq!(writes[0].last.at, Timestamp(1000));
        assert_eq!(writes[0].last.changed_at, Timestamp(800));
        assert_eq!(writes[1].last.changed_at, Timestamp(1000));
    }

    #[test]
    fn a_scan_without_the_pass_is_level_one_and_carries_no_second_report() {
        let write = stored(None);
        assert_eq!(write.last.level, ScanLevel::One);
        assert_eq!(write.last.at, Timestamp(1000));
        assert_eq!(write.level2, None);
    }

    #[test]
    fn one_checked_language_makes_the_scan_level_two_and_the_pass_gets_the_time_of_the_clock() {
        let checked = Level2Outcome::Checked {
            files: 5,
            stale: 1,
            mapped: 40,
            dropped: 2,
            outside_scan: 0,
            failed_workspaces: 0,
        };
        let write = stored(Some(&[
            report("csharp", checked),
            report("go", Level2Outcome::Skipped(Skipped::Stale)),
        ]));
        assert_eq!(write.last.level, ScanLevel::Two);
        let level2 = write.level2.unwrap();
        assert_eq!(level2.at, Timestamp(1200));
        assert_eq!(level2.origin, ScanOrigin::Browser);
        assert_eq!(
            level2.languages[0].outcome,
            LanguageOutcome::Checked {
                files: 5,
                stale: 1,
                failed_workspaces: 0
            }
        );
        assert_eq!(
            level2.languages[1].outcome,
            LanguageOutcome::Skipped(SkipReason::Stale)
        );
    }

    #[test]
    fn nothing_checked_stays_level_one_and_keeps_reasons_and_codes_but_no_tool_text() {
        let problem = ToolProblem {
            program: "scip-dotnet".to_owned(),
            issue: ToolIssue::Missing,
        };
        let write = stored(Some(&[
            report(
                "csharp",
                Level2Outcome::Skipped(Skipped::Unavailable(vec![problem])),
            ),
            report("java", Level2Outcome::Skipped(Skipped::NotConfirmed)),
            report("go", Level2Outcome::Skipped(Skipped::NoProjectFile)),
            report(
                "rust",
                Level2Outcome::Skipped(Skipped::Failed(ErrorCode::ScanReportNotStored)),
            ),
        ]));
        assert_eq!(write.last.level, ScanLevel::One);
        let outcomes: Vec<_> = write
            .level2
            .unwrap()
            .languages
            .into_iter()
            .map(|l| l.outcome)
            .collect();
        assert_eq!(
            outcomes,
            [
                LanguageOutcome::Skipped(SkipReason::ToolsUnavailable),
                LanguageOutcome::Skipped(SkipReason::NotConfirmed),
                LanguageOutcome::Skipped(SkipReason::NoProjectFile),
                LanguageOutcome::Failed(ErrorCode::ScanReportNotStored),
            ]
        );
    }

    fn held(language: &str) -> LanguageLine {
        LanguageLine {
            language: LanguageId::new(language).unwrap(),
            outcome: LanguageOutcome::Skipped(SkipReason::NotConfirmed),
            at: Some(Timestamp(100)),
        }
    }

    fn checked_files(files: u64) -> Level2Outcome {
        Level2Outcome::Checked {
            files,
            stale: 0,
            mapped: 0,
            dropped: 0,
            outside_scan: 0,
            failed_workspaces: 0,
        }
    }

    #[test]
    fn a_run_for_one_language_replaces_only_its_line() {
        let seeded = Arc::new(Keep(Mutex::default(), vec![held("c"), held("java")]));
        let step = ReportStep::new(seeded.clone(), Arc::new(Noon));
        let checked = report("c", checked_files(3));
        step.store(
            &snapshot(),
            ScanOrigin::Browser,
            Some(&[checked]),
            (true, true),
        )
        .unwrap();
        let write = seeded.0.lock().unwrap()[0].clone();
        let languages = write.level2.unwrap().languages;
        assert_eq!(languages.len(), 2);
        assert!(matches!(
            languages[0].outcome,
            LanguageOutcome::Checked { files: 3, .. }
        ));
        assert!(matches!(languages[1].outcome, LanguageOutcome::Skipped(_)));
        assert_eq!(write.last.level, ScanLevel::Two);
        assert_eq!(
            languages[0].at,
            Some(Timestamp(1200)),
            "the run stamps its line"
        );
        assert_eq!(
            languages[1].at,
            Some(Timestamp(100)),
            "the other line keeps its time"
        );
    }
}
