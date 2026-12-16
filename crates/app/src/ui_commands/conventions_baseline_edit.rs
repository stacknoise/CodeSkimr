//! The commands behind the dialog "View entries" of the screen "Conventions" (ADR 0176): the first
//! lists the entries of the baseline of known findings, the second removes entries and sets their
//! notes. Neither takes a path from the caller, and the second never adds an entry.

use std::sync::Arc;

use codeskimr_application::{
    access::require,
    conventions::{Baseline, Identity, Known},
    error::CodedError,
    registry::{Command, CommandDescriptor, CommandId, Request},
};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::Permission;
use codeskimr_screens::conventions_findings::{KeptFindings, entry_state};
use codeskimr_source::FolderText;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::consts::{
    CONVENTIONS_BASELINE_EDIT, CONVENTIONS_BASELINE_EDIT_DESCRIPTION,
    CONVENTIONS_BASELINE_EDIT_TITLE, CONVENTIONS_BASELINE_ENTRIES,
    CONVENTIONS_BASELINE_ENTRIES_DESCRIPTION, CONVENTIONS_BASELINE_ENTRIES_TITLE,
    MAX_BASELINE_EDITS, MAX_BASELINE_NOTE_CHARS,
};
use super::conventions::ConventionsPorts;
use crate::check::store_baseline;
use crate::project_file::lock_project_files;

/// The input of `conventions.baseline_entries`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntriesInput {
    /// Id of the project.
    pub project: u64,
}

/// One entry of the baseline as the dialog shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Entry {
    /// Id of the rule, such as `CHK-104`.
    pub rule: String,
    /// Path of the file below the project folder.
    pub path: String,
    /// Qualified name of the function.
    pub symbol: String,
    /// Why the finding is known; empty if nobody said.
    pub note: String,
    /// No finding of the last check matches the entry any more: the debt is paid.
    pub done: bool,
    /// The symbol of the newest scan for its function, `null` if there is none.
    pub symbol_ref: Value,
}

/// What `conventions.baseline_entries` answers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Entries {
    /// The entries, sorted by rule, path and symbol.
    pub entries: Vec<Entry>,
}

/// Lists the entries of the baseline of a folder project.
pub struct ConventionsBaselineEntries {
    pub(super) ports: Arc<ConventionsPorts>,
}

impl Command for ConventionsBaselineEntries {
    type Input = EntriesInput;
    type Output = Entries;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(CONVENTIONS_BASELINE_ENTRIES),
        title_key: CONVENTIONS_BASELINE_ENTRIES_TITLE,
        description_key: CONVENTIONS_BASELINE_ENTRIES_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::ReadSource,
    };

    /// # Errors
    /// - `AUTH-401` without the right to read source.
    /// - `PRJ-201` for an unknown project, `PRJ-101` for a Git project.
    /// - `CFG-102` if the baseline file is not valid.
    fn execute(&self, request: Request<'_, Self>) -> Result<Entries, CodedError> {
        require(request.principal, Permission::ReadSource)?;
        let root = self.ports.folder_of(request.input.project)?;
        let baseline = Baseline::load(&FolderText, &root)?;
        let findings = self
            .ports
            .findings(*request.principal, request.input.project)?;
        let entry = |known: &Known| entry_of(known, &findings);
        Ok(Entries {
            entries: baseline.entries().iter().map(entry).collect(),
        })
    }
}

fn entry_of(known: &Known, findings: &[Value]) -> Entry {
    let (done, symbol_ref) = entry_state(findings, &known.rule, &known.path, &known.symbol);
    Entry {
        rule: known.rule.clone(),
        path: known.path.clone(),
        symbol: known.symbol.clone(),
        note: known.note.clone().unwrap_or_default(),
        done,
        symbol_ref,
    }
}

/// An entry named by its rule, path and symbol.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Named {
    /// Id of the rule.
    pub rule: String,
    /// Path of the file below the project folder.
    pub path: String,
    /// Qualified name of the function.
    pub symbol: String,
}

impl Named {
    fn identity(&self) -> Identity {
        (self.rule.clone(), self.path.clone(), self.symbol.clone())
    }
}

/// A note for the entry `entry`; an empty note clears it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Noted {
    /// The entry.
    #[serde(flatten)]
    pub entry: Named,
    /// The note.
    pub note: String,
}

/// The input of `conventions.baseline_edit`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditInput {
    /// Id of the project.
    pub project: u64,
    /// The entries to remove.
    #[serde(default)]
    pub remove: Vec<Named>,
    /// The notes to set.
    #[serde(default)]
    pub notes: Vec<Noted>,
}

/// What `conventions.baseline_edit` did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Edited {
    /// How many entries the baseline lists now.
    pub entries: usize,
    /// How many entries were removed.
    pub removed: usize,
}

/// Removes entries of the baseline of a folder project and sets notes.
pub struct ConventionsBaselineEdit {
    pub(super) ports: Arc<ConventionsPorts>,
}

impl Command for ConventionsBaselineEdit {
    type Input = EditInput;
    type Output = Edited;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(CONVENTIONS_BASELINE_EDIT),
        title_key: CONVENTIONS_BASELINE_EDIT_TITLE,
        description_key: CONVENTIONS_BASELINE_EDIT_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::Manage,
    };

    /// # Errors
    /// - `AUTH-401` without the right to manage.
    /// - `CFG-101` for too many edits or a note that is too long.
    /// - `PRJ-304` if a check of the project is running.
    /// - `PRJ-201` for an unknown project, `PRJ-101` for a Git project.
    /// - `CFG-102` if the baseline file is not valid, `CFG-108` if it cannot be written.
    fn execute(&self, request: Request<'_, Self>) -> Result<Edited, CodedError> {
        require(request.principal, Permission::Manage)?;
        let input = &request.input;
        if input.remove.len() + input.notes.len() > MAX_BASELINE_EDITS
            || input
                .notes
                .iter()
                .any(|noted| noted.note.chars().count() > MAX_BASELINE_NOTE_CHARS)
        {
            return Err(CodedError::new(ErrorCode::ConfigInvalidValue));
        }
        let root = self.ports.folder_of(input.project)?;
        let _run = self.ports.running.begin(input.project)?;
        let _files = lock_project_files();
        let old = Baseline::load(&FolderText, &root)?;
        let remove: Vec<Identity> = input.remove.iter().map(Named::identity).collect();
        let notes: Vec<(Identity, String)> = input
            .notes
            .iter()
            .map(|noted| (noted.entry.identity(), noted.note.clone()))
            .collect();
        let before = old.len();
        let edited = old.edited(&remove, &notes);
        store_baseline(&root, &edited)?;
        Ok(Edited {
            entries: edited.len(),
            removed: before - edited.len(),
        })
    }
}
