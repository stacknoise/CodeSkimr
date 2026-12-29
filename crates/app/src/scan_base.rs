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
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{FolderPath, RefLabel, ScanMode, ScanOrigin, ScanRefs};
use codeskimr_source::{BaseLimits, BaseTarget, resolve_base_commit, write_base_tree};

use super::{Session, SourceSpec, open};
use crate::base_rate::admit;
use crate::base_work_dir::{BaseWorkDir, base_dir, sweep_leftovers};
use crate::clock::SystemClock;
use crate::consts::MILLIS_PER_SECOND;
use crate::locations::Locations;
use crate::project_roots::ProjectRoots;
use crate::wiring::Secrets;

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
        self.scan_base_with(locations, request, (origin, &|_| {}))
    }

    /// Like [`Session::scan_base`] for the browser: the scan is registered by the guard of the
    /// caller, which also hands the token that stops the scan to `on_token` (ADR 0305).
    ///
    /// # Errors
    /// As [`Session::scan_base`].
    pub fn scan_base_in_browser(
        &self,
        locations: &Locations,
        request: &BaseRequest,
        on_token: &dyn Fn(CancelToken),
    ) -> Result<ScanSummary, CodedError> {
        self.scan_base_with(locations, request, (ScanOrigin::Browser, on_token))
    }

    fn scan_base_with(
        &self,
        locations: &Locations,
        request: &BaseRequest,
        (origin, on_token): (ScanOrigin, &dyn Fn(CancelToken)),
    ) -> Result<ScanSummary, CodedError> {
        sweep_leftovers(locations);
        let (work, base) = self.write_base(locations, request)?;
        let job = Job::new(self.project.id, ScanMode::Full)
            .as_base_scan(base)
            .started_from(origin);
        on_token(job.cancel_token());
        let ran = self.run_registered(job);
        // The base snapshots that were replaced are deleted in the background; the program may end
        // after this call, so it waits for them.
        self.store.finish_sweeps();
        drop(work);
        ran.map(|done| done.summary)
    }

    /// Resolves the commit, claims the work folder and writes the tree into it. The folder is
    /// deleted when the returned guard is dropped.
    fn write_base(
        &self,
        locations: &Locations,
        request: &BaseRequest,
    ) -> Result<(BaseWorkDir, BaseScan), CodedError> {
        let clone = ProjectRoots::new(locations)
            .path_of(&self.project.source)
            .ok_or_else(|| CodedError::new(ErrorCode::BaseWorkFailed))?;
        let commit = resolve_base_commit(&clone, request)?;
        let work = BaseWorkDir::claim(locations, self.project.id, &commit)?;
        admit(
            locations,
            self.project.id,
            self.config.compare.base_scan_per_hour,
            now_seconds(),
        )?;
        let sub = self
            .store
            .placement(self.project.id)?
            .map(|place| place.path);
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
