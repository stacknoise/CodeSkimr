//! Fetches the tip of a followed branch into the clone of the project (ADR 0315).
//!
//! It is the fetch of a base (ADR 0305) with another pattern: the tip lands in
//! `refs/codeskimr/work/<id>/`, the fetch is shallow to `depth` commits, no other reference is
//! touched, `HEAD` never moves, and the credential of the project is the only one asked for.

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::error::CodedError;
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{BranchName, GitUrl, WorkId};

use super::base_fetch::{BaseFetchLimits, Run};
use super::work_refspec::work_refspec;
use super::{GitCache, Login, folder_name};
use crate::consts::GIT_DIR_NAME;

impl GitCache {
    /// Fetches the tip of the branch `name` of the remote of the clone of `branch` at `url` as a
    /// shallow fetch of `depth` commits into the namespace of the work `work`.
    ///
    /// # Errors
    /// `WRK-301` if a limit of the fetch was hit, `WRK-302` if the remote has no such branch or
    /// the name cannot be fetched, the code of the Git failure otherwise (`SRC-...`); a raised
    /// `cancel` ends the fetch with the code of a cancel. No text of the failure carries a
    /// credential or a path.
    pub fn fetch_work_tip(
        &self,
        (url, branch): (&GitUrl, &BranchName),
        (work, name, depth): (WorkId, &str, u32),
        (login, cancel): (Option<&Login>, &CancelToken),
        limits: BaseFetchLimits,
    ) -> Result<(), CodedError> {
        let spec = work_refspec(work, name)
            .ok_or_else(|| CodedError::new(ErrorCode::WorkBranchNotOnRemote))?;
        let clone = self.cache_root.join(folder_name(url, branch));
        if !clone.join(GIT_DIR_NAME).is_dir() {
            return Err(CodedError::new(ErrorCode::WorkBranchNotOnRemote));
        }
        let _turn = super::CloneLock::take_turns(&clone, cancel)?;
        let run = Run {
            url,
            branch,
            login,
            cancel,
            limits,
            depth,
        };
        run.fetch(&clone, &spec).map_err(|error| {
            let coded = CodedError::from(error);
            match coded.code() {
                ErrorCode::BaseFetchOverLimit => CodedError::new(ErrorCode::WorkFetchOverLimit),
                ErrorCode::BaseNotFound => CodedError::new(ErrorCode::WorkBranchNotOnRemote),
                _ => coded,
            }
        })
    }
}
