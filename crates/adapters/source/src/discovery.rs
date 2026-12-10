//! Walking a folder: ignore rules, language detection, hashing (blueprint section 7, "Discover").

use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError, mpsc};

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{DiscoveredFile, FileDiscovery};
use codeskimr_domain::{ContentHash, FolderPath, LanguageId, RelativePath, Scope, SourceFile};
use ignore::{DirEntry, WalkBuilder, WalkState};

use crate::consts::{GIT_DIR_NAME, GROWTH_PROBE_BYTES};
use crate::error::SourceError;
use crate::folder::open_folder;
use crate::hash::{hash_file, hash_reader};
use crate::languages::LanguageMap;
use crate::paths::relative_path;
use codeskimr_fsguard::open_regular;

/// Settings of a discovery run that come from the configuration.
#[derive(Debug, Clone)]
pub struct DiscoveryConfig {
    /// Folder names that are never entered, at any depth (`scan.excluded_folders`).
    pub excluded_folders: Vec<String>,
    /// Upper bound for the summed size of all discovered files, in bytes.
    pub max_total_bytes: u64,
}

/// Finds the files of a project with the `ignore` crate.
///
/// The result does not depend on the machine: only the `.gitignore` files inside the scanned
/// folder count (no global ignore file, no files of parent folders, no `.git/info/exclude`),
/// hidden files are scanned, and the `.git` folder is never entered.
///
/// If the scan is cancelled, `discover` returns the files found so far as `Ok`; the caller must
/// check its cancel token before using the list (the scan pipeline does).
///
/// A file or folder that cannot be read fails the whole run with `SRC-201`: dropping it silently
/// would make an incremental scan treat the file as deleted.
#[derive(Debug, Clone)]
pub struct WalkDiscovery {
    config: DiscoveryConfig,
    languages: LanguageMap,
}

impl WalkDiscovery {
    /// Creates the adapter.
    #[must_use]
    pub fn new(config: DiscoveryConfig, languages: LanguageMap) -> Self {
        Self { config, languages }
    }
}

/// A file or folder that could not be read.
struct Unreadable;

/// State shared by the worker threads of one walk.
struct Shared<'a> {
    root: &'a Path,
    scope: &'a Scope,
    languages: &'a LanguageMap,
    previous: HashMap<&'a str, (&'a ContentHash, &'a LanguageId)>,
    cancel: &'a CancelToken,
    total_bytes: AtomicU64,
    limit_bytes: u64,
    too_large: AtomicBool,
    unreadable: AtomicBool,
    /// The languages of the files without a shared extension, whatever the scope leaves out: the
    /// language of a project does not depend on the scope (ADR 0174).
    present: Mutex<HashSet<LanguageId>>,
}

impl FileDiscovery for WalkDiscovery {
    fn discover(
        &self,
        root: &FolderPath,
        previous: &[SourceFile],
        cancel: &CancelToken,
    ) -> Result<Vec<DiscoveredFile>, CodedError> {
        self.discover_scoped(root, previous, &Scope::default(), cancel)
    }

    /// Does not enter a folder that the scope leaves out and does not read a file of a language
    /// it leaves out, so neither counts against the size limit.
    fn discover_scoped(
        &self,
        root: &FolderPath,
        previous: &[SourceFile],
        scope: &Scope,
        cancel: &CancelToken,
    ) -> Result<Vec<DiscoveredFile>, CodedError> {
        open_folder(root)?;
        let shared = Shared {
            root: Path::new(root.as_str()),
            scope,
            languages: &self.languages,
            previous: previous
                .iter()
                .map(|file| (file.path.as_str(), (&file.content_hash, &file.language)))
                .collect(),
            cancel,
            total_bytes: AtomicU64::new(0),
            limit_bytes: self.config.max_total_bytes,
            too_large: AtomicBool::new(false),
            unreadable: AtomicBool::new(false),
            present: Mutex::new(HashSet::new()),
        };
        let mut files = walk(&shared, &self.config.excluded_folders);
        settle_shared(&shared, &mut files);
        if shared.too_large.load(Ordering::Acquire) {
            return Err(SourceError::TooLarge {
                limit_bytes: self.config.max_total_bytes,
            }
            .into());
        }
        if shared.unreadable.load(Ordering::Acquire) {
            return Err(SourceError::PathNotFound { path: root.clone() }.into());
        }
        files.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(files)
    }

    /// Reads at most `max_total_bytes` in all, like [`FileDiscovery::discover`]; a file after
    /// that counts as changed, as does one that grew beyond what is left.
    fn unchanged_files(
        &self,
        root: &FolderPath,
        files: &[SourceFile],
        cancel: &CancelToken,
    ) -> Result<Vec<RelativePath>, CodedError> {
        open_folder(root)?;
        let folder = Path::new(root.as_str());
        let mut left = self.config.max_total_bytes;
        Ok(files
            .iter()
            .take_while(|_| !cancel.is_cancelled())
            .filter(|file| is_unchanged(folder, file, &mut left))
            .map(|file| file.path.clone())
            .collect())
    }
}

/// Whether the file is still a regular file (not a link) with the content of the list. `left` is
/// the number of bytes that may still be read: the length is taken from the opened handle before
/// anything is read, and the read itself stops at it.
fn is_unchanged(root: &Path, file: &SourceFile, left: &mut u64) -> bool {
    let Ok(handle) = open_regular(&root.join(file.path.as_str())) else {
        return false;
    };
    let Some(length) = handle.metadata().ok().map(|meta| meta.len()) else {
        return false;
    };
    if length > *left {
        return false;
    }
    *left -= length;
    // One byte more than announced: a file that grew meanwhile does not match.
    hash_reader(handle.take(length.saturating_add(GROWTH_PROBE_BYTES)))
        .is_ok_and(|(size, hash)| size == length && hash == file.content_hash)
}

/// Runs the parallel walk and collects what the workers found.
fn walk(shared: &Shared<'_>, excluded: &[String]) -> Vec<DiscoveredFile> {
    let (sender, receiver) = mpsc::channel();
    let walker = builder(shared.root, shared.scope, excluded).build_parallel();
    walker.run(|| {
        let sender = sender.clone();
        Box::new(move |entry| {
            if shared.cancel.is_cancelled() || shared.too_large.load(Ordering::Acquire) {
                return WalkState::Quit;
            }
            match entry.ok().map(|entry| inspect(shared, &entry)) {
                Some(Ok(Some(file))) => {
                    // The receiver outlives the walk; a failed send cannot happen before it ends.
                    let _ = sender.send(file);
                }
                Some(Ok(None)) => {}
                Some(Err(Unreadable)) | None => shared.unreadable.store(true, Ordering::Release),
            }
            WalkState::Continue
        })
    });
    drop(sender);
    receiver.into_iter().collect()
}

/// A walker that honours `.gitignore` also outside Git repositories and skips excluded folders
/// and the folders that the scope leaves out.
pub(crate) fn builder(root: &Path, scope: &Scope, excluded: &[String]) -> WalkBuilder {
    let excluded: Vec<String> = excluded.to_vec();
    let scope = scope.clone();
    let base = root.to_path_buf();
    let mut builder = WalkBuilder::new(root);
    builder
        .require_git(false)
        .hidden(false)
        .git_global(false)
        .git_exclude(false)
        .ignore(false)
        .parents(false)
        .follow_links(false)
        .filter_entry(move |entry| {
            !is_excluded(entry, &excluded) && !is_left_out(entry, &base, &scope)
        });
    builder
}

/// Whether the entry is a folder whose name is on the exclusion list.
fn is_excluded(entry: &DirEntry, excluded: &[String]) -> bool {
    let is_dir = entry.file_type().is_some_and(|kind| kind.is_dir());
    is_dir
        && entry
            .file_name()
            .to_str()
            .is_some_and(|name| name == GIT_DIR_NAME || excluded.iter().any(|item| item == name))
}

/// Whether the entry is a folder that the scope leaves out. Nothing is looked up for a scope
/// without folders.
fn is_left_out(entry: &DirEntry, root: &Path, scope: &Scope) -> bool {
    let is_dir = entry.file_type().is_some_and(|kind| kind.is_dir());
    is_dir
        && !scope.folders().is_empty()
        && relative_path(root, entry.path()).is_some_and(|folder| !scope.covers_folder(&folder))
}

/// Whether the scope covers the language of a file; a file with a shared extension counts if the
/// scope covers any language that may own it (it is settled after the walk).
fn covers_file(shared: &Shared<'_>, path: &Path, language: &LanguageId) -> bool {
    shared.scope.covers_language(language)
        || shared
            .languages
            .candidates(path)
            .iter()
            .any(|candidate| shared.scope.covers_language(candidate))
}

/// Gives the files with a shared extension (`.h`) the language of the project: the owner of the
/// extension if the project holds files of it, else the first other candidate that it holds
/// files of (ADR 0174). A file whose settled language the scope leaves out is dropped.
fn settle_shared(shared: &Shared<'_>, files: &mut Vec<DiscoveredFile>) {
    let present = shared
        .present
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    let present: Vec<&LanguageId> = present.iter().collect();
    for file in files.iter_mut() {
        let path = Path::new(file.path.as_str());
        let Some(language) = shared.languages.settle(path, &present) else {
            continue;
        };
        if *language != file.language {
            file.language = language.clone();
            file.changed = shared.previous.get(file.path.as_str())
                != Some(&(&file.content_hash, &file.language));
        }
    }
    files.retain(|file| shared.scope.covers_language(&file.language));
}

/// Remembers the language of a file without a shared extension for [`settle_shared`].
fn note_language(shared: &Shared<'_>, path: &Path, language: &LanguageId) {
    if !shared.languages.is_shared(path) {
        shared
            .present
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(language.clone());
    }
}

/// Turns a walked entry into a discovered file, `Ok(None)` if it is not one of ours.
///
/// The size limit is checked on the file size before the content is read.
fn inspect(shared: &Shared<'_>, entry: &DirEntry) -> Result<Option<DiscoveredFile>, Unreadable> {
    if !entry.file_type().is_some_and(|kind| kind.is_file()) {
        return Ok(None);
    }
    let Some(language) = shared.languages.detect(entry.path()) else {
        return Ok(None);
    };
    note_language(shared, entry.path(), language);
    if !covers_file(shared, entry.path(), language) {
        return Ok(None);
    }
    let Some(path) = relative_path(shared.root, entry.path()) else {
        return Ok(None);
    };
    let size = entry.metadata().map_err(|_| Unreadable)?.len();
    if shared.total_bytes.fetch_add(size, Ordering::AcqRel) + size > shared.limit_bytes {
        shared.too_large.store(true, Ordering::Release);
        return Ok(None);
    }
    let (_, content_hash) = hash_file(entry.path()).map_err(|_| Unreadable)?;
    let changed = shared.previous.get(path.as_str()) != Some(&(&content_hash, language));
    Ok(Some(DiscoveredFile {
        path,
        language: language.clone(),
        content_hash,
        changed,
    }))
}
