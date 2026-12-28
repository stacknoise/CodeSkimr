//! Finds the commit that the name of a base stands for in the history of a clone (ADR 0305).
//!
//! The name was checked before (`BaseRequest`): it is a tag, a branch or the start of a hash, never
//! a path or a revision expression. It is looked up with the exact reference names a clone has,
//! never with a search that reads `.git` files by pattern, and only a commit is accepted.

use codeskimr_application::compare::{BaseKind, BaseRequest};
use codeskimr_application::error::CodedError;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::CommitHash;
use gix::{ObjectId, Repository};

use crate::consts::{BASE_BRANCH_PREFIXES, BASE_TAG_PREFIX};
use crate::refs::{commit_of, open};

/// The commit that `request` names in the clone at `clone`.
///
/// # Errors
/// `CMP-405` if the clone has no readable history, `CMP-403` if the name fits no commit and
/// `CMP-404` if the start of a hash fits several.
pub fn resolve_base_commit(
    clone: &std::path::Path,
    request: &BaseRequest,
) -> Result<CommitHash, CodedError> {
    let repository = open(clone).ok_or_else(|| CodedError::new(ErrorCode::BaseWorkFailed))?;
    let id = match request.kind() {
        BaseKind::Tag => by_names(&repository, request.name(), &[BASE_TAG_PREFIX]),
        BaseKind::Branch => by_names(&repository, request.name(), BASE_BRANCH_PREFIXES),
        _ => by_prefix(&repository, request.name())?,
    };
    id.and_then(|found| CommitHash::new(found.to_hex().to_string()).ok())
        .ok_or_else(|| CodedError::new(ErrorCode::BaseNotFound))
}

/// The commit of the first reference `prefix` + `name` that exists, for each prefix in turn.
fn by_names(repository: &Repository, name: &str, prefixes: &[&str]) -> Option<ObjectId> {
    prefixes.iter().find_map(|prefix| {
        let reference = repository
            .try_find_reference(format!("{prefix}{name}").as_str())
            .ok()??;
        let target = reference.target().try_id()?.to_owned();
        commit_of(repository, target)
    })
}

/// The commit whose hash starts with `start`; several fit means ambiguous.
fn by_prefix(repository: &Repository, start: &str) -> Result<Option<ObjectId>, CodedError> {
    let Ok(prefix) = gix::hash::Prefix::from_hex(start) else {
        return Ok(None);
    };
    match repository.objects.lookup_prefix(prefix, None) {
        Ok(Some(Ok(id))) => Ok(commit_of(repository, id)),
        Ok(Some(Err(()))) => Err(CodedError::new(ErrorCode::BaseAmbiguous)),
        _ => Ok(None),
    }
}
