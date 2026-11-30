//! A command that shows in the list of jobs while it runs and can be asked to stop (ADR 0123).
//! Without a list (the command line) it does nothing and nothing can stop it.

use codeskimr_application::activity::{Activity, JobHandle};
use codeskimr_application::cancel::CancelToken;
use codeskimr_application::error::CodedError;
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{JobKind, ProjectId};

/// The row of a running command in the list of jobs, if there is a list.
pub(super) struct Tracked(Option<JobHandle>);

impl Tracked {
    /// Opens a row of `kind` for `project` that can be stopped.
    pub(super) fn begin(activity: Option<&Activity>, kind: JobKind, project: u64) -> Self {
        Self(
            activity
                .map(|list| list.begin(kind, ProjectId::new(project), Some(CancelToken::new()))),
        )
    }

    /// Opens a row of `kind` for `project` that cannot be stopped: the command has no place at
    /// which it could look at a stop.
    pub(super) fn begin_fixed(activity: Option<&Activity>, kind: JobKind, project: u64) -> Self {
        Self(activity.map(|list| list.begin(kind, ProjectId::new(project), None)))
    }

    /// Reports how far the command is.
    pub(super) fn step(&self, done: usize, total: usize) {
        if let Some(handle) = &self.0 {
            let clip = |value: usize| u32::try_from(value).unwrap_or(u32::MAX);
            handle.step(clip(done), clip(total));
        }
    }

    /// `JOB-102` if the command was asked to stop.
    pub(super) fn check(&self) -> Result<(), CodedError> {
        match &self.0 {
            Some(handle) if handle.cancelled() => Err(CodedError::new(ErrorCode::JobCancelled)),
            _ => Ok(()),
        }
    }

    /// Closes the row with the outcome of the command and hands the outcome on.
    pub(super) fn finish<T>(self, outcome: Result<T, CodedError>) -> Result<T, CodedError> {
        if let Some(handle) = self.0 {
            handle.finish(outcome.as_ref().map(|_| ()).map_err(Coded::code));
        }
        outcome
    }
}

#[cfg(test)]
mod tests {
    use codeskimr_application::events::EventBus;

    use super::*;
    use crate::job_mirror::now_ms;

    #[test]
    fn a_stop_asked_for_ends_the_command_with_job_102_and_without_a_list_nothing_stops_it() {
        let activity = Activity::new(EventBus::new(), now_ms);
        let tracked = Tracked::begin(Some(&activity), JobKind::Stats, 4);
        assert!(tracked.check().is_ok());
        let id = activity.list()[0].id;
        assert!(activity.cancel(id));
        let error = tracked.check().unwrap_err();
        assert_eq!(error.code(), ErrorCode::JobCancelled);
        let ended: Result<(), CodedError> = tracked.finish(Err(error));
        assert!(ended.is_err());
        assert_eq!(activity.list()[0].status.label(), "cancelled");

        let bare = Tracked::begin(None, JobKind::Export, 4);
        bare.step(1, 2);
        assert!(bare.check().is_ok());
    }
}
