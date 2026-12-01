//! The command behind the window "Suggest layers" (ADR 0145): layers proposed from the measured
//! dependencies of the newest scan, as a table, as the `[[layers]]` text and with the
//! dependencies that would break the proposal. Nothing is stored.

use std::path::Path;
use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::config::{
    LayerLimit, PROJECT_CONFIG_FILE, with_layer_limits, with_layers,
};
use codeskimr_application::error::CodedError;
use codeskimr_application::layer_suggest::SuggestionOut;
use codeskimr_application::ports::{CodeIndex, ProjectRepository};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Permission, Principal, Project, ProjectId, ProjectSource};
use serde::{Deserialize, Serialize};

use super::consts::{LAYERS_SUGGEST, LAYERS_SUGGEST_DESCRIPTION, LAYERS_SUGGEST_TITLE};
use super::graph::{GraphPorts, newest};
use super::layers::update_project_file;
use crate::rules_check::project_files;

/// The input of `layers.suggest`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct SuggestInput {
    /// Id of the project.
    pub project: u64,
}

/// The answer of `layers.suggest`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SuggestOut {
    /// Id of the snapshot the proposal is based on, `None` before the first scan.
    pub snapshot: Option<u64>,
    /// Whether the proposal can be written into the project file: only a folder has one.
    pub editable: bool,
    /// The proposal.
    #[serde(flatten)]
    pub suggestion: SuggestionOut,
    /// The proposed layers as the text of the `[[layers]]` tables.
    pub toml: String,
}

/// Proposes layers from the dependencies of a project.
pub struct LayersSuggest {
    pub(super) ports: Arc<GraphPorts>,
}

impl Command for LayersSuggest {
    type Input = SuggestInput;
    type Output = SuggestOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(LAYERS_SUGGEST),
        title_key: LAYERS_SUGGEST_TITLE,
        description_key: LAYERS_SUGGEST_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    /// # Errors
    /// `PRJ-201` for an unknown project.
    fn execute(&self, request: Request<'_, Self>) -> Result<SuggestOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let ports = &self.ports;
        let Some((project, snapshot)) = newest(ports, request.input.project)? else {
            return Ok(SuggestOut::default());
        };
        let graph = ports.index.namespace_graph(snapshot.id)?;
        let max = usize::try_from(ports.look.suggest_max_layers).unwrap_or(usize::MAX);
        let suggestion = SuggestionOut::of(&graph, max);
        let toml = suggestion.toml().map_err(CodedError::caused_by)?;
        Ok(SuggestOut {
            snapshot: Some(snapshot.id.get()),
            editable: matches!(project.source, ProjectSource::Folder(_)),
            suggestion,
            toml,
        })
    }
}

/// What `codeskimr layers suggest` asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ConsoleSuggest {
    /// The most layers; the configured limit if `None`.
    pub max_layers: Option<u32>,
    /// Writes the proposal into the project file.
    pub write: bool,
    /// Writes over layers the file has already.
    pub confirmed: bool,
}

/// The answer of `codeskimr layers suggest`: the one of `layers.suggest` and what came of the
/// writing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct ConsoleSuggestOut {
    /// The proposal.
    #[serde(flatten)]
    pub suggestion: SuggestionOut,
    /// The proposed layers as the text of the `[[layers]]` tables.
    pub toml: String,
    /// Whether the project file has layers already.
    pub layers_exist: bool,
    /// Whether the proposal was written into the project file.
    pub written: bool,
}

/// Proposes layers for the newest scan of a project, and writes them into the project file if
/// asked to (right `manage`); layers the file has already are replaced only if `confirmed`.
///
/// # Errors
/// - `PRJ-201` for an unknown project, `MCP-203` before the first scan.
/// - `PRJ-101` for a Git project when writing; `CFG-102`, `CFG-104` as `layers.set`.
pub(crate) fn suggest_in_console<S>(
    store: &S,
    (principal, project, default_max): (&Principal, ProjectId, u32),
    ask: ConsoleSuggest,
) -> Result<ConsoleSuggestOut, CodedError>
where
    S: ProjectRepository + CodeIndex,
{
    access::require(principal, Permission::Read)?;
    let project = store.project(project)?;
    let snapshot = store
        .latest_snapshot(project.id)?
        .ok_or_else(|| CodedError::new(ErrorCode::ProjectNotScanned))?;
    let max = usize::try_from(ask.max_layers.unwrap_or(default_max)).unwrap_or(usize::MAX);
    let suggestion = SuggestionOut::of(&store.namespace_graph(snapshot.id)?, max);
    let toml = suggestion.toml().map_err(CodedError::caused_by)?;
    let files = project_files(&project.source)?;
    let layers_exist = !files
        .layers
        .as_deref()
        .unwrap_or(&project.layers)
        .is_empty();
    let written = ask.write && (!layers_exist || ask.confirmed) && !suggestion.layers.is_empty();
    if written {
        access::require(principal, Permission::Manage)?;
        write_suggestion(&project, &suggestion)?;
    }
    Ok(ConsoleSuggestOut {
        suggestion,
        toml,
        layers_exist,
        written,
    })
}

fn write_suggestion(project: &Project, suggestion: &SuggestionOut) -> Result<(), CodedError> {
    let ProjectSource::Folder(folder) = &project.source else {
        return Err(CodedError::new(ErrorCode::ProjectSourceInvalid));
    };
    let path = Path::new(folder.as_str()).join(PROJECT_CONFIG_FILE);
    let rules = suggestion.rules();
    update_project_file(&path, |text| {
        let text = with_layers(text, rules.clone()).map_err(CodedError::caused_by)?;
        let limits: Vec<LayerLimit> = rules
            .iter()
            .map(|rule| (rule.name.clone(), rule.may_use.clone()))
            .collect();
        Ok((
            with_layer_limits(&text, &limits).map_err(CodedError::caused_by)?,
            (),
        ))
    })
}
