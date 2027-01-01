//! The `SourceProvider` port.

use std::path::Path;
use std::sync::Arc;

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::compare::BaseRequest;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    CredentialStore, FetchLimits, FetchTarget, FetchedSource, SourceProvider, SubPlacement,
};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    BranchPattern, CommitHash, CredentialId, FolderPath, ProjectSource, WorkId,
};

use crate::consts::RELATIVE_PATH_SEPARATOR;
use crate::folder::open_folder;
use crate::git::{BaseFetchLimits, GitCache, Login, SparseSet, WorkListLimits, WorkTip};
use crate::paths::{folder_sub_project, sub_folder};

/// The error of a project whose source is no Git source: it has no remote for works.
const fn no_remote() -> CodedError {
    CodedError::new(ErrorCode::WorkBranchNotOnRemote)
}

/// Opens folder sources and clones Git sources; credentials come from `S`.
#[derive(Debug)]
pub struct SourceFetcher<S> {
    git: GitCache,
    credentials: Arc<S>,
}

impl<S> Clone for SourceFetcher<S> {
    fn clone(&self) -> Self {
        Self {
            git: self.git.clone(),
            credentials: Arc::clone(&self.credentials),
        }
    }
}

impl<S: CredentialStore + 'static> SourceFetcher<S> {
    /// Creates the provider; Git clones live in `git`, credentials of Git sources are lent by
    /// `credentials`.
    #[must_use]
    pub fn new(git: GitCache, credentials: Arc<S>) -> Self {
        Self { git, credentials }
    }

    /// The login for a source, or `None`: no login at all, the system's Git credential helper is not asked (ADR 0253).
    fn login(&self, id: Option<&CredentialId>) -> Option<Login> {
        login_of(&self.credentials, id)
    }
}

impl<S: CredentialStore + 'static> SourceFetcher<S> {
    /// Fetches the commit that `request` names into the clone of a Git `source` (ADR 0305), with
    /// the credential of the project only.
    ///
    /// # Errors
    /// `CMP-405` for a source without a Git clone, otherwise as [`GitCache::fetch_base`].
    pub fn fetch_base(
        &self,
        source: &ProjectSource,
        request: &BaseRequest,
        cancel: &CancelToken,
        limits: BaseFetchLimits,
    ) -> Result<(), CodedError> {
        let ProjectSource::Git {
            url,
            branch,
            credential,
        } = source
        else {
            return Err(CodedError::new(ErrorCode::BaseWorkFailed));
        };
        let login = self.login(credential.as_ref());
        self.git
            .fetch_base((url, branch), request, (login.as_ref(), cancel), limits)
    }
}

impl<S: CredentialStore + 'static> SourceFetcher<S> {
    /// Whether the Git `source` has its clone on this machine; a source of another kind has none.
    #[must_use]
    pub fn has_clone(&self, source: &ProjectSource) -> bool {
        match source {
            ProjectSource::Git { url, branch, .. } => self.git.has_clone(url, branch),
            ProjectSource::Folder(_) => false,
        }
    }

    /// The branches of the Git `source` whose names match `pattern` (ADR 0315), with the
    /// credential of the project only.
    ///
    /// # Errors
    /// `WRK-302` for a source without a Git remote, otherwise as [`GitCache::list_work_tips`].
    pub fn list_work_tips(
        &self,
        source: &ProjectSource,
        pattern: &BranchPattern,
        cancel: &CancelToken,
        limits: WorkListLimits,
    ) -> Result<Vec<WorkTip>, CodedError> {
        let ProjectSource::Git {
            url,
            branch,
            credential,
        } = source
        else {
            return Err(no_remote());
        };
        let login = self.login(credential.as_ref());
        self.git
            .list_work_tips((url, branch), pattern, (login.as_ref(), cancel), limits)
    }

    /// The fork point of the branch `name` of a work in the clone of the Git `source` (ADR 0315).
    ///
    /// # Errors
    /// `WRK-302` for a source without a Git remote, otherwise as [`GitCache::work_fork_point`].
    pub fn work_fork_point(
        &self,
        source: &ProjectSource,
        (work, name): (WorkId, &str),
        cancel: &CancelToken,
    ) -> Result<Option<CommitHash>, CodedError> {
        let ProjectSource::Git { url, branch, .. } = source else {
            return Err(no_remote());
        };
        self.git
            .work_fork_point((url, branch), (work, name), cancel)
    }

    /// Removes the refs of an ended work from the clone of the Git `source` (ADR 0315).
    ///
    /// # Errors
    /// `WRK-302` for a source without a Git remote, otherwise as [`GitCache::forget_work_refs`].
    pub fn forget_work(
        &self,
        source: &ProjectSource,
        work: WorkId,
        cancel: &CancelToken,
    ) -> Result<(), CodedError> {
        let ProjectSource::Git { url, branch, .. } = source else {
            return Err(no_remote());
        };
        self.git.forget_work_refs((url, branch), work, cancel)
    }

    /// Fetches the tip of one branch of the Git `source` into the refs of the work (ADR 0315).
    ///
    /// # Errors
    /// `WRK-302` for a source without a Git remote, otherwise as [`GitCache::fetch_work_tip`].
    pub fn fetch_work_tip(
        &self,
        source: &ProjectSource,
        target: FetchTarget<'_>,
        limits: FetchLimits,
        cancel: &CancelToken,
    ) -> Result<(), CodedError> {
        let ProjectSource::Git {
            url,
            branch,
            credential,
        } = source
        else {
            return Err(no_remote());
        };
        let login = self.login(credential.as_ref());
        self.git.fetch_work_tip(
            (url, branch),
            (target.work, target.name.as_str(), limits.depth),
            (login.as_ref(), cancel),
            BaseFetchLimits {
                seconds: limits.seconds,
                bytes: limits.max_bytes,
            },
        )
    }
}

impl<S: CredentialStore + 'static> SourceProvider for SourceFetcher<S> {
    fn fetch(
        &self,
        source: &ProjectSource,
        cancel: &CancelToken,
    ) -> Result<FetchedSource, CodedError> {
        let fetched = match source {
            ProjectSource::Folder(root) => open_folder(root),
            ProjectSource::Git {
                url,
                branch,
                credential,
            } => {
                let login = self.login(credential.as_ref());
                self.git.fetch(url, branch, login.as_ref(), cancel)
            }
        };
        Ok(fetched?)
    }

    fn fetch_placed(
        &self,
        source: &ProjectSource,
        placed: &SubPlacement,
        cancel: &CancelToken,
    ) -> Result<FetchedSource, CodedError> {
        let ProjectSource::Git {
            url,
            branch,
            credential,
        } = source
        else {
            return fetch_placed_folder(source, placed);
        };
        let login = self.login(credential.as_ref());
        let set = SparseSet::new(&placed.set);
        let fetched = self
            .git
            .fetch_sparse((url, branch), (login.as_ref(), cancel), Some(&set))?;
        // The sub path is checked at every fetch, not only when the project was created: a link
        // that appeared in the repository since then is refused (ADR 0256, B2).
        let clone = Path::new(fetched.root.as_str());
        sub_folder(clone, &placed.path)
            .ok_or_else(|| CodedError::new(ErrorCode::SubPathInvalid))?;
        let folder = placed
            .path
            .as_str()
            .split(RELATIVE_PATH_SEPARATOR)
            .fold(clone.to_path_buf(), |walked, part| walked.join(part));
        let root = FolderPath::new(folder.to_string_lossy().into_owned())
            .map_err(|_| CodedError::new(ErrorCode::SubPathInvalid))?;
        Ok(FetchedSource {
            root,
            commit: fetched.commit,
            refs: fetched.refs,
            hold: fetched.hold,
        })
    }
}

/// The folder of a sub project of a folder project, checked again: it must still be the sub
/// path below its main folder, with no link on the way (ADR 0256, B2).
fn fetch_placed_folder(
    source: &ProjectSource,
    placed: &SubPlacement,
) -> Result<FetchedSource, CodedError> {
    let ProjectSource::Folder(own) = source else {
        return Err(CodedError::new(ErrorCode::SubProjectSourceUnsupported));
    };
    let found = folder_sub_project(Path::new(own.as_str()), &placed.path)
        .and_then(|real| FolderPath::new(real.to_string_lossy().into_owned()).ok())
        .ok_or_else(|| CodedError::new(ErrorCode::SubPathInvalid))?;
    Ok(open_folder(&found)?)
}

/// The login that lends the credential `id` of `store`, or `None` without an id.
pub(crate) fn login_of<S: CredentialStore + 'static>(
    store: &Arc<S>,
    id: Option<&CredentialId>,
) -> Option<Login> {
    let id = id?.clone();
    let store = Arc::clone(store);
    Some(Login::new(move |action| {
        store.with_credential(&id, |credential| {
            action(credential);
            Ok(())
        })
    }))
}
