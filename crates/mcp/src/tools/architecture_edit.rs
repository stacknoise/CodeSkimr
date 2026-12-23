//! `edit_architecture` (ADR 0188): an agent changes the layers and architecture rules of a project.
//!
//! The call is a preview unless it says `apply` and brings the digest of that preview. The
//! setting of the project decides whether it may happen at all. `CodeSkimr` writes the file in the
//! project folder and does nothing else with Git: the agent commits.

use codeskimr_application::access;
use codeskimr_application::architecture_edit::{ArchitectureEdit, Change, Preview, State};
use codeskimr_application::config::{CycleRule, ForbidRule, LayerRule, PublicApiRule, Rules};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::Principal;
use serde::Serialize;
use serde_json::Value;

use super::{Tools, to_json};
use crate::args::{EditArchitectureArgs, LayerArg, RulesEditArg};
use crate::consts::{
    ARCHITECTURE_NOTE_APPLIED, ARCHITECTURE_NOTE_PREVIEW, EDIT_ARCHITECTURE_PERMISSION,
};
use crate::error::McpError;

#[derive(Serialize)]
struct LayerOut {
    name: String,
    namespaces: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    may_use: Option<Vec<String>>,
}

#[derive(Serialize)]
struct ForbidOut {
    from: String,
    to: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
}

#[derive(Serialize)]
struct PublicApiOut {
    module: String,
    internal: Vec<String>,
}

/// The layers and rules of the file, in the shape the tool takes them.
#[derive(Serialize)]
struct StateOut {
    layers: Vec<LayerOut>,
    cycles: bool,
    forbid: Vec<ForbidOut>,
    public_api: Vec<PublicApiOut>,
}

impl StateOut {
    fn of(state: &State) -> Self {
        Self {
            layers: state
                .layers
                .iter()
                .map(|layer| LayerOut {
                    name: layer.name.clone(),
                    namespaces: layer.namespaces.clone(),
                    may_use: layer.may_use.clone(),
                })
                .collect(),
            cycles: state.rules.cycles == CycleRule::Deny,
            forbid: state
                .rules
                .forbid
                .iter()
                .map(|rule| ForbidOut {
                    from: rule.from.clone(),
                    to: rule.to.clone(),
                    reason: rule.reason.clone(),
                })
                .collect(),
            public_api: state
                .rules
                .public_api
                .iter()
                .map(|rule| PublicApiOut {
                    module: rule.module.clone(),
                    internal: rule.internal.clone(),
                })
                .collect(),
        }
    }
}

#[derive(Serialize)]
struct Answer<'a> {
    project: u64,
    /// The setting of the project: `strengthen` or `full`.
    mode: &'static str,
    /// Whether the file was written.
    applied: bool,
    /// Whether any change loosens the architecture.
    weakens: bool,
    /// How many entries changed; the log of the calls shows it as the count of the answer.
    total: usize,
    changes: &'a [Change],
    /// The lines of the file that differ; the file text is data.
    #[serde(skip_serializing_if = "Option::is_none")]
    diff: Option<&'a str>,
    /// Bind `apply` to this preview.
    digest: &'a str,
    current: StateOut,
    wanted: StateOut,
    note: &'static str,
}

fn layer_rule(layer: &LayerArg) -> LayerRule {
    LayerRule {
        name: layer.name.clone(),
        namespaces: layer.namespaces.clone(),
        may_use: layer.may_use.clone(),
        level: None,
    }
}

fn rules_of(arg: &RulesEditArg) -> Rules {
    Rules {
        cycles: if arg.cycles {
            CycleRule::Deny
        } else {
            CycleRule::Off
        },
        forbid: arg
            .forbid
            .iter()
            .map(|rule| ForbidRule {
                from: rule.from.clone(),
                to: rule.to.clone(),
                reason: rule.reason.clone(),
            })
            .collect(),
        public_api: arg
            .public_api
            .iter()
            .map(|rule| PublicApiRule {
                module: rule.module.clone(),
                internal: rule.internal.clone(),
            })
            .collect(),
    }
}

fn edit_of(args: &EditArchitectureArgs) -> ArchitectureEdit {
    ArchitectureEdit {
        layers: args
            .layers
            .as_ref()
            .map(|layers| layers.iter().map(layer_rule).collect()),
        rules: args.rules.as_ref().map(rules_of),
    }
}

fn answer(project: u64, preview: &Preview, applied: bool) -> Result<Value, McpError> {
    to_json(&Answer {
        project,
        mode: preview.mode.label(),
        applied,
        weakens: preview.weakens(),
        total: preview.changes.len(),
        changes: &preview.changes,
        diff: preview.diff.as_deref(),
        digest: &preview.digest,
        current: StateOut::of(&preview.current),
        wanted: StateOut::of(&preview.wanted),
        note: if applied {
            ARCHITECTURE_NOTE_APPLIED
        } else {
            ARCHITECTURE_NOTE_PREVIEW
        },
    })
}

impl Tools {
    /// Shows or writes a change of the layers and rules of a project.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not annotate, `MCP-201` if the project is not registered,
    /// and the codes of the edit: `CFG-110` (the setting is `off`), `CFG-111`, `CFG-112`, `CFG-113`,
    /// `CFG-101`, `CFG-102`, `CFG-104`, `CFG-106` and `PRJ-101` for a Git project.
    pub fn edit_architecture(
        &self,
        principal: &Principal,
        args: &EditArchitectureArgs,
    ) -> Result<Value, McpError> {
        access::require(principal, EDIT_ARCHITECTURE_PERMISSION)?;
        let project = self.project(args.project)?;
        let edit = edit_of(args);
        if !args.apply.unwrap_or(false) {
            let preview = self.architecture_edits().preview(project.id, &edit)?;
            return answer(project.id.get(), &preview, false);
        }
        let digest = args.digest.as_deref().ok_or_else(|| {
            McpError::from(codeskimr_application::error::CodedError::new(
                ErrorCode::ArchitecturePreviewMismatch,
            ))
        })?;
        let preview = self.architecture_edits().apply(project.id, &edit, digest)?;
        answer(project.id.get(), &preview, true)
    }
}
