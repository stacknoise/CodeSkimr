//! The command `settings.list_preview`: which files of the newest scan each entry of a list
//! setting would match (mock 67). It reads the scan and changes nothing; the entries may be an
//! unsaved draft.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::conventions::{EntryMatches, PreviewKind, preview};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::ProjectRepository;
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Permission, ProjectId};
use serde::{Deserialize, Serialize};

use crate::consts::{UI_LIST_MAX_ENTRIES, UI_LIST_MAX_ENTRY_CHARS};

use super::consts::{
    PREVIEW_KEY_FOLDERS, PREVIEW_KEY_PATTERNS, PREVIEW_SAMPLES, SETTINGS_LIST_PREVIEW,
    SETTINGS_LIST_PREVIEW_DESCRIPTION, SETTINGS_LIST_PREVIEW_TITLE,
};

/// The input of `settings.list_preview`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreviewInput {
    /// Id of the project whose newest scan is looked at.
    pub project: u64,
    /// The dotted key of the list setting: `conventions.test_folders` or `conventions.test_patterns`.
    pub key: String,
    /// The entries of the draft, one per line of the dialog.
    pub entries: Vec<String>,
}

/// What one entry matches.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EntryOut {
    /// The entry as given.
    pub entry: String,
    /// Whether the entry is usable; a glob that does not compile is not.
    pub valid: bool,
    /// How many files of the newest scan it matches.
    pub count: u32,
    /// The first files it matches.
    pub samples: Vec<String>,
}

/// The answer of `settings.list_preview`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PreviewOut {
    /// How many files the newest scan has; zero if there is no scan yet.
    pub files: u32,
    /// One row per entry, in the order given.
    pub entries: Vec<EntryOut>,
}

impl From<EntryMatches> for EntryOut {
    fn from(found: EntryMatches) -> Self {
        Self {
            entry: found.entry,
            valid: found.valid,
            count: found.count,
            samples: found
                .samples
                .iter()
                .map(|path| path.as_str().to_owned())
                .collect(),
        }
    }
}

/// Shows which files of the newest scan the entries of a list setting match.
pub struct SettingsListPreview {
    pub(super) projects: Arc<dyn ProjectRepository>,
}

impl SettingsListPreview {
    /// The entries are held to the limits of saving a list, so that nobody can make the server
    /// build thousands of globs and run each over every file of a project (REST reaches this).
    fn check_size(entries: &[String]) -> Result<(), CodedError> {
        let too_long = |entry: &String| entry.chars().count() > UI_LIST_MAX_ENTRY_CHARS;
        if entries.len() > UI_LIST_MAX_ENTRIES || entries.iter().any(too_long) {
            return Err(CodedError::new(ErrorCode::RequestInvalid));
        }
        Ok(())
    }

    fn kind_of(key: &str) -> Result<PreviewKind, CodedError> {
        match key {
            PREVIEW_KEY_FOLDERS => Ok(PreviewKind::Folders),
            PREVIEW_KEY_PATTERNS => Ok(PreviewKind::Patterns),
            _ => Err(CodedError::new(ErrorCode::RequestInvalid)),
        }
    }
}

impl Command for SettingsListPreview {
    type Input = PreviewInput;
    type Output = PreviewOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(SETTINGS_LIST_PREVIEW),
        title_key: SETTINGS_LIST_PREVIEW_TITLE,
        description_key: SETTINGS_LIST_PREVIEW_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    /// # Errors
    /// `AUTH-401` without the right to read, `API-101` for a key without a preview or too many or too long entries, `PRJ-201`
    /// for an unknown project.
    fn execute(&self, request: Request<'_, Self>) -> Result<PreviewOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let kind = Self::kind_of(&request.input.key)?;
        Self::check_size(&request.input.entries)?;
        let files: Vec<_> = self
            .projects
            .latest_files(ProjectId::new(request.input.project))?
            .into_iter()
            .map(|file| file.path)
            .collect();
        let entries = preview(kind, &request.input.entries, &files, PREVIEW_SAMPLES);
        Ok(PreviewOut {
            files: u32::try_from(files.len()).unwrap_or(u32::MAX),
            entries: entries.into_iter().map(EntryOut::from).collect(),
        })
    }
}
