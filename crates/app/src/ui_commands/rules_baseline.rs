//! The commands behind the tab "Rules" of the dialog "View entries" (ADR 0176): the first lists
//! the violations the held state `.codeskimr-baseline.toml` keeps as old burdens, the second
//! removes single ones. Neither takes a path from the caller, and the second never adds an entry.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_application::rules::{BASELINE_FILE, Baseline, BaselineEntry, report};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Permission, ProjectSource, Snapshot};
use serde::{Deserialize, Serialize};

use super::consts::{
    MAX_BASELINE_EDITS, RULES_BASELINE_EDIT, RULES_BASELINE_EDIT_DESCRIPTION,
    RULES_BASELINE_EDIT_TITLE, RULES_BASELINE_ENTRIES, RULES_BASELINE_ENTRIES_DESCRIPTION,
    RULES_BASELINE_ENTRIES_TITLE,
};
use super::explorer::ExplorerPorts;
use super::layers::write_project_file;
use super::rules::{ShowInput, SymbolRef};
use crate::project_file::lock_project_files;
use crate::rules_check::{project_file_state, project_files};
use codeskimr_application::locate::locate;

/// One held violation as the dialog shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HeldEntry {
    /// Id of the rule.
    pub rule: String,
    /// The referring symbol.
    pub from: String,
    /// The symbol it must not reach.
    pub to: String,
    /// Whether the newest scan has no such violation any more; `false` while there is no scan.
    pub done: bool,
    /// The symbol of `from` in the newest scan, `None` if it has none.
    pub from_symbol: Option<SymbolRef>,
    /// The symbol of `to` in the newest scan, `None` if it has none.
    pub to_symbol: Option<SymbolRef>,
}

/// What `rules.baseline_entries` answers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HeldEntries {
    /// The day the state was held, `None` if it never was.
    pub held_on: Option<String>,
    /// Whether a scan exists, so that `done` means something.
    pub scanned: bool,
    /// The entries in the order of the file.
    pub entries: Vec<HeldEntry>,
}

/// The project and its newest scan; only a folder project has a held state.
fn folder_files(
    ports: &ExplorerPorts,
    project: u64,
) -> Result<
    (
        codeskimr_domain::Project,
        Option<codeskimr_domain::Snapshot>,
    ),
    CodedError,
> {
    let (project, snapshot) = ports.project_and_newest(project)?;
    if !matches!(project.source, ProjectSource::Folder(_)) {
        return Err(CodedError::new(ErrorCode::ProjectSourceInvalid));
    }
    Ok((project, snapshot))
}

/// Lists the held violations of a folder project.
pub struct RulesBaselineEntries {
    pub(super) ports: Arc<ExplorerPorts>,
}

impl Command for RulesBaselineEntries {
    type Input = ShowInput;
    type Output = HeldEntries;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(RULES_BASELINE_ENTRIES),
        title_key: RULES_BASELINE_ENTRIES_TITLE,
        description_key: RULES_BASELINE_ENTRIES_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    /// # Errors
    /// - `PRJ-201` for an unknown project, `PRJ-101` for a Git project.
    /// - `CFG-101` / `CFG-102` if the project file or the held state cannot be read.
    fn execute(&self, request: Request<'_, Self>) -> Result<HeldEntries, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let (project, snapshot) = folder_files(&self.ports, request.input.project)?;
        let files = project_files(&project.source)?;
        let Some(held) = files.baseline.as_ref() else {
            return Ok(HeldEntries {
                held_on: None,
                scanned: snapshot.is_some(),
                entries: Vec::new(),
            });
        };
        let gone: BTreeSet<BaselineEntry> = match &snapshot {
            Some(snapshot) => report(
                &files.rules,
                files.layers.as_deref().unwrap_or(&project.layers),
                Some(held),
                self.ports.references.as_ref(),
                snapshot.id,
            )?
            .resolved
            .into_iter()
            .collect(),
            None => BTreeSet::new(),
        };
        Ok(HeldEntries {
            held_on: Some(held.held_on.clone()),
            scanned: snapshot.is_some(),
            entries: self.entry_rows(held, &gone, snapshot.as_ref()),
        })
    }
}

impl RulesBaselineEntries {
    /// The rows of the held entries: each with the symbols of its two names and whether the finding
    /// is gone.
    fn entry_rows(
        &self,
        held: &Baseline,
        gone: &BTreeSet<BaselineEntry>,
        snapshot: Option<&Snapshot>,
    ) -> Vec<HeldEntry> {
        held.entries
            .iter()
            .map(|entry| HeldEntry {
                rule: entry.rule.clone(),
                from: entry.from.clone(),
                to: entry.to.clone(),
                done: gone.contains(entry),
                from_symbol: self.symbol(snapshot, &entry.from),
                to_symbol: self.symbol(snapshot, &entry.to),
            })
            .collect()
    }

    /// The symbol a name stands for in the newest scan, if there is a scan and it knows the name.
    fn symbol(&self, snapshot: Option<&Snapshot>, name: &str) -> Option<SymbolRef> {
        locate(self.ports.index.as_ref(), snapshot?.id, name).map(SymbolRef::from)
    }
}

/// The input of `rules.baseline_edit`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeldEditInput {
    /// Id of the project.
    pub project: u64,
    /// The entries to remove.
    pub remove: Vec<HeldNamed>,
}

/// An entry named by its rule and its two symbols.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeldNamed {
    /// Id of the rule.
    pub rule: String,
    /// The referring symbol.
    pub from: String,
    /// The symbol it must not reach.
    pub to: String,
}

/// What `rules.baseline_edit` did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct HeldEdited {
    /// How many entries the held state keeps.
    pub entries: usize,
    /// How many entries were removed.
    pub removed: usize,
}

/// Removes held violations of a folder project.
pub struct RulesBaselineEdit {
    pub(super) ports: Arc<ExplorerPorts>,
}

impl Command for RulesBaselineEdit {
    type Input = HeldEditInput;
    type Output = HeldEdited;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(RULES_BASELINE_EDIT),
        title_key: RULES_BASELINE_EDIT_TITLE,
        description_key: RULES_BASELINE_EDIT_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::Manage,
    };

    /// # Errors
    /// - `AUTH-401` without the right to manage.
    /// - `CFG-101` for too many entries.
    /// - `PRJ-201` for an unknown project, `PRJ-101` for a Git project or a project without a held
    ///   state.
    /// - `CFG-102` if the held state is not valid, `CFG-104` if the file cannot be written.
    fn execute(&self, request: Request<'_, Self>) -> Result<HeldEdited, CodedError> {
        access::require(request.principal, Permission::Manage)?;
        if request.input.remove.len() > MAX_BASELINE_EDITS {
            return Err(CodedError::new(ErrorCode::ConfigInvalidValue));
        }
        let (project, _) = folder_files(&self.ports, request.input.project)?;
        let ProjectSource::Folder(folder) = &project.source else {
            return Err(CodedError::new(ErrorCode::ProjectSourceInvalid));
        };
        let _files = lock_project_files();
        project_file_state(&project.source)?;
        let held = project_files(&project.source)?
            .baseline
            .ok_or_else(|| CodedError::new(ErrorCode::ProjectSourceInvalid))?;
        let remove: Vec<BaselineEntry> = request
            .input
            .remove
            .iter()
            .map(|named| BaselineEntry {
                rule: named.rule.clone(),
                from: named.from.clone(),
                to: named.to.clone(),
            })
            .collect();
        let kept = held.without(&remove);
        write_project_file(
            &Path::new(folder.as_str()).join(BASELINE_FILE),
            &kept.to_text()?,
        )?;
        Ok(HeldEdited {
            entries: kept.entries.len(),
            removed: held.entries.len() - kept.entries.len(),
        })
    }
}
