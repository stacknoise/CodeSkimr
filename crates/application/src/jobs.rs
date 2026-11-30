//! Jobs of other processes (ADR 0120): what a process writes into the register while it scans, and
//! the events the server derives from the rows of the others.

use std::collections::BTreeMap;

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{JobId, JobRef, JobStatus, ProjectId, SnapshotId};

use crate::events::{Event, JobChanged, ScanProgressed, ScanStopped, StopReason};
use crate::ports::{JobEnd, JobProgress, JobRow};

/// The progress that `event` reports for the scan of `project`; none for any other event.
#[must_use]
pub fn progress_of(event: &Event, project: ProjectId) -> Option<JobProgress> {
    match event {
        Event::ScanProgressed(report) if report.project == project => Some(JobProgress {
            stage: Some(report.stage),
            done: report.done,
            total: report.total,
            stage_elapsed_ms: report.elapsed_ms,
        }),
        _ => None,
    }
}

/// How a scan ended, for the register: a snapshot (`snapshot` of a finished scan), or a code.
#[must_use]
pub fn end_of(outcome: Result<SnapshotId, ErrorCode>) -> JobEnd {
    match outcome {
        Ok(snapshot) => JobEnd {
            status: JobStatus::Finished,
            code: None,
            snapshot: Some(snapshot),
        },
        Err(ErrorCode::ScanCancelled) => JobEnd {
            status: JobStatus::Cancelled,
            code: None,
            snapshot: None,
        },
        Err(code) => JobEnd {
            status: JobStatus::Failed,
            code: Some(code),
            snapshot: None,
        },
    }
}

/// The events that tell what changed between two readings of the register, for the rows of
/// other processes only (the caller leaves out its own). A job that is closed and was not seen
/// running is history and tells nothing.
#[must_use]
pub fn changes(previous: &BTreeMap<JobId, JobRow>, now: &[JobRow]) -> Vec<Event> {
    let mut events = Vec::new();
    for row in now {
        let before = previous.get(&row.id);
        if before.is_none() && !row.status.is_running() {
            continue;
        }
        if before.is_none_or(|seen| seen.status != row.status) {
            events.push(Event::JobChanged(JobChanged {
                job: JobRef::Register(row.id),
                kind: row.kind,
                project: row.project,
                origin: row.origin,
                status: row.status,
                code: row.code,
                snapshot: row.snapshot,
            }));
        }
        if row.status.is_running() && before.is_none_or(|seen| seen.progress != row.progress) {
            events.extend(progress_event(row));
        }
        events.extend(stopped_event(row, before));
    }
    events
}

fn progress_event(row: &JobRow) -> Option<Event> {
    let stage = row.progress.stage?;
    Some(Event::ScanProgressed(ScanProgressed {
        project: row.project,
        stage,
        done: row.progress.done,
        total: row.progress.total,
        elapsed_ms: row.progress.stage_elapsed_ms,
        step: None,
    }))
}

/// A scan that was cancelled or failed is also a `ScanStopped`, so that the screens that show a
/// failure need no new case. A lost scan has no code and is a `JobChanged` only.
fn stopped_event(row: &JobRow, before: Option<&JobRow>) -> Option<Event> {
    if before.is_some_and(|seen| seen.status == row.status) {
        return None;
    }
    let reason = match (row.status, row.code) {
        (JobStatus::Cancelled, _) => StopReason::Cancelled,
        (JobStatus::Failed, Some(code)) => StopReason::Failed(code),
        _ => return None,
    };
    Some(Event::ScanStopped(ScanStopped {
        project: row.project,
        reason,
    }))
}

#[cfg(test)]
mod tests {
    use codeskimr_domain::{JobKind, ScanMode, ScanOrigin};

    use super::*;
    use crate::stage::StageKind;

    fn row(id: u64, status: JobStatus, done: u32) -> JobRow {
        JobRow {
            id: JobId::new(id),
            kind: JobKind::Scan,
            project: ProjectId::new(3),
            origin: ScanOrigin::Terminal,
            mode: ScanMode::Full,
            owner: String::from("other"),
            status,
            progress: JobProgress {
                stage: Some(StageKind::Analyze),
                done,
                total: 10,
                stage_elapsed_ms: 5,
            },
            started_ms: 1,
            updated_ms: 2,
            ended_ms: None,
            code: None,
            snapshot: None,
        }
    }

    fn seen(rows: &[JobRow]) -> BTreeMap<JobId, JobRow> {
        rows.iter().map(|row| (row.id, row.clone())).collect()
    }

    #[test]
    fn a_new_running_row_is_a_change_and_a_progress() {
        let events = changes(&BTreeMap::new(), &[row(1, JobStatus::Running, 2)]);
        assert!(matches!(events[0], Event::JobChanged(_)));
        assert!(matches!(events[1], Event::ScanProgressed(_)));
        assert_eq!(events.len(), 2);
    }

    #[test]
    fn a_row_that_did_not_change_tells_nothing() {
        let rows = [row(1, JobStatus::Running, 2)];
        assert_eq!(changes(&seen(&rows), &rows), [] as [Event; 0]);
    }

    #[test]
    fn more_progress_is_one_progress_event() {
        let before = seen(&[row(1, JobStatus::Running, 2)]);
        let events = changes(&before, &[row(1, JobStatus::Running, 5)]);
        assert_eq!(events.len(), 1);
        assert!(matches!(&events[0], Event::ScanProgressed(report) if report.done == 5));
    }

    #[test]
    fn a_finished_job_is_a_change_only() {
        let before = seen(&[row(1, JobStatus::Running, 2)]);
        let events = changes(&before, &[row(1, JobStatus::Finished, 10)]);
        assert_eq!(events.len(), 1);
        assert!(
            matches!(&events[0], Event::JobChanged(changed) if changed.status == JobStatus::Finished)
        );
    }

    #[test]
    fn a_cancelled_or_failed_job_is_also_a_stopped_scan() {
        let before = seen(&[row(1, JobStatus::Running, 2)]);
        let mut failed = row(1, JobStatus::Failed, 2);
        failed.code = Some(ErrorCode::ScanCancelled);
        let events = changes(&before, &[row(1, JobStatus::Cancelled, 2)]);
        assert!(matches!(events.last(), Some(Event::ScanStopped(_))));
        let events = changes(&before, &[row(1, JobStatus::Lost, 2)]);
        assert!(matches!(events.last(), Some(Event::JobChanged(_))));
        let events = changes(&before, &[failed]);
        assert!(matches!(events.last(), Some(Event::ScanStopped(_))));
    }

    #[test]
    fn a_closed_row_that_was_never_seen_running_is_history() {
        assert_eq!(
            changes(&BTreeMap::new(), &[row(1, JobStatus::Finished, 10)]),
            [] as [Event; 0]
        );
    }

    #[test]
    fn the_end_of_a_scan_is_named_by_its_outcome() {
        assert_eq!(end_of(Ok(SnapshotId::new(4))).status, JobStatus::Finished);
        assert_eq!(
            end_of(Err(ErrorCode::ScanCancelled)).status,
            JobStatus::Cancelled
        );
        let failed = end_of(Err(ErrorCode::SnapshotInProgress));
        assert_eq!(failed.status, JobStatus::Failed);
        assert_eq!(failed.code, Some(ErrorCode::SnapshotInProgress));
    }

    #[test]
    fn progress_of_other_projects_is_left_out() {
        let event = Event::ScanProgressed(ScanProgressed {
            project: ProjectId::new(9),
            stage: StageKind::Fetch,
            done: 1,
            total: 2,
            elapsed_ms: 3,
            step: None,
        });
        assert!(progress_of(&event, ProjectId::new(3)).is_none());
        assert!(progress_of(&event, ProjectId::new(9)).is_some());
    }
}
