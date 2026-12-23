//! Agents change the layers and architecture rules of a project through MCP (ADR 0188).
//!
//! The edit is previewed first and written only with the digest of that preview. Only the setting
//! `architecture.agent_write` of the project decides whether it may happen at all and whether a
//! change that loosens the architecture is allowed. The text of the project file outside the
//! `layers` and `rules` tables is kept as it is; nothing here touches Git.

mod consts;
mod diff;
mod weaken;

use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, VecDeque};
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{ArchitectureWrite, ProjectId};

use crate::config::{
    Config, ConfigLayer, LayerRule, LayerSource, Rules, with_exact_layers_keeping_levels,
    with_rules,
};
use crate::error::CodedError;
use crate::level2::hides_text;
use crate::ports::{ArchitectureSettings, ProjectFileText};
use consts::{MAX_LAYERS, MAX_REASON_CHARS, MAX_RULES, MAX_WRITES_PER_WINDOW, WRITE_WINDOW};
use diff::line_diff;
pub use weaken::{Change, Item, Kind, State};

/// What an agent asks for: the whole list of layers, the rules, or both. A part that is left out
/// is not touched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchitectureEdit {
    /// The layers the project file gets, outermost first, each with the `may_use` it carries.
    pub layers: Option<Vec<LayerRule>>,
    /// The rules the project file gets.
    pub rules: Option<Rules>,
}

/// What an edit would do, and what it needs to be written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preview {
    /// The setting of the project.
    pub mode: ArchitectureWrite,
    /// The layers and rules as the file has them now.
    pub current: State,
    /// The layers and rules as they would be.
    pub wanted: State,
    /// What differs, the loosening changes marked.
    pub changes: Vec<Change>,
    /// The lines that differ in the file; `None` if nothing differs or the file is too long.
    pub diff: Option<String>,
    /// Binds the preview to the project, the file as it is now and the text that would be written.
    pub digest: String,
    /// The text that would be written.
    pub text: String,
    /// The version of the file the preview was made from.
    pub file_version: String,
}

impl Preview {
    /// Whether any change loosens the architecture.
    #[must_use]
    pub fn weakens(&self) -> bool {
        self.changes.iter().any(|change| change.weakens)
    }
}

/// The edits of layers and rules by agents.
pub struct ArchitectureEdits {
    settings: Arc<dyn ArchitectureSettings>,
    files: Arc<dyn ProjectFileText>,
    writes: Mutex<HashMap<ProjectId, VecDeque<Instant>>>,
}

fn state_of(text: &str) -> Result<State, CodedError> {
    let layer = ConfigLayer::parse(LayerSource::Project, text).map_err(CodedError::caused_by)?;
    let config = Config::resolve(&[layer]).map_err(CodedError::caused_by)?;
    Ok(State {
        layers: config.layers,
        rules: config.rules,
    })
}

fn invalid() -> CodedError {
    CodedError::new(ErrorCode::ConfigInvalidValue)
}

/// Refuses an edit that asks for nothing, for too much, or carries a text that hides something.
fn check_size(edit: &ArchitectureEdit) -> Result<(), CodedError> {
    if edit.layers.is_none() && edit.rules.is_none() {
        return Err(invalid());
    }
    let layers = edit.layers.as_ref().map_or(0, Vec::len);
    let rules = edit
        .rules
        .as_ref()
        .map_or(0, |rules| rules.forbid.len() + rules.public_api.len());
    if layers > MAX_LAYERS || rules > MAX_RULES {
        return Err(invalid());
    }
    let reasons = edit
        .rules
        .iter()
        .flat_map(|rules| rules.forbid.iter())
        .filter_map(|rule| rule.reason.as_deref());
    if reasons
        .into_iter()
        .any(|reason| reason.chars().count() > MAX_REASON_CHARS)
    {
        return Err(invalid());
    }
    if texts_of(edit).any(hides_text) {
        return Err(invalid());
    }
    Ok(())
}

/// Every text of the edit: names, namespaces, prefixes and reasons.
fn texts_of(edit: &ArchitectureEdit) -> impl Iterator<Item = &str> {
    let layers = edit.layers.iter().flatten().flat_map(|layer| {
        let used = layer.may_use.iter().flatten();
        let spaces = layer.namespaces.iter();
        std::iter::once(&layer.name).chain(spaces).chain(used)
    });
    let rules = edit.rules.iter().flat_map(|rules| {
        let forbid = rules.forbid.iter().flat_map(|rule| {
            let ends = [&rule.from, &rule.to];
            ends.into_iter()
                .map(String::as_str)
                .chain(rule.reason.as_deref())
        });
        let api = rules.public_api.iter().flat_map(|rule| {
            std::iter::once(&rule.module)
                .chain(rule.internal.iter())
                .map(String::as_str)
        });
        forbid.chain(api).collect::<Vec<_>>()
    });
    layers.map(String::as_str).chain(rules)
}

fn digest_of(project: ProjectId, version: &str, text: &str) -> String {
    let mut hasher = DefaultHasher::new();
    (project.get(), version, text).hash(&mut hasher);
    hasher.finish().to_string()
}

impl ArchitectureEdits {
    /// Builds the service over the setting and the project files.
    #[must_use]
    pub fn new(settings: Arc<dyn ArchitectureSettings>, files: Arc<dyn ProjectFileText>) -> Self {
        Self {
            settings,
            files,
            writes: Mutex::new(HashMap::new()),
        }
    }

    /// What agents may write into the project.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    pub fn mode(&self, project: ProjectId) -> Result<ArchitectureWrite, CodedError> {
        self.settings.architecture_write(project)
    }

    /// Sets what agents may write into the project; only a command of the UI calls this.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    pub fn set_mode(&self, project: ProjectId, value: ArchitectureWrite) -> Result<(), CodedError> {
        self.settings.set_architecture_write(project, value)
    }

    /// Shows what `edit` would do, and writes nothing.
    ///
    /// # Errors
    /// - `CFG-110` if the setting of the project is `off`.
    /// - `PRJ-201` for an unknown project, `PRJ-101` for a Git project.
    /// - `CFG-101` if the edit asks for nothing, for too much or for something invalid, `CFG-102`
    ///   if the file cannot be read as TOML.
    pub fn preview(
        &self,
        project: ProjectId,
        edit: &ArchitectureEdit,
    ) -> Result<Preview, CodedError> {
        let mode = self.settings.architecture_write(project)?;
        if mode == ArchitectureWrite::Off {
            return Err(CodedError::new(ErrorCode::ArchitectureWriteNotAllowed));
        }
        check_size(edit)?;
        let file = self.files.read(project)?;
        let current = state_of(&file.text)?;
        let mut text = file.text.clone();
        if let Some(layers) = &edit.layers {
            text =
                with_exact_layers_keeping_levels(&text, layers).map_err(CodedError::caused_by)?;
        }
        if let Some(rules) = &edit.rules {
            text = with_rules(&text, rules).map_err(CodedError::caused_by)?;
        }
        let wanted = state_of(&text)?;
        Ok(Preview {
            mode,
            changes: weaken::changes(&current, &wanted),
            diff: line_diff(&file.text, &text),
            digest: digest_of(project, &file.version, &text),
            current,
            wanted,
            text,
            file_version: file.version,
        })
    }

    /// Writes `edit` into the project file if `digest` is the one of its preview.
    ///
    /// # Errors
    /// - The errors of [`ArchitectureEdits::preview`].
    /// - `CFG-111` if the setting is `strengthen` and the edit loosens something.
    /// - `CFG-112` if `digest` is not the digest of the preview of this edit and the file now.
    /// - `CFG-113` if the project was written too often in the last minute.
    /// - `CFG-106` if the file changed while it was written, `CFG-104` if it cannot be written.
    pub fn apply(
        &self,
        project: ProjectId,
        edit: &ArchitectureEdit,
        digest: &str,
    ) -> Result<Preview, CodedError> {
        let preview = self.preview(project, edit)?;
        if preview.mode == ArchitectureWrite::Strengthen && preview.weakens() {
            return Err(CodedError::new(ErrorCode::ArchitectureWeakeningNotAllowed));
        }
        if preview.digest != digest {
            return Err(CodedError::new(ErrorCode::ArchitecturePreviewMismatch));
        }
        self.count_write(project)?;
        self.files
            .replace(project, &preview.file_version, &preview.text)?;
        Ok(preview)
    }

    /// Counts a write and refuses it if the project had too many in the window.
    fn count_write(&self, project: ProjectId) -> Result<(), CodedError> {
        let mut writes = self.writes.lock().unwrap_or_else(PoisonError::into_inner);
        let times = writes.entry(project).or_default();
        let now = Instant::now();
        while times
            .front()
            .is_some_and(|at| now.duration_since(*at) >= WRITE_WINDOW)
        {
            times.pop_front();
        }
        if times.len() >= MAX_WRITES_PER_WINDOW {
            return Err(CodedError::new(ErrorCode::ArchitectureTooManyWrites));
        }
        times.push_back(now);
        Ok(())
    }
}

#[cfg(test)]
mod tests;
