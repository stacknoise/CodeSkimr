//! `projects.browse`: a look into a folder before it becomes a main project with sub projects
//! (ADR 0256). One walk like a scan's counts files and lines per folder and finds the marker
//! files. It parses nothing and writes nothing; the answer feeds the tree of the dialog.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, PoisonError};

use codeskimr_application::access;
use codeskimr_application::browse::{BlockReason, blocked_by};
use codeskimr_application::cancel::CancelToken;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{BrowsedFolder, FolderBrowser, GitBrowser};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_application::scope::checked_scope;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Permission, ProjectId, ProjectSource, RelativePath};
use serde::{Deserialize, Serialize};

use crate::consts::{
    BLOCK_CONTAINS, BLOCK_INSIDE, BLOCK_SAME, BROWSE_MAX_RUNNING, BROWSE_REQUEST_MAX_CHARS,
    PROJECTS_BROWSE, PROJECTS_BROWSE_CANCEL, PROJECTS_BROWSE_CANCEL_DESCRIPTION,
    PROJECTS_BROWSE_CANCEL_TITLE, PROJECTS_BROWSE_DESCRIPTION, PROJECTS_BROWSE_TITLE,
};
use crate::sources::MainSources;

/// Turns the text of the dialog into the source to browse (the composition root knows how a source
/// is classified and made canonical).
pub trait BrowseSource: Send + Sync {
    /// The source that `text` names: a folder, or a Git address with the branch and the stored
    /// credential of the dialog.
    ///
    /// # Errors
    /// `PRJ-101` if the text is neither an existing folder nor a Git address, `SRC-` codes for a
    /// branch or a credential that cannot be used.
    fn source(
        &self,
        text: &str,
        branch: Option<&str>,
        credential: Option<&str>,
    ) -> Result<ProjectSource, CodedError>;
}

/// The input of `projects.browse`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct BrowseInput {
    /// The folder that the user typed or picked.
    pub source: String,
    /// A main project to browse again, when sub projects are added to it: its own source and
    /// login are used, and `source`, `branch` and `credential` are ignored. The page never sees
    /// the login of a project.
    #[serde(default)]
    pub project: Option<u64>,
    /// The branch of a Git source.
    #[serde(default)]
    pub branch: Option<String>,
    /// Name of the stored credential a Git source logs in with.
    #[serde(default)]
    pub credential: Option<String>,
    /// The sub paths of the sub projects that exist already, when sub projects are added to an
    /// existing main project; empty for a new one.
    #[serde(default)]
    pub taken: Vec<String>,
    /// A name the dialog chose for this call, so that `projects.browse_cancel` can stop it when the
    /// dialog closes. Left out, or longer than `BROWSE_REQUEST_MAX_CHARS`, the call cannot be
    /// stopped from outside.
    #[serde(default)]
    pub request: Option<String>,
}

/// The browses that run and can be stopped, by the request name the dialog chose.
#[derive(Debug, Default)]
pub struct BrowseJobs(Mutex<BrowseState>);

/// The browses that run, and the stops that came before their browse did.
#[derive(Debug, Default)]
struct BrowseState {
    running: HashMap<String, CancelToken>,
    /// Names that were stopped before a browse took them (the dialog closed while the request was
    /// still on its way); the oldest leave first once `BROWSE_MAX_RUNNING` are held.
    early: VecDeque<String>,
}

/// A browse that is entered in `BrowseJobs`; it leaves the list when it is dropped.
struct Running<'a> {
    jobs: &'a BrowseJobs,
    request: Option<&'a str>,
}

/// Whether `name` can be used to stop a browse.
fn usable(name: &str) -> bool {
    !name.is_empty() && name.chars().count() <= BROWSE_REQUEST_MAX_CHARS
}

impl BrowseJobs {
    fn state(&self) -> std::sync::MutexGuard<'_, BrowseState> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Enters a browse under `request` and gives the token that stops it; a browse without a
    /// usable name, or one past `BROWSE_MAX_RUNNING`, gets a token nobody else holds. A name that
    /// was stopped before gives a token that is stopped already.
    fn start<'a>(&'a self, request: Option<&'a str>) -> (CancelToken, Running<'a>) {
        let token = CancelToken::new();
        let mut state = self.state();
        let kept = request.filter(|name| {
            usable(name)
                && state.running.len() < BROWSE_MAX_RUNNING
                && !state.running.contains_key(*name)
        });
        if let Some(name) = kept {
            if let Some(at) = state.early.iter().position(|early| early == name) {
                state.early.remove(at);
                token.cancel();
            }
            state.running.insert(name.to_owned(), token.clone());
        }
        (
            token,
            Running {
                jobs: self,
                request: kept,
            },
        )
    }

    /// Stops the browse that runs under `request`; whether there was one. Without one the stop is
    /// kept for the browse that may still arrive under that name.
    fn cancel(&self, request: &str) -> bool {
        let mut state = self.state();
        if let Some(token) = state.running.get(request) {
            token.cancel();
            return true;
        }
        if usable(request) && !state.early.iter().any(|early| early == request) {
            if state.early.len() >= BROWSE_MAX_RUNNING {
                state.early.pop_front();
            }
            state.early.push_back(request.to_owned());
        }
        false
    }
}

impl Drop for Running<'_> {
    fn drop(&mut self) {
        if let Some(name) = self.request {
            self.jobs.state().running.remove(name);
        }
    }
}

/// The input of `projects.browse_cancel`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct BrowseCancelInput {
    /// The `request` of the `projects.browse` call to stop.
    pub request: String,
}

/// What `projects.browse_cancel` reports back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BrowseCancelled {
    /// Whether a browse ran under that name and was asked to stop.
    pub cancelled: bool,
}

/// Stops a look into a folder that is still running.
pub struct CancelBrowse {
    pub(super) jobs: Arc<BrowseJobs>,
}

impl Command for CancelBrowse {
    type Input = BrowseCancelInput;
    type Output = BrowseCancelled;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(PROJECTS_BROWSE_CANCEL),
        title_key: PROJECTS_BROWSE_CANCEL_TITLE,
        description_key: PROJECTS_BROWSE_CANCEL_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::RegisterProject,
    };

    /// # Errors
    /// `AUTH-401` without the right to register projects.
    fn execute(&self, request: Request<'_, Self>) -> Result<BrowseCancelled, CodedError> {
        access::require(request.principal, Permission::RegisterProject)?;
        Ok(BrowseCancelled {
            cancelled: self.jobs.cancel(&request.input.request),
        })
    }
}

/// Why a folder cannot be chosen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BlockedOut {
    /// `same`, `inside` (below a taken folder) or `contains` (holds a taken folder).
    pub reason: &'static str,
    /// The taken folder that blocks it.
    pub by: String,
}

/// The files of one language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LanguageOut {
    /// Id of the language pack.
    pub language: String,
    /// Number of files of the language at or below the folder.
    pub files: u64,
}

/// One folder of the answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FolderOut {
    /// Path below the browsed folder; empty for the browsed folder itself.
    pub path: String,
    /// Number of files with a known language at or below the folder.
    pub files: u64,
    /// Number of lines of those files.
    pub lines: u64,
    /// The languages of those files, the most files first.
    pub languages: Vec<LanguageOut>,
    /// The marker files that lie directly in the folder.
    pub markers: Vec<String>,
    /// The folder has a marker file: the dialog shows it as a suggestion, never chosen by itself.
    pub suggested: bool,
    /// Why the folder cannot be chosen; `null` if it can.
    pub blocked: Option<BlockedOut>,
}

/// What `projects.browse` reports back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Browsed {
    /// Whether the source could be browsed; always `true` since the probe clone browses a Git
    /// source too.
    pub supported: bool,
    /// The folder or the address that was browsed, as the source would be registered.
    pub root: Option<String>,
    /// The folders in path order, the browsed folder first.
    pub folders: Vec<FolderOut>,
}

/// Looks into a folder for the tree of sub projects.
pub struct BrowseProject {
    pub(super) browser: Arc<dyn FolderBrowser>,
    pub(super) git: Arc<dyn GitBrowser>,
    pub(super) source: Arc<dyn BrowseSource>,
    pub(super) mains: Arc<dyn MainSources>,
    pub(super) max_entries: u32,
    pub(super) jobs: Arc<BrowseJobs>,
}

impl Command for BrowseProject {
    type Input = BrowseInput;
    type Output = Browsed;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(PROJECTS_BROWSE),
        title_key: PROJECTS_BROWSE_TITLE,
        description_key: PROJECTS_BROWSE_DESCRIPTION,
        shortcut: None,
        // Not "read only": it walks a folder on disk, like `projects.suggest_name`.
        read_only: false,
        permission: Permission::RegisterProject,
    };

    /// # Errors
    /// `AUTH-401` without the right to register projects, `PRJ-101` if the text is no source,
    /// `PRJ-103` if a taken path is no folder inside the source, `SRC-201` if the folder cannot be
    /// read, `SRC-501` if its files are larger than a scan allows, `JOB-102` if
    /// `projects.browse_cancel` stopped it.
    fn execute(&self, request: Request<'_, Self>) -> Result<Browsed, CodedError> {
        access::require(request.principal, Permission::RegisterProject)?;
        self.answer(&request.input)
    }
}

impl BrowseProject {
    /// The folders of the source of `input` with their counts and blocked marks.
    fn answer(&self, input: &BrowseInput) -> Result<Browsed, CodedError> {
        let source = match input.project {
            Some(main) => self.mains.source_of(ProjectId::new(main))?,
            None => self.source.source(
                input.source.trim(),
                input.branch.as_deref(),
                input.credential.as_deref(),
            )?,
        };
        let taken: Vec<RelativePath> = checked_scope(&[], &input.taken, self.max_entries)?
            .folders()
            .iter()
            .cloned()
            .collect();
        let (cancel, _running) = self.jobs.start(input.request.as_deref());
        let (root, found) = match &source {
            ProjectSource::Folder(root) => (root.to_string(), self.browser.browse(root, &cancel)?),
            ProjectSource::Git { url, .. } => (url.to_string(), self.git.browse(&source, &cancel)?),
        };
        // A stopped walk hands back the folders it saw so far: that is no answer.
        if cancel.is_cancelled() {
            return Err(CodedError::new(ErrorCode::JobCancelled));
        }
        Ok(Browsed {
            supported: true,
            root: Some(root),
            folders: found
                .into_iter()
                .map(|folder| folder_out(folder, &taken))
                .collect(),
        })
    }
}

fn folder_out(folder: BrowsedFolder, taken: &[RelativePath]) -> FolderOut {
    let blocked = RelativePath::new(folder.path.clone())
        .ok()
        .and_then(|path| blocked_by(&path, taken))
        .map(|blocked| BlockedOut {
            reason: match blocked.reason {
                BlockReason::Same => BLOCK_SAME,
                BlockReason::Inside => BLOCK_INSIDE,
                BlockReason::Contains => BLOCK_CONTAINS,
            },
            by: blocked.by.to_string(),
        });
    FolderOut {
        suggested: !folder.markers.is_empty(),
        path: folder.path,
        files: folder.files,
        lines: folder.lines,
        languages: folder
            .languages
            .into_iter()
            .map(|item| LanguageOut {
                language: item.language.to_string(),
                files: item.files,
            })
            .collect(),
        markers: folder.markers,
        blocked,
    }
}

#[cfg(test)]
#[path = "browse_tests.rs"]
mod tests;
