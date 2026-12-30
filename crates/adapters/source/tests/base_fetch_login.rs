//! The fetch of a base logs in like every other fetch: with the credential of the project and
//! nothing else, and the secret reaches neither the clone nor an error (ADR 0305).
#![allow(missing_docs)]

mod common;

// Only used to switch on `http-client-insecure-credentials` for the local plain-HTTP server.
use gix_transport as _;

use std::sync::{Arc, atomic::Ordering};

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::compare::{BaseKind, BaseRequest};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::SourceProvider;
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{BranchName, CredentialId, GitUrl, ProjectSource};
use codeskimr_source::{BaseFetchLimits, GitCache, SourceFetcher, resolve_base_commit};
use common::http::GitHttpServer;
use common::{TestResult, TestStore, git, write};

const CANARY: &str = "CANARY-77c1d0aa";
const USER: &str = "tester";
const WIDE: BaseFetchLimits = BaseFetchLimits {
    seconds: 60,
    bytes: 1 << 30,
};

/// A served repository with a tag on an old commit, and a shallow clone of it that lacks the tag.
struct World {
    _root: tempfile::TempDir,
    server: GitHttpServer,
    cache: tempfile::TempDir,
    url: String,
}

fn world() -> TestResult<World> {
    let root = tempfile::tempdir()?;
    let work = tempfile::tempdir()?;
    git(work.path(), &["init", "-q", "-b", "main"])?;
    write(work.path(), "a.txt", "one")?;
    git(work.path(), &["add", "."])?;
    git(work.path(), &["commit", "-q", "-m", "one"])?;
    git(work.path(), &["tag", "-a", "-m", "release", "v1"])?;
    write(work.path(), "a.txt", "two")?;
    git(work.path(), &["commit", "-q", "-am", "two"])?;
    let bare = root.path().join("repo.git");
    let bare_text = bare.to_string_lossy().into_owned();
    git(
        work.path(),
        &["clone", "-q", "--bare", ".", bare_text.as_str()],
    )?;
    let server = GitHttpServer::start(root.path(), Some((USER, CANARY)))?;
    let url = format!("http://127.0.0.1:{}/repo.git", server.port);
    let world = World {
        _root: root,
        server,
        cache: tempfile::tempdir()?,
        url,
    };
    let store = Arc::new(TestStore::with("work", USER, CANARY));
    world
        .fetcher(store)
        .fetch(&world.source(Some("work"))?, &CancelToken::new())?;
    Ok(world)
}

impl World {
    fn source(&self, credential: Option<&str>) -> TestResult<ProjectSource> {
        Ok(ProjectSource::Git {
            url: GitUrl::new(self.url.as_str())?,
            branch: BranchName::new("main")?,
            credential: credential.map(CredentialId::new).transpose()?,
        })
    }

    fn fetcher(&self, store: Arc<TestStore>) -> SourceFetcher<TestStore> {
        SourceFetcher::new(GitCache::new(self.cache.path().to_path_buf()), store)
    }

    fn clone_dir(&self) -> TestResult<std::path::PathBuf> {
        Ok(GitCache::new(self.cache.path().to_path_buf())
            .checkout_dir(&GitUrl::new(self.url.as_str())?, &BranchName::new("main")?))
    }

    fn base_fetch(
        &self,
        store: Arc<TestStore>,
        credential: Option<&str>,
    ) -> TestResult<Result<(), CodedError>> {
        let request = BaseRequest::parse(BaseKind::Tag, "v1")?;
        Ok(self.fetcher(store).fetch_base(
            &self.source(credential)?,
            &request,
            &CancelToken::new(),
            WIDE,
        ))
    }

    fn has_tag(&self) -> TestResult<bool> {
        let request = BaseRequest::parse(BaseKind::Tag, "v1")?;
        Ok(resolve_base_commit(&self.clone_dir()?, &request).is_ok())
    }
}

#[test]
fn the_fetch_logs_in_with_the_credential_of_the_project_and_the_secret_stays_out_of_the_clone()
-> TestResult {
    let world = world()?;
    assert!(!world.has_tag()?);
    let store = Arc::new(TestStore::with("work", USER, CANARY));
    world.base_fetch(store.clone(), Some("work"))??;
    assert!(world.has_tag()?);
    assert!(store.lent.load(Ordering::Relaxed) >= 1);
    assert!(!common::holds_secret(world.cache.path(), USER, CANARY)?);
    let config = std::fs::read_to_string(world.clone_dir()?.join(".git/config"))?;
    assert!(!config.contains(CANARY), "{config}");
    Ok(())
}

#[test]
fn a_rejected_credential_fails_without_the_secret_and_leaves_no_state() -> TestResult {
    let world = world()?;
    let store = Arc::new(TestStore::with("work", USER, "something-else"));
    let error = world
        .base_fetch(store, Some("work"))?
        .err()
        .ok_or("the fetch should fail")?;
    assert_eq!(error.code(), ErrorCode::CredentialRejected, "{error:?}");
    let texts = common::error_texts(&error);
    assert!(texts.iter().all(|text| !text.contains(CANARY)), "{texts:?}");
    assert!(!world.has_tag()?);
    assert!(!common::holds_secret(world.cache.path(), USER, CANARY)?);
    Ok(())
}

#[test]
fn a_project_without_a_credential_never_logs_in_by_itself() -> TestResult {
    let world = world()?;
    let store = Arc::new(TestStore::with("work", USER, CANARY));
    let error = world
        .base_fetch(store.clone(), None)?
        .err()
        .ok_or("the fetch should fail")?;
    assert_eq!(error.code(), ErrorCode::GitAuthRequired, "{error:?}");
    assert_eq!(store.lent.load(Ordering::Relaxed), 0);
    assert!(
        world.server.authorization_count() >= 1,
        "the first clone logged in"
    );
    Ok(())
}

/// Copies the folder `from` to `to`, with everything below it.
fn copy_folder(from: &std::path::Path, to: &std::path::Path) -> TestResult {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_folder(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

#[test]
fn a_redirect_to_another_origin_never_gets_the_credential_of_a_base_fetch() -> TestResult {
    let world = world()?;
    let redirector = GitHttpServer::redirecting_to(world.server.port)?;
    let url = GitUrl::new(format!("http://127.0.0.1:{}/repo.git", redirector.port))?;
    let branch = BranchName::new("main")?;
    // The clone of the redirecting address is a copy of the clone that exists.
    let cache = GitCache::new(world.cache.path().to_path_buf());
    copy_folder(&world.clone_dir()?, &cache.checkout_dir(&url, &branch))?;
    world
        .server
        .authorizations
        .lock()
        .map_err(|e| e.to_string())?
        .clear();
    let source = ProjectSource::Git {
        url,
        branch,
        credential: Some(CredentialId::new("work")?),
    };
    let store = Arc::new(TestStore::with("work", USER, CANARY));
    let request = BaseRequest::parse(BaseKind::Tag, "v1")?;
    let result =
        world
            .fetcher(store.clone())
            .fetch_base(&source, &request, &CancelToken::new(), WIDE);
    // The target asks for a login and gets none; with a credential configured, that is a rejection.
    let error = result.err().ok_or("the fetch should fail")?;
    assert_eq!(error.code(), ErrorCode::CredentialRejected, "{error:?}");
    assert_eq!(store.lent.load(Ordering::Relaxed), 0);
    assert_eq!(world.server.authorization_count(), 0);
    assert!(!common::holds_secret(world.cache.path(), USER, CANARY)?);
    Ok(())
}
