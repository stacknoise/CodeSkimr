//! The `rescan` calls of agents that wait for a running scan are merged: per project one of them
//! waits for its turn and scans, and every call that arrives meanwhile hangs on its result (issue
//! #1834, ADR 0245). A client that gives up after a time limit and asks again then no longer adds
//! a waiting thread and a later scan with each try.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::Rescanned;
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::ProjectId;

/// What the calls that wait together ask for: the union of their paths, `None` if one of them
/// asks for the whole project.
type Wanted = Option<BTreeSet<String>>;

/// The result that all calls of a group get: the scan, or the code of why it did not run.
type Shared = Result<Rescanned, ErrorCode>;

/// What one group of waiting calls holds.
#[derive(Debug)]
pub struct Waiting {
    state: Mutex<State>,
    done: Condvar,
}

#[derive(Debug)]
struct State {
    wanted: Wanted,
    result: Option<Shared>,
}

/// What a call is in its group.
pub enum Role {
    /// The call waits for its turn, scans and hands the result to the others.
    Leader(Arc<Waiting>),
    /// The call hangs on the result of the leader.
    Follower(Arc<Waiting>),
}

/// The groups of waiting `rescan` calls, one per project.
#[derive(Debug, Default)]
pub struct MergedRescans {
    groups: Mutex<BTreeMap<u64, Arc<Waiting>>>,
}

fn wanted_of(paths: &[String]) -> Wanted {
    (!paths.is_empty()).then(|| paths.iter().cloned().collect())
}

/// What a call gets of the result of its group: the paths that name no file are only those that
/// this call named itself.
///
/// # Errors
/// The failure of the scan, as it is.
pub fn own_share(
    result: Result<Rescanned, CodedError>,
    paths: &[String],
) -> Result<Rescanned, CodedError> {
    result.map(|mut done| {
        done.paths.unmatched.retain(|path| paths.contains(path));
        done
    })
}

impl Waiting {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Adds what a call that joins asks for.
    fn add(&self, paths: &[String]) {
        let mut state = self.lock();
        state.wanted = match (state.wanted.take(), wanted_of(paths)) {
            (Some(mut have), Some(more)) => {
                have.extend(more);
                Some(have)
            }
            _ => None,
        };
    }

    /// The paths the scan looks at: those of all calls together, empty for the whole project.
    #[must_use]
    pub fn paths(&self) -> Vec<String> {
        self.lock()
            .wanted
            .clone()
            .map(|paths| paths.into_iter().collect())
            .unwrap_or_default()
    }

    /// Hands the result to the calls that hang on it.
    pub fn finish(&self, result: &Result<Rescanned, CodedError>) {
        let shared = match result {
            Ok(done) => Ok(done.clone()),
            Err(error) => Err(error.code()),
        };
        self.lock().result = Some(shared);
        self.done.notify_all();
    }

    /// Waits for the result and gives the call its share: the paths that name no file are only
    /// those that this call named itself.
    ///
    /// # Errors
    /// The code of the failure of the scan, or of the wait that was cancelled.
    pub fn result_for(&self, paths: &[String]) -> Result<Rescanned, CodedError> {
        let mut state = self.lock();
        let shared = loop {
            if let Some(shared) = state.result.clone() {
                break shared;
            }
            state = self
                .done
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        };
        own_share(shared.map_err(CodedError::new), paths)
    }

    /// Hands a failure to the calls that hang on the group, if the leader did not hand over a
    /// result (it panicked): nobody waits for ever.
    pub fn finish_if_open(&self) {
        let mut state = self.lock();
        if state.result.is_none() {
            state.result = Some(Err(ErrorCode::ScanCancelled));
            self.done.notify_all();
        }
    }
}

impl MergedRescans {
    fn groups(&self) -> MutexGuard<'_, BTreeMap<u64, Arc<Waiting>>> {
        self.groups.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Joins the group of waiting calls of `project`, or opens one if none waits.
    pub fn join(&self, project: ProjectId, paths: &[String]) -> Role {
        let mut groups = self.groups();
        if let Some(group) = groups.get(&project.get()) {
            group.add(paths);
            return Role::Follower(Arc::clone(group));
        }
        let group = Arc::new(Waiting {
            state: Mutex::new(State {
                wanted: wanted_of(paths),
                result: None,
            }),
            done: Condvar::new(),
        });
        groups.insert(project.get(), Arc::clone(&group));
        Role::Leader(group)
    }

    /// Closes the group of `project` when its scan starts: a call that comes now may have made its
    /// change after the scan began, so it waits for a scan of its own.
    /// Only `group` is closed: a group that was opened after it stays.
    pub fn close(&self, project: ProjectId, group: &Arc<Waiting>) {
        let mut groups = self.groups();
        if groups
            .get(&project.get())
            .is_some_and(|open| Arc::ptr_eq(open, group))
        {
            groups.remove(&project.get());
        }
    }
}

#[cfg(test)]
mod tests {
    use codeskimr_application::ports::PathsReport;
    use codeskimr_domain::{ScanMode, Snapshot, SnapshotId, SnapshotStats, Timestamp};

    use super::*;

    fn rescanned(unmatched: &[&str]) -> Rescanned {
        Rescanned {
            snapshot: Snapshot {
                id: SnapshotId::new(1),
                project: ProjectId::new(7),
                commit: None,
                created: Timestamp(1),
                mode: ScanMode::Incremental,
                stats: SnapshotStats::default(),
            },
            paths: PathsReport {
                unmatched: unmatched.iter().map(|path| (*path).to_owned()).collect(),
                ..PathsReport::default()
            },
        }
    }

    fn paths(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn every_call_gets_only_the_unmatched_paths_it_named_itself() {
        let shared = rescanned(&["a", "b"]);
        let own = own_share(Ok(shared.clone()), &paths(&["a"])).unwrap();
        assert_eq!(own.paths.unmatched, ["a"]);
        let group = Waiting {
            state: Mutex::new(State {
                wanted: None,
                result: None,
            }),
            done: Condvar::new(),
        };
        group.finish(&Ok(shared));
        let follower = group.result_for(&paths(&["b"])).unwrap();
        assert_eq!(follower.paths.unmatched, ["b"]);
    }

    #[test]
    fn closing_a_group_leaves_a_group_that_was_opened_later() {
        let merged = MergedRescans::default();
        let project = ProjectId::new(7);
        let Role::Leader(first) = merged.join(project, &[]) else {
            panic!("the first call leads");
        };
        merged.close(project, &first);
        let Role::Leader(second) = merged.join(project, &[]) else {
            panic!("a call after the close leads a new group");
        };
        merged.close(project, &first);
        assert!(matches!(merged.join(project, &[]), Role::Follower(_)));
        merged.close(project, &second);
        assert!(matches!(merged.join(project, &[]), Role::Leader(_)));
    }

    #[test]
    fn a_group_without_a_result_ends_with_a_failure_for_the_calls_that_wait() {
        let merged = MergedRescans::default();
        let Role::Leader(group) = merged.join(ProjectId::new(7), &[]) else {
            panic!("the first call leads");
        };
        group.finish_if_open();
        let code = group.result_for(&[]).unwrap_err().code();
        assert_eq!(code, ErrorCode::ScanCancelled);
    }
}
