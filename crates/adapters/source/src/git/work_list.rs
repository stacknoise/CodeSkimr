//! Lists the branches of the remote that match the pattern of a project (ADR 0315).
//!
//! Only the advertised references are read: nothing is fetched, nothing is written, `HEAD` and
//! every reference of the clone stay as they are. The list is read up to a number of references
//! and a number of bytes; more is a failure of the poll, never a cut list.

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::error::CodedError;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{BranchName, BranchPattern, GitUrl, MAX_WORK_NAME_CHARS};
use gix::progress::Discard;
use gix::protocol::handshake::Ref;
use gix::remote::Direction;
use gix::remote::fetch::Tags;

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use super::{GitCache, Login, LoginRefusal, responder};
use crate::consts::{
    BASE_FETCH_BRANCH_SOURCE, BASE_FETCH_CONFIG_OVERRIDES, BASE_FETCH_POLL_MS, WORK_LIST_REFSPEC,
};
use crate::error::SourceError;

/// How much a listing may read.
#[derive(Debug, Clone, Copy)]
pub struct WorkListLimits {
    /// The most references the remote may advertise for branches.
    pub max_refs: u32,
    /// The most bytes the names and hashes of these references may take.
    pub max_bytes: u64,
    /// The most seconds the whole listing may take.
    pub seconds: u64,
}

/// The tip of a branch of the remote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkTip {
    /// The name of the branch without `refs/heads/`.
    pub name: String,
    /// The commit the branch points to, in hex.
    pub commit: String,
}

impl GitCache {
    /// The branches of the remote of the clone of `branch` at `url` whose names match `pattern`
    /// and form a valid reference name, in the order of their names.
    ///
    /// # Errors
    /// `WRK-301` if the remote advertises more branches or more bytes than `limits` allow, the
    /// code of the Git failure otherwise (`SRC-...`); a raised `cancel` ends the call with the
    /// code of a cancel. No text of the failure carries a credential or a path.
    pub fn list_work_tips(
        &self,
        (url, branch): (&GitUrl, &BranchName),
        pattern: &BranchPattern,
        (login, cancel): (Option<&Login>, &CancelToken),
        limits: WorkListLimits,
    ) -> Result<Vec<WorkTip>, CodedError> {
        let clone = self.existing_clone(url, branch)?;
        let _turn = super::CloneLock::take_turns(&clone, cancel)?;
        if cancel.is_cancelled() {
            return Err(CodedError::from(super::cancelled()));
        }
        let advertised = advertised_within(
            (url.clone(), branch.clone(), clone),
            login.cloned(),
            (cancel, Duration::from_secs(limits.seconds)),
        )?;
        let mut tips = tips_of(&advertised, pattern, limits)?;
        tips.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(tips)
    }
}

/// Reads the advertised references on a thread of its own and waits for it, so that the time
/// limit and a raised cancel end the call although the network read has no guard. A read that
/// outlives the call ends by itself at the connection timeout and writes nothing.
fn advertised_within(
    (url, branch, clone): (GitUrl, BranchName, PathBuf),
    login: Option<Login>,
    (cancel, limit): (&CancelToken, Duration),
) -> Result<Vec<Ref>, CodedError> {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(advertised_refs((&url, &branch), &clone, login.as_ref()));
    });
    wait_for(&receiver, cancel, limit)
}

/// Waits for the result of a read until `limit` has passed or `cancel` is raised.
fn wait_for<T>(
    receiver: &Receiver<Result<T, SourceError>>,
    cancel: &CancelToken,
    limit: Duration,
) -> Result<T, CodedError> {
    let started = Instant::now();
    loop {
        match receiver.recv_timeout(Duration::from_millis(BASE_FETCH_POLL_MS)) {
            Ok(result) => return result.map_err(CodedError::from),
            Err(RecvTimeoutError::Disconnected) => {
                return Err(CodedError::new(ErrorCode::GitFetchFailed));
            }
            Err(RecvTimeoutError::Timeout) => {}
        }
        if cancel.is_cancelled() {
            return Err(CodedError::from(super::cancelled()));
        }
        if started.elapsed() > limit {
            return Err(CodedError::new(ErrorCode::WorkFetchOverLimit));
        }
    }
}

/// What the remote advertises below `refs/heads/`.
fn advertised_refs(
    (url, branch): (&GitUrl, &BranchName),
    clone: &std::path::Path,
    login: Option<&Login>,
) -> Result<Vec<Ref>, SourceError> {
    let failed = |error: &dyn std::error::Error| SourceError::git_failed(error);
    let options = gix::open::Options::default().config_overrides(BASE_FETCH_CONFIG_OVERRIDES);
    let repo = gix::open_opts(clone, options).map_err(|error| failed(&error))?;
    let remote = repo
        .remote_at(url.as_str())
        .map_err(|error| failed(&error))?
        .with_fetch_tags(Tags::None)
        .with_refspecs([WORK_LIST_REFSPEC], Direction::Fetch)
        .map_err(|error| failed(&error))?;
    let refusal = LoginRefusal::default();
    let sort = |error| {
        refusal.take().map_or_else(
            || super::classify_failure(&error, branch, login.is_some()),
            SourceError::from,
        )
    };
    let mut connection = remote.connect(Direction::Fetch).map_err(sort)?;
    connection.set_credentials(responder(
        login.cloned(),
        refusal.clone(),
        url.origin().to_owned(),
    ));
    let (map, _) = connection
        .ref_map(Discard, gix::remote::ref_map::Options::default())
        .map_err(sort)?;
    Ok(map.remote_refs)
}

/// The branches among `refs` that match the pattern, within the limits.
fn tips_of(
    refs: &[Ref],
    pattern: &BranchPattern,
    limits: WorkListLimits,
) -> Result<Vec<WorkTip>, CodedError> {
    let mut tips = Vec::new();
    let (mut seen, mut bytes) = (u64::MIN, u64::MIN);
    for advertised in refs {
        let Some((full, object)) = direct(advertised) else {
            continue;
        };
        let Some(name) = full.strip_prefix(BASE_FETCH_BRANCH_SOURCE) else {
            continue;
        };
        seen += 1;
        bytes += (full.len() + object.kind().len_in_hex()) as u64;
        if seen > u64::from(limits.max_refs) || bytes > limits.max_bytes {
            return Err(CodedError::new(ErrorCode::WorkFetchOverLimit));
        }
        let short = name.chars().count() <= MAX_WORK_NAME_CHARS;
        if short
            && pattern.matches(name)
            && gix::validate::reference::name(full.as_bytes().into()).is_ok()
        {
            tips.push(WorkTip {
                name: name.to_owned(),
                commit: object.to_hex().to_string(),
            });
        }
    }
    Ok(tips)
}

/// The name and the commit of a plain branch reference; names that are no text are left out.
fn direct(advertised: &Ref) -> Option<(&str, &gix::ObjectId)> {
    match advertised {
        Ref::Direct {
            full_ref_name,
            object,
        } => std::str::from_utf8(full_ref_name)
            .ok()
            .map(|name| (name, object)),
        _ => None,
    }
}

#[cfg(test)]
#[path = "work_list_tests.rs"]
mod tests;
