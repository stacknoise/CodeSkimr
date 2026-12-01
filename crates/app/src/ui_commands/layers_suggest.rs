//! The command behind the window "Suggest layers" (ADR 0145): layers proposed from the measured
//! dependencies of the newest scan, as a table, as the `[[layers]]` text and with the
//! dependencies that would break the proposal. Nothing is stored.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::layer_suggest::SuggestionOut;
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_domain::{Permission, ProjectSource};
use serde::{Deserialize, Serialize};

use super::consts::{LAYERS_SUGGEST, LAYERS_SUGGEST_DESCRIPTION, LAYERS_SUGGEST_TITLE};
use super::graph::{GraphPorts, newest};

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
