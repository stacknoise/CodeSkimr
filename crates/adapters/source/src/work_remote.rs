//! The `WorkRemote` port for the Git source of one project (ADR 0315).

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    CredentialStore, FetchLimits, FetchTarget, ListLimits, RemoteTip, WorkRemote,
};
use codeskimr_domain::{BranchPattern, CommitHash, ProjectId, ProjectSource, WorkId, WorkName};

use crate::fetcher::SourceFetcher;
use crate::git::WorkListLimits;

/// The remote of one project: its Git source, asked through the clone and the credential of the
/// project only. A project without a Git source has no remote.
#[derive(Debug)]
pub struct GitWorkRemote<'a, S> {
    fetcher: &'a SourceFetcher<S>,
    source: &'a ProjectSource,
}

impl<'a, S: CredentialStore + 'static> GitWorkRemote<'a, S> {
    /// The remote of `source`, asked through `fetcher`.
    #[must_use]
    pub const fn new(fetcher: &'a SourceFetcher<S>, source: &'a ProjectSource) -> Self {
        Self { fetcher, source }
    }
}

impl<S: CredentialStore + 'static> WorkRemote for GitWorkRemote<'_, S> {
    fn list_tips(
        &self,
        _project: ProjectId,
        pattern: &BranchPattern,
        limits: ListLimits,
        cancel: &CancelToken,
    ) -> Result<Vec<RemoteTip>, CodedError> {
        let limits = WorkListLimits {
            max_refs: limits.max_refs,
            max_bytes: limits.max_bytes,
            seconds: limits.seconds,
        };
        let tips = self
            .fetcher
            .list_work_tips(self.source, pattern, cancel, limits)?;
        Ok(tips
            .into_iter()
            .filter_map(|tip| {
                Some(RemoteTip {
                    name: WorkName::new(tip.name).ok()?,
                    commit: tip.commit,
                })
            })
            .collect())
    }

    fn fork_point(
        &self,
        _project: ProjectId,
        work: WorkId,
        name: &WorkName,
        cancel: &CancelToken,
    ) -> Result<Option<CommitHash>, CodedError> {
        self.fetcher
            .work_fork_point(self.source, (work, name.as_str()), cancel)
    }

    fn forget_work(
        &self,
        _project: ProjectId,
        work: WorkId,
        cancel: &CancelToken,
    ) -> Result<(), CodedError> {
        self.fetcher.forget_work(self.source, work, cancel)
    }

    fn fetch_tip(
        &self,
        _project: ProjectId,
        target: FetchTarget<'_>,
        limits: FetchLimits,
        cancel: &CancelToken,
    ) -> Result<(), CodedError> {
        self.fetcher
            .fetch_work_tip(self.source, target, limits, cancel)
    }
}
