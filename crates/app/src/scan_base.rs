//! The scan of the base of a comparison (ADR 0305): the tree of a commit of the clone is written
//! into a work folder, scanned there and stored apart from the history, and the folder is deleted
//! at the end.

use std::sync::Arc;

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::compare::{BaseKind, BaseRequest};
use codeskimr_application::config::Compare;
use codeskimr_application::error::CodedError;
use codeskimr_application::pipeline::Job;
use codeskimr_application::ports::{BaseScan, Clock, ProjectGroups};
use codeskimr_cli::{BaseArg, GlobalOptions, ScanSummary};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{
    CommitHash, FolderPath, ProjectSource, RefLabel, ScanMode, ScanOrigin, ScanRefs,
};
use codeskimr_source::{
    BaseFetchLimits, BaseLimits, BaseTarget, resolve_base_commit, write_base_tree,
};

use super::{Session, SourceSpec, open};
use crate::base_place::{BasePlace, base_place};
use crate::base_rate::admit;
use crate::base_work_dir::{BaseWorkDir, base_dir, sweep_leftovers};
use crate::clock::SystemClock;
use crate::consts::MILLIS_PER_SECOND;
use crate::locations::Locations;
use crate::project_roots::ProjectRoots;
use crate::wiring::{Secrets, base_fetcher};

impl Session {
    /// Scans the base `request` names (a tag, a branch or a commit of the clone of the project):
    /// the tree is written into a work folder, scanned like a full scan and stored apart from the
    /// history, with no alert, no trend point and no level 2. The work folder is deleted when the
    /// scan ends, also when it fails or is cancelled.
    ///
    /// # Errors
    /// `CMP-405` for a source without a Git history or a tree that cannot be written, `CMP-403`
    /// or `CMP-404` if the name fits no commit or several, otherwise the code of the failed stage.
    pub fn scan_base(
        &self,
        locations: &Locations,
        request: &BaseRequest,
        origin: ScanOrigin,
    ) -> Result<ScanSummary, CodedError> {
        self.scan_base_with(locations, request, (origin, &|_| {}, &CancelToken::new()))
    }

    /// Like [`Session::scan_base`] for the browser: the scan is registered by the guard of the
    /// caller, which also hands the token that stops the scan to `on_token` (ADR 0305). The scan
    /// also ends when `stop` is cancelled, for a caller that is no button of the browser (the timer
    /// of the work of agents, ADR 0315).
    ///
    /// # Errors
    /// As [`Session::scan_base`].
    pub fn scan_base_in_browser(
        &self,
        locations: &Locations,
        request: &BaseRequest,
        (on_token, stop): (&dyn Fn(CancelToken), &CancelToken),
    ) -> Result<ScanSummary, CodedError> {
        self.scan_base_with(locations, request, (ScanOrigin::Browser, on_token, stop))
    }

    fn scan_base_with(
        &self,
        locations: &Locations,
        request: &BaseRequest,
        (origin, on_token, stop): (ScanOrigin, &dyn Fn(CancelToken), &CancelToken),
    ) -> Result<ScanSummary, CodedError> {
        sweep_leftovers(locations);
        // One token for the fetch and for the scan: the stop button works from the first step.
        let token = CancelToken::child_of(stop);
        on_token(token.clone());
        let fetch = |missing: &BaseRequest| self.fetch_missing(locations, missing, &token);
        let (work, base) = self.write_base(locations, request, &fetch)?;
        let job = Job::new(self.project.id, ScanMode::Full)
            .as_base_scan(base)
            .started_from(origin)
            .with_cancel_token(token);
        let ran = self.run_registered(job);
        // The base snapshots that were replaced are deleted in the background; the program may end
        // after this call, so it waits for them.
        self.store.finish_sweeps();
        drop(work);
        ran.map(|done| done.summary)
    }

    /// Fetches the commit that `request` names into the clone, within the limits of the settings
    /// (ADR 0305). Only a Git source has a remote to fetch from.
    fn fetch_missing(
        &self,
        locations: &Locations,
        request: &BaseRequest,
        cancel: &CancelToken,
    ) -> Result<(), CodedError> {
        if !matches!(self.project.source, ProjectSource::Git { .. }) {
            return Err(CodedError::new(ErrorCode::BaseNotFound));
        }
        let compare = &self.config.compare;
        let limits = BaseFetchLimits {
            seconds: u64::from(compare.base_fetch_seconds),
            bytes: compare.base_fetch_max_bytes,
        };
        base_fetcher(locations, &self.secrets).fetch_base(
            &self.project.source,
            request,
            cancel,
            limits,
        )
    }

    /// Counts the start of a base scan of this session, or refuses it (`compare.base_scan_per_hour`;
    /// the scans of work states count apart, ADR 0315).
    fn count_start(&self, locations: &Locations) -> Result<(), CodedError> {
        let per_hour = self.config.compare.base_scan_per_hour;
        admit(
            locations,
            (self.rate_ledger, self.project.id),
            per_hour,
            now_seconds(),
        )
    }

    /// The commit the name stands for, and whether the start was counted already: a name the clone
    /// lacks is fetched with `fetch`, and that start is counted before the network is used.
    fn commit_of(
        &self,
        locations: &Locations,
        (clone, request): (&std::path::Path, &BaseRequest),
        fetch: &dyn Fn(&BaseRequest) -> Result<(), CodedError>,
    ) -> Result<(CommitHash, bool), CodedError> {
        match resolve_base_commit(clone, request) {
            Err(error) if error.code() == ErrorCode::BaseNotFound => {
                self.count_start(locations)?;
                fetch(request)?;
                Ok((resolve_base_commit(clone, request)?, true))
            }
            found => Ok((found?, false)),
        }
    }

    /// Resolves the commit, claims the work folder, counts the start and writes the tree into the
    /// folder. The folder is deleted when the returned guard is dropped. A name the clone lacks is
    /// fetched with `fetch`; that start is counted before the fetch, because it uses the network,
    /// and only once.
    pub(super) fn write_base(
        &self,
        locations: &Locations,
        request: &BaseRequest,
        fetch: &dyn Fn(&BaseRequest) -> Result<(), CodedError>,
    ) -> Result<(BaseWorkDir, BaseScan), CodedError> {
        let folder = ProjectRoots::new(locations)
            .path_of(&self.project.source)
            .ok_or_else(|| CodedError::new(ErrorCode::BaseWorkFailed))?;
        let placement = self.store.placement(self.project.id)?;
        let BasePlace { clone, sub } =
            base_place(&self.project.source, folder, placement.as_ref())?;
        let (commit, counted) = self.commit_of(locations, (&clone, request), fetch)?;
        let work = BaseWorkDir::claim(locations, self.project.id, &commit)?;
        if !counted {
            self.count_start(locations)?;
        }
        let apart: [&std::path::Path; 1] = [&clone];
        let target = BaseTarget {
            folder: work.tree(),
            apart_from: &apart,
            free_bytes: fs4::available_space(base_dir(locations)).unwrap_or_default(),
        };
        let limits = limits_of(&self.config.compare);
        write_base_tree(&clone, (&commit, sub.as_ref()), &target, &limits)?;
        let root = FolderPath::new(work.tree().to_string_lossy().into_owned())
            .map_err(|_| CodedError::new(ErrorCode::BaseWorkFailed))?;
        let base = BaseScan {
            root,
            commit,
            refs: refs_of(request),
            kept: self.config.compare.base_snapshots_kept,
        };
        Ok((work, base))
    }
}

/// Registers the source as a project and scans the base `base` names, for `codeskimr scan --base`.
///
/// # Errors
/// `API-101` for a base that is no tag, branch or commit or a name that breaks the rules of a
/// reference name, otherwise the same as [`open`] and [`Session::scan_base`].
pub fn run_base(
    spec: SourceSpec,
    global: &GlobalOptions,
    locations: &Locations,
    secrets: &Arc<Secrets>,
    base: &BaseArg,
) -> Result<ScanSummary, CodedError> {
    let request = request_of(base)?;
    open(spec, global, locations, secrets)?.scan_base(locations, &request, ScanOrigin::Terminal)
}

/// The checked request for what the command line named.
pub(super) fn request_of(base: &BaseArg) -> Result<BaseRequest, CodedError> {
    match base {
        BaseArg::Tag(name) => BaseRequest::parse(BaseKind::Tag, name),
        BaseArg::Branch(name) => BaseRequest::parse(BaseKind::Branch, name),
        BaseArg::Commit(name) => BaseRequest::parse(BaseKind::Commit, name),
        BaseArg::Snapshot(_) | BaseArg::Release(_) => {
            Err(CodedError::new(ErrorCode::RequestInvalid))
        }
    }
}

/// The limits of the writer of the tree, from the configuration.
fn limits_of(compare: &Compare) -> BaseLimits {
    BaseLimits {
        entries: u64::from(compare.base_scan_max_entries),
        files: u64::from(compare.base_scan_max_files),
        bytes: compare.base_scan_max_bytes,
        file_bytes: compare.base_scan_max_file_bytes,
        depth: usize::try_from(compare.base_scan_max_depth).unwrap_or(usize::MAX),
        millis: u64::from(compare.base_scan_max_seconds) * MILLIS_PER_SECOND,
    }
}

/// The tag or the branch that was asked for; a commit has neither.
fn refs_of(request: &BaseRequest) -> ScanRefs {
    let label = RefLabel::new(request.name()).ok();
    match request.kind() {
        BaseKind::Tag => ScanRefs {
            branch: None,
            tag: label,
        },
        BaseKind::Branch => ScanRefs {
            branch: label,
            tag: None,
        },
        _ => ScanRefs::default(),
    }
}

/// The seconds since the Unix epoch now.
fn now_seconds() -> u64 {
    u64::try_from(SystemClock.now().0).unwrap_or_default()
}
