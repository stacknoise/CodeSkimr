//! The switch of a project in the world of the timer (ADR 0316; tests only).

use std::num::NonZeroU32;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::WorkSignals;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{ProjectId, WorkId};
use codeskimr_storage::SqliteStore;

use super::follows;

const PROJECT: ProjectId = ProjectId::new(1);

/// A catalog that cannot be read.
struct Unreadable;

fn failure<T>() -> Result<T, CodedError> {
    Err(CodedError::new(ErrorCode::WorkNotFound))
}

impl WorkSignals for Unreadable {
    fn request_resume(&self, _: ProjectId) -> Result<(), CodedError> {
        failure()
    }

    fn take_resume(&self, _: ProjectId) -> Result<bool, CodedError> {
        failure()
    }

    fn is_followed(&self, _: ProjectId) -> Result<bool, CodedError> {
        failure()
    }

    fn set_followed(&self, _: ProjectId, _: bool) -> Result<(), CodedError> {
        failure()
    }

    fn seen_commit(
        &self,
        _: ProjectId,
        _: codeskimr_domain::WorkId,
    ) -> Result<Option<codeskimr_domain::CommitHash>, CodedError> {
        failure()
    }

    fn set_seen_commit(
        &self,
        _: ProjectId,
        _: codeskimr_domain::WorkId,
        _: &codeskimr_domain::CommitHash,
    ) -> Result<(), CodedError> {
        failure()
    }

    fn forget_marks(&self, _: ProjectId, _: WorkId) -> Result<(), CodedError> {
        failure()
    }

    fn set_stopped(&self, _: ProjectId, _: bool) -> Result<(), CodedError> {
        failure()
    }

    fn is_stopped(&self, _: ProjectId) -> Result<bool, CodedError> {
        failure()
    }

    fn notable(
        &self,
        _: ProjectId,
        _: codeskimr_domain::WorkId,
    ) -> Result<Option<codeskimr_application::ports::WorkNotable>, CodedError> {
        failure()
    }

    fn set_notable(
        &self,
        _: ProjectId,
        _: codeskimr_domain::WorkId,
        _: &codeskimr_application::ports::WorkNotable,
    ) -> Result<(), CodedError> {
        failure()
    }
}

#[test]
fn a_project_follows_only_after_its_switch_was_set_and_an_unreadable_switch_is_off() {
    let store = SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap();
    assert!(!follows(&store, PROJECT), "off by default");
    store.set_followed(PROJECT, true).unwrap();
    assert!(follows(&store, PROJECT));
    store.set_followed(PROJECT, false).unwrap();
    assert!(!follows(&store, PROJECT));
    assert!(!follows(&Unreadable, PROJECT));
}

#[test]
fn what_stands_out_in_a_work_is_kept_with_its_commit() {
    let store = SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap();
    let work = codeskimr_domain::WorkId::new(7);
    assert_eq!(store.notable(PROJECT, work).unwrap(), None, "nothing yet");
    let counted = codeskimr_application::ports::WorkNotable {
        changed_again: 2,
        commit: codeskimr_domain::CommitHash::new("a1b2c3").unwrap(),
        high: 4,
        layer_breaks: 1,
    };
    store.set_notable(PROJECT, work, &counted).unwrap();
    assert_eq!(store.notable(PROJECT, work).unwrap(), Some(counted));
}

#[test]
fn an_approximate_fork_point_is_marked_per_work_and_forgotten_with_the_work() {
    let store = SqliteStore::open_in_memory(NonZeroU32::MIN).unwrap();
    let (marked, other) = (
        codeskimr_domain::WorkId::new(7),
        codeskimr_domain::WorkId::new(8),
    );
    assert!(
        !store.fork_approximate(PROJECT, marked).unwrap(),
        "none yet"
    );
    store.set_fork_approximate(PROJECT, marked, true).unwrap();
    assert!(store.fork_approximate(PROJECT, marked).unwrap());
    assert!(!store.fork_approximate(PROJECT, other).unwrap());
    store.forget_marks(PROJECT, marked).unwrap();
    assert!(!store.fork_approximate(PROJECT, marked).unwrap());
}
