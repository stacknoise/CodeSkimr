//! The `SourceProvider` port.

use std::path::Path;
use std::sync::Arc;

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::compare::BaseRequest;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{CredentialStore, FetchedSource, SourceProvider, SubPlacement};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{CredentialId, FolderPath, ProjectSource};

use crate::consts::RELATIVE_PATH_SEPARATOR;
use crate::folder::open_folder;
use crate::git::{BaseFetchLimits, GitCache, Login, SparseSet};
use crate::paths::sub_folder;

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
            return Err(CodedError::new(ErrorCode::SubProjectSourceUnsupported));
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
