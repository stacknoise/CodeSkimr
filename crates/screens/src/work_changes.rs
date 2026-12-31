//! The command `work.changes` (ADR 0315): what a work changed, as the comparison of the state of
//! its fork point with its newest state. The states of a work are no part of the history of the
//! project, so the comparison chooses from the scans that the store lists for the work.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::compare::{CompareInput, ComparisonAnswer, ScanComparer};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{ScanEntry, WorkStore};
use codeskimr_application::registry::{Command, CommandDescriptor, Request};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{CommitHash, Permission, ProjectId, WorkId};
use serde::Deserialize;

use crate::consts::{WORK_CHANGES, WORK_CHANGES_DESCRIPTION, WORK_CHANGES_TITLE};
use crate::descriptor::diff_descriptor;

/// The ports of the command.
pub struct WorkChangesPorts {
    /// The works of the projects and the scans of their states.
    pub store: Arc<dyn WorkStore>,
    /// The comparison of two scans.
    pub comparer: Arc<ScanComparer>,
}

/// The input of `work.changes`: the project and the work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkChangesInput {
    /// Id of the project.
    pub project: u64,
    /// Id of the work.
    pub work: u64,
}

/// The scans of a work in the order of the comparison and the id of its fork state: its newest
/// states first, the fork state last, because it is the oldest state whatever the time it was
/// scanned. `None` if the work has no fork commit, no state of it or no other state yet.
fn in_order(fork: Option<&CommitHash>, scans: Vec<ScanEntry>) -> Option<(Vec<ScanEntry>, u64)> {
    let fork = fork?;
    let fork_state = scans
        .iter()
        .find(|entry| entry.commit.as_ref() == Some(fork))?
        .clone();
    let mut history: Vec<ScanEntry> = scans
        .into_iter()
        .filter(|entry| entry.snapshot != fork_state.snapshot)
        .collect();
    if history.is_empty() {
        return None;
    }
    let snapshot = fork_state.snapshot.get();
    history.push(fork_state);
    Some((history, snapshot))
}

/// Compares the fork state of a work with its newest state.
pub struct WorkChanges {
    /// The ports of the command.
    pub ports: Arc<WorkChangesPorts>,
}

impl Command for WorkChanges {
    type Input = WorkChangesInput;
    type Output = ComparisonAnswer;

    const DESCRIPTOR: CommandDescriptor =
        diff_descriptor(WORK_CHANGES, WORK_CHANGES_TITLE, WORK_CHANGES_DESCRIPTION);

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project, `WRK-201` if the
    /// project has no such work, `CMP-201` while the work has no fork state or no newer state yet,
    /// otherwise the errors of the comparison.
    fn execute(&self, request: Request<'_, Self>) -> Result<ComparisonAnswer, CodedError> {
        access::require(request.principal, Permission::Read)?;
        compare_work(
            &self.ports,
            ProjectId::new(request.input.project),
            WorkId::new(request.input.work),
        )
    }
}

/// The comparison of the fork state of a work with its newest state.
///
/// # Errors
/// `WRK-201` if the project has no such work, `CMP-201` while the work has no fork state or no
/// newer state yet, otherwise the errors of the comparison.
pub fn compare_work(
    ports: &WorkChangesPorts,
    project: ProjectId,
    id: WorkId,
) -> Result<ComparisonAnswer, CodedError> {
    let work = ports.store.work(project, id)?;
    let scans = ports.store.work_scans(project, id)?;
    let (history, fork) = in_order(work.fork_commit.as_ref(), scans)
        .ok_or_else(|| CodedError::new(ErrorCode::SnapshotNotFound))?;
    let newest = history.first().map(|entry| entry.snapshot.get());
    let input = CompareInput::between(project.get(), (Some(fork), newest), Vec::new());
    let comparison = ports
        .comparer
        .compare_among(&input.request(false)?, &history, &|| {
            ports.store.work_scans(project, id)
        })?;
    Ok(ComparisonAnswer::new(&comparison, None))
}

#[cfg(test)]
mod tests {
    use codeskimr_domain::{ScanMode, ScanRefs, SnapshotId, Timestamp};

    use super::*;

    fn state(snapshot: u64, commit: &str) -> ScanEntry {
        ScanEntry {
            wrote: true,
            steps: Vec::new(),
            origin: None,
            program_version: None,
            files_changed: None,
            duration_ms: None,
            symbols: 0,
            files: 0,
            mode: ScanMode::Full,
            base_scan: true,
            release: None,
            refs: ScanRefs::default(),
            commit: CommitHash::new(commit).ok(),
            created: Timestamp(1),
            snapshot: SnapshotId::new(snapshot),
            scan: snapshot,
        }
    }

    fn ids(history: &[ScanEntry]) -> Vec<u64> {
        history.iter().map(|entry| entry.snapshot.get()).collect()
    }

    #[test]
    fn the_fork_state_comes_last_even_if_it_was_scanned_after_the_others() {
        let fork = CommitHash::new("aaa111").unwrap();
        let scans = vec![
            state(50, "aaa111"),
            state(40, "bbb222"),
            state(30, "ccc333"),
        ];
        let (history, found) = in_order(Some(&fork), scans).unwrap();
        assert_eq!(ids(&history), [40, 30, 50]);
        assert_eq!(found, 50);
    }

    #[test]
    fn without_a_fork_commit_a_fork_state_or_another_state_there_is_nothing_to_compare() {
        let fork = CommitHash::new("aaa111").unwrap();
        let only_fork = vec![state(10, "aaa111")];
        assert!(in_order(Some(&fork), only_fork).is_none());
        let no_fork_state = vec![state(10, "bbb222")];
        assert!(in_order(Some(&fork), no_fork_state.clone()).is_none());
        assert!(in_order(None, no_fork_state).is_none());
    }
}
