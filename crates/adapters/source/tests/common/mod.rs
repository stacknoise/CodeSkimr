//! Helpers shared by the integration tests.
#![allow(dead_code, missing_docs)]

pub mod http;

use std::error::Error;
use std::fs;
use std::path::Path;
use std::process::Command;

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

use codeskimr_application::ports::{AuthError, Credential, CredentialStore, LockedSecret};
use codeskimr_domain::{CredentialId, FolderPath, GitUrl, LanguageId};
use codeskimr_source::LanguageMap;

pub type TestResult<T = ()> = Result<T, Box<dyn Error>>;

pub fn folder(path: &Path) -> TestResult<FolderPath> {
    Ok(FolderPath::new(path.to_string_lossy().into_owned())?)
}

pub fn languages() -> TestResult<LanguageMap> {
    Ok([
        ("rs", LanguageId::new("rust")?),
        ("py", LanguageId::new("python")?),
    ]
    .into_iter()
    .collect())
}

pub fn write(root: &Path, relative: &str, content: &str) -> TestResult {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    Ok(fs::write(path, content)?)
}

/// Runs `git` in `dir` and fails if it fails.
pub fn git(dir: &Path, args: &[&str]) -> TestResult {
    let status = Command::new("git")
        .current_dir(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("git {args:?} failed").into())
    }
}

/// A credential store in memory that counts how often a credential was lent.
#[derive(Default)]
pub struct TestStore {
    entries: HashMap<String, (String, String)>,
    pub lent: AtomicUsize,
}

impl TestStore {
    pub fn with(id: &str, user: &str, secret: &str) -> Self {
        let mut store = Self::default();
        store
            .entries
            .insert(id.to_owned(), (user.to_owned(), secret.to_owned()));
        store
    }
}

/// Test double of a locked buffer: plain memory is enough where nothing is swapped.
struct Plain(Vec<u8>);

impl LockedSecret for Plain {
    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl CredentialStore for TestStore {
    fn with_credential<T>(
        &self,
        id: &CredentialId,
        action: impl FnOnce(&Credential) -> Result<T, AuthError>,
    ) -> Result<T, AuthError> {
        let (user, secret) = self.entries.get(id.as_str()).ok_or(AuthError::NotFound)?;
        self.lent.fetch_add(1, Ordering::Relaxed);
        let mut packed = user.clone().into_bytes();
        packed.push(0);
        packed.extend_from_slice(secret.as_bytes());
        action(&Credential::from_packed(Box::new(Plain(packed)))?)
    }

    fn exists(&self, id: &CredentialId) -> Result<bool, AuthError> {
        Ok(self.entries.contains_key(id.as_str()))
    }

    fn store(&self, _id: &CredentialId, _credential: &Credential) -> Result<(), AuthError> {
        Err(AuthError::AccessDenied)
    }

    fn delete(&self, _id: &CredentialId) -> Result<(), AuthError> {
        Err(AuthError::AccessDenied)
    }
}

/// Creates the bare repository `repo.git` below `root` with one commit on `main`.
pub fn bare_repo(root: &Path) -> TestResult {
    let work = tempfile::tempdir()?;
    git(work.path(), &["init", "-q", "-b", "main"])?;
    write(work.path(), "lib.rs", "fn one() {}")?;
    git(work.path(), &["add", "."])?;
    git(work.path(), &["commit", "-q", "-m", "one"])?;
    let bare = root.join("repo.git");
    let bare_text = bare.to_string_lossy().into_owned();
    git(
        work.path(),
        &["clone", "-q", "--bare", ".", bare_text.as_str()],
    )
}

/// Creates a local origin repository with one commit holding `files` and returns its address.
pub fn origin_with(dir: &Path, files: &[(&str, &str)]) -> TestResult<GitUrl> {
    git(dir, &["init", "-q", "-b", "main"])?;
    for (name, content) in files {
        write(dir, name, content)?;
    }
    git(dir, &["add", "."])?;
    git(dir, &["commit", "-q", "-m", "one"])?;
    Ok(GitUrl::new(format!("file://{}", dir.display()))?)
}

/// All files below `dir`, with `.git` folders included.
pub fn files_below(dir: &Path) -> TestResult<Vec<std::path::PathBuf>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            found.extend(files_below(&path)?);
        } else {
            found.push(path);
        }
    }
    Ok(found)
}

/// Whether any file below `dir` holds `secret` as it is or inside a Basic header value of `user`.
pub fn holds_secret(dir: &Path, user: &str, secret: &str) -> TestResult<bool> {
    let encoded = http::base64(format!("{user}:{secret}").as_bytes());
    for path in files_below(dir)? {
        let content = fs::read(&path)?;
        for needle in [secret, encoded.as_str()] {
            if content
                .windows(needle.len())
                .any(|window| window == needle.as_bytes())
            {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// The texts of an error and of all its causes, in the forms a log or a screen could show.
pub fn error_texts(error: &(dyn std::error::Error + 'static)) -> Vec<String> {
    let mut texts = vec![error.to_string(), format!("{error:?}")];
    let mut next = error.source();
    while let Some(inner) = next {
        texts.push(format!("{inner} {inner:?}"));
        next = inner.source();
    }
    texts
}

/// The output of a Git command, trimmed.
pub fn git_output(dir: &Path, args: &[&str]) -> TestResult<String> {
    let out = Command::new("git").current_dir(dir).args(args).output()?;
    Ok(String::from_utf8(out.stdout)?.trim().to_owned())
}

/// A cache with the clone of the branch `main` at `url`, and the folder that holds the cache.
pub fn cloned_main(
    url: &GitUrl,
) -> TestResult<(
    codeskimr_source::GitCache,
    tempfile::TempDir,
    codeskimr_domain::BranchName,
)> {
    use codeskimr_application::cancel::CancelToken;
    use codeskimr_application::ports::SourceProvider;
    let cache_dir = tempfile::tempdir()?;
    let cache = codeskimr_source::GitCache::new(cache_dir.path().to_path_buf());
    let branch = codeskimr_domain::BranchName::new("main")?;
    let source = codeskimr_domain::ProjectSource::Git {
        url: url.clone(),
        branch: branch.clone(),
        credential: None,
    };
    codeskimr_source::SourceFetcher::new(cache.clone(), std::sync::Arc::new(TestStore::default()))
        .fetch(&source, &CancelToken::new())?;
    Ok((cache, cache_dir, branch))
}
