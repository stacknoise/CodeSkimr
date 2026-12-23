//! The suggestion of layers as the doors give it (ADR 0145): the window of the UI and the
//! console command `codeskimr layers suggest` both read this answer, so they cannot drift apart.
//! The computation itself is `codeskimr_domain::suggest_layers`.

use codeskimr_domain::{LayerSuggestion, NamespaceGraph, SuggestedLayer, suggest_layers};
use serde::Serialize;

use crate::config::{ConfigError, LayerRule, with_exact_layers};
use crate::consts::EMPTY_PROJECT_FILE;

/// One proposed layer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LayerOut {
    /// The neutral name of the layer.
    pub name: String,
    /// Its namespaces, ordered by name.
    pub namespaces: Vec<String>,
    /// The lower layers it uses.
    pub may_use: Vec<String>,
    /// References that start in it and point to a higher layer.
    pub back_references: u32,
}

/// A dependency against the proposed layering.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BackOut {
    /// The depending namespace.
    pub from: String,
    /// The namespace it depends on.
    pub to: String,
    /// The layer of `from`.
    pub from_layer: String,
    /// The layer of `to`.
    pub to_layer: String,
    /// Number of references behind the edge.
    pub count: u32,
}

/// The suggestion for a project.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SuggestionOut {
    /// The layers, lowest first.
    pub layers: Vec<LayerOut>,
    /// The dependencies against the proposed layering, most references first.
    pub back_references: Vec<BackOut>,
    /// The references between namespaces that the proposal is based on.
    pub references: u32,
    /// The namespaces that no dependency touches.
    pub unplaced: Vec<String>,
    /// The namespaces that went into the layer of the namespace above them.
    pub followed_parent: Vec<String>,
}

fn layer_out(layer: SuggestedLayer) -> LayerOut {
    LayerOut {
        name: layer.name,
        namespaces: layer.namespaces,
        may_use: layer.may_use,
        back_references: layer.back_references,
    }
}

impl From<LayerSuggestion> for SuggestionOut {
    fn from(found: LayerSuggestion) -> Self {
        Self {
            layers: found.layers.into_iter().map(layer_out).collect(),
            back_references: found
                .back_references
                .into_iter()
                .map(|back| BackOut {
                    from: back.from,
                    to: back.to,
                    from_layer: back.from_layer,
                    to_layer: back.to_layer,
                    count: back.count,
                })
                .collect(),
            references: found.references,
            unplaced: found.unplaced,
            followed_parent: found.followed_parent,
        }
    }
}

impl SuggestionOut {
    /// The suggestion for the namespace graph of a project, at most `max_layers` layers.
    #[must_use]
    pub fn of(graph: &NamespaceGraph, max_layers: usize) -> Self {
        suggest_layers(graph, max_layers).into()
    }

    /// The layers as rules of the project file, each with its `may_use`.
    #[must_use]
    pub fn rules(&self) -> Vec<LayerRule> {
        self.layers
            .iter()
            .map(|layer| LayerRule {
                name: layer.name.clone(),
                namespaces: layer.namespaces.clone(),
                may_use: Some(layer.may_use.clone()),
                level: None,
            })
            .collect()
    }

    /// The `[[layers]]` tables of the suggestion as text, the way the project file gets them.
    ///
    /// # Errors
    /// `CFG-101` if the layers are not valid, which would be a bug of the suggestion.
    pub fn toml(&self) -> Result<String, ConfigError> {
        with_exact_layers(EMPTY_PROJECT_FILE, &self.rules())
    }
}
