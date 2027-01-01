//! The command `work.changes` (ADR 0315): what a work changed, as the comparison of the state of
//! its fork point with its newest state. The states of a work are no part of the history of the
//! project, so the comparison chooses from the scans that the store lists for the work.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::compare::{
    CompareInput, ComparisonAnswer, ComparisonRequest, ScanComparer,
};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{ScanEntry, WorkSignals, WorkStore};
use codeskimr_application::registry::{Command, CommandDescriptor, Request};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{CommitHash, Permission, ProjectId, SnapshotId, WorkId};
use serde::Deserialize;

use crate::consts::{WORK_CHANGES, WORK_CHANGES_DESCRIPTION, WORK_CHANGES_TITLE};
use crate::descriptor::diff_descriptor;
use crate::work_diffs::WorkHistoryDiffs;

/// The ports of the command.
pub struct WorkChangesPorts {
    /// The works of the projects and the scans of their states.
    pub store: Arc<dyn WorkStore>,
    /// The comparison of two scans.
    pub comparer: Arc<ScanComparer>,
    /// What the person has seen of a work (`work.seen`, `work.since`).
    pub signals: Arc<dyn WorkSignals>,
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

/// The scans of a work in the order of the comparison and the id of the state of `base`: the
/// newest state first, the base state last. The fork state (the state of `fork`) is the oldest
/// state whatever the time it was scanned, so it comes after the other states, and it is never
/// the newest state. `None` if there is no state of `base`, no newest state, or the newest state
/// is the base state: then there is nothing to compare.
pub(crate) fn in_order(
    base: Option<&CommitHash>,
    fork: Option<&CommitHash>,
    scans: Vec<ScanEntry>,
) -> Option<(Vec<ScanEntry>, u64)> {
    let base = base?;
    let base_state = scans
        .iter()
        .find(|entry| entry.commit.as_ref() == Some(base))?
        .clone();
    let is_fork = |entry: &ScanEntry| fork.is_some() && entry.commit.as_ref() == fork;
    let newest = scans.iter().find(|entry| !is_fork(entry))?;
    if newest.snapshot == base_state.snapshot {
        return None;
    }
    let (forks, mut history): (Vec<ScanEntry>, Vec<ScanEntry>) = scans
        .into_iter()
        .filter(|entry| entry.snapshot != base_state.snapshot)
        .partition(is_fork);
    history.extend(forks);
    let snapshot = base_state.snapshot.get();
    history.push(base_state);
    Some((history, snapshot))
}

/// The comparison of the fork state of a work with its newest state, as the diffs to choose from
/// and the request; `None` while there is nothing to compare (no fork state, or it is the newest).
/// `scans` are the scans of the states of the work.
///
/// # Errors
/// The failure of the request.
pub fn fork_comparison(
    (comparer, works): (&Arc<ScanComparer>, &Arc<dyn WorkStore>),
    (project, work): (ProjectId, WorkId),
    (scans, fork): (Vec<ScanEntry>, Option<&CommitHash>),
) -> Result<Option<(WorkHistoryDiffs, ComparisonRequest)>, CodedError> {
    let Some((history, base)) = in_order(fork, fork, scans) else {
        return Ok(None);
    };
    let newest = history.first().map(|entry| entry.snapshot.get());
    let request =
        CompareInput::between(project.get(), (Some(base), newest), Vec::new()).request(true)?;
    let diffs = WorkHistoryDiffs {
        comparer: comparer.clone(),
        works: works.clone(),
        project,
        work,
        history,
    };
    Ok(Some((diffs, request)))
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
    let fork = work.fork_commit.as_ref();
    compare_from(ports, (project, id), (fork, fork))
}

/// The commit of the newest state of a work that is not its fork state, `None` while there is
/// none.
#[must_use]
pub fn newest_commit(scans: &[ScanEntry], fork: Option<&CommitHash>) -> Option<CommitHash> {
    scans
        .iter()
        .filter(|entry| entry.commit.as_ref() != fork)
        .find_map(|entry| entry.commit.clone())
}

/// The commit `shown` if it is a state of the work that is not its fork state.
#[must_use]
pub fn shown_state(
    scans: &[ScanEntry],
    fork: Option<&CommitHash>,
    shown: &str,
) -> Option<CommitHash> {
    let shown = CommitHash::new(shown).ok()?;
    scans
        .iter()
        .filter_map(|entry| entry.commit.as_ref())
        .find(|commit| **commit == shown && Some(*commit) != fork)
        .cloned()
}

/// The snapshot of the newest state of a work that is not its fork state.
#[must_use]
pub fn newest_state(scans: &[ScanEntry], fork: Option<&CommitHash>) -> Option<SnapshotId> {
    scans
        .iter()
        .find(|entry| entry.commit.as_ref() != fork)
        .map(|entry| entry.snapshot)
}

/// The comparison of the state of `base` (a commit of a state of the work) with the newest state
/// that is not the fork state; `commits` are `base` and the fork commit of the work.
///
/// # Errors
/// `CMP-201` while there is no state of `base`, no newer state or no fork state, otherwise the
/// errors of the comparison.
pub fn compare_from(
    ports: &WorkChangesPorts,
    (project, id): (ProjectId, WorkId),
    (base, fork): (Option<&CommitHash>, Option<&CommitHash>),
) -> Result<ComparisonAnswer, CodedError> {
    let scans = ports.store.work_scans(project, id)?;
    let (history, base_state) =
        in_order(base, fork, scans).ok_or_else(|| CodedError::new(ErrorCode::SnapshotNotFound))?;
    let newest = history.first().map(|entry| entry.snapshot.get());
    let input = CompareInput::between(project.get(), (Some(base_state), newest), Vec::new());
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
        let (history, found) = in_order(Some(&fork), Some(&fork), scans).unwrap();
        assert_eq!(ids(&history), [40, 30, 50]);
        assert_eq!(found, 50);
    }

    #[test]
    fn the_history_of_a_work_lists_the_newest_state_first_and_the_fork_state_last() {
        let fork = CommitHash::new("aaa111").unwrap();
        let scans = vec![
            state(50, "aaa111"),
            state(40, "bbb222"),
            state(30, "ccc333"),
        ];
        let history = crate::work_diffs::history_of(scans.clone(), Some(&fork));
        assert_eq!(ids(&history), [40, 30, 50]);
        let unforked = crate::work_diffs::history_of(scans, None);
        assert_eq!(
            ids(&unforked),
            [50, 40, 30],
            "without a fork commit the order stays"
        );
    }

    #[test]
    fn without_a_fork_commit_a_fork_state_or_another_state_there_is_nothing_to_compare() {
        let fork = CommitHash::new("aaa111").unwrap();
        let only_fork = vec![state(10, "aaa111")];
        assert!(in_order(Some(&fork), Some(&fork), only_fork).is_none());
        let no_fork_state = vec![state(10, "bbb222")];
        assert!(in_order(Some(&fork), Some(&fork), no_fork_state.clone()).is_none());
        assert!(in_order(None, Some(&fork), no_fork_state).is_none());
    }

    #[test]
    fn the_page_can_mark_only_a_state_of_the_work_that_is_not_the_fork_state() {
        let fork = CommitHash::new("aaa111").unwrap();
        let scans = vec![
            state(50, "aaa111"),
            state(40, "bbb222"),
            state(30, "ccc333"),
        ];
        let marked = |shown: &str| shown_state(&scans, Some(&fork), shown);
        assert_eq!(marked("ccc333"), CommitHash::new("ccc333").ok());
        assert_eq!(
            marked("aaa111"),
            None,
            "the fork state is no state of the work"
        );
        assert_eq!(marked("ddd444"), None, "unknown to the work");
        assert_eq!(marked(""), None, "no commit at all");
    }

    #[test]
    fn a_state_seen_earlier_is_the_base_and_the_fork_state_is_never_the_newest() {
        let fork = CommitHash::new("aaa111").unwrap();
        let seen = CommitHash::new("bbb222").unwrap();
        let scans = vec![
            state(50, "aaa111"),
            state(40, "ccc333"),
            state(30, "bbb222"),
        ];
        let (history, found) = in_order(Some(&seen), Some(&fork), scans.clone()).unwrap();
        assert_eq!(ids(&history), [40, 50, 30]);
        assert_eq!(found, 30);
        let newest = CommitHash::new("ccc333").unwrap();
        assert!(
            in_order(Some(&newest), Some(&fork), scans).is_none(),
            "nothing is newer than the newest state"
        );
    }
}
