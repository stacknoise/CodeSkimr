//! The commands that change the bridge rules of a folder project: `bridges.set` writes them into
//! the project file, `bridges.preview` shows what they would link first without writing anything
//! (ADR 0126).

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::bridge_report::{bridge_report, rules_report};
use codeskimr_application::config::{
    BridgeRule, Bridges, Config, ConfigLayer, LayerSource, with_bridges,
};
use codeskimr_application::error::CodedError;
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_domain::{Permission, ProjectId};
use serde::{Deserialize, Serialize};

use super::bridges::BridgesOut;
use super::consts::{
    BRIDGES_PREVIEW, BRIDGES_PREVIEW_DESCRIPTION, BRIDGES_PREVIEW_TITLE, BRIDGES_SET,
    BRIDGES_SET_DESCRIPTION, BRIDGES_SET_TITLE, MAX_RULES_PER_CALL,
};
use super::explorer::ExplorerPorts;
use super::layers::update_project_file;
use super::unused_keep::project_file;
use crate::project_file::{read_project_file, require_version};

/// The input of `bridges.set` and `bridges.preview`: the bridge rules the project file gets.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditInput {
    /// Id of the project.
    pub project: u64,
    /// The most links one rule may make; left out, the default applies.
    pub max_links: Option<u32>,
    /// The entries of `[[bridges.rule]]`.
    pub rules: Vec<BridgeRule>,
    /// The version of the file that `rules.show` or `project_file.open` answered; `bridges.set`
    /// refuses a file that changed since with `CFG-106`. Left out, the rules are written without
    /// that check.
    pub file_version: Option<String>,
}

/// The answer of `bridges.set`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct BridgesSaved {
    /// Number of bridge rules of the project file now.
    pub rules: usize,
}

/// The text of the project file `old` with the wanted bridge rules in it. At most
/// `MAX_RULES_PER_CALL` rules are judged or written in one call.
fn wanted_text(input: &EditInput, old: &str) -> Result<String, CodedError> {
    if input.rules.len() > MAX_RULES_PER_CALL {
        return Err(CodedError::new(
            codeskimr_codes::ErrorCode::ConfigInvalidValue,
        ));
    }
    with_bridges(old, input.max_links, &input.rules).map_err(CodedError::caused_by)
}

/// Refuses rules that a main project cannot hold: a side that names no sub project of it (ADR 0256).
fn check_main(ports: &ExplorerPorts, input: &EditInput) -> Result<(), CodedError> {
    let project = ports.projects.project(ProjectId::new(input.project))?;
    let wanted = Bridges {
        max_links: input.max_links.unwrap_or_default(),
        rule: input.rules.clone(),
    };
    ports.bridges.check_main_rules(&project, &wanted)
}

/// Writes the bridge rules of a folder project into its `.codeskimr.toml`.
pub struct BridgesSet {
    pub(super) ports: Arc<ExplorerPorts>,
}

impl Command for BridgesSet {
    type Input = EditInput;
    type Output = BridgesSaved;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(BRIDGES_SET),
        title_key: BRIDGES_SET_TITLE,
        description_key: BRIDGES_SET_DESCRIPTION,
        shortcut: None,
        read_only: false,
        permission: Permission::Manage,
    };

    /// # Errors
    /// - `PRJ-201` for an unknown project, `PRJ-101` for a Git project (it has no project file).
    /// - `CFG-101` if a rule is not valid, `CFG-102` if the file cannot be read or is not TOML.
    /// - `CFG-104` if the file cannot be written.
    /// - `CFG-106` if the file changed since it was read.
    /// - `CFG-114` if a side of a rule of a main project names no sub project of it.
    fn execute(&self, request: Request<'_, Self>) -> Result<BridgesSaved, CodedError> {
        access::require(request.principal, Permission::Manage)?;
        let input = &request.input;
        let path = project_file(&self.ports, input.project)?;
        check_main(&self.ports, input)?;
        let saved = BridgesSaved {
            rules: input.rules.len(),
        };
        update_project_file(&path, |old| {
            require_version(old, input.file_version.as_deref())?;
            Ok((wanted_text(input, old)?, saved))
        })
    }
}

/// Shows what wanted bridge rules would link in the newest scan without writing them.
pub struct BridgesPreview {
    pub(super) ports: Arc<ExplorerPorts>,
}

/// The rules the project file would have with the wanted ones in it.
fn wanted_bridges(input: &EditInput, old: &str) -> Result<Bridges, CodedError> {
    let text = wanted_text(input, old)?;
    let layer = ConfigLayer::parse(LayerSource::Project, &text).map_err(CodedError::caused_by)?;
    Ok(Config::resolve(&[layer])
        .map_err(CodedError::caused_by)?
        .bridges)
}

impl Command for BridgesPreview {
    type Input = EditInput;
    type Output = BridgesOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(BRIDGES_PREVIEW),
        title_key: BRIDGES_PREVIEW_TITLE,
        description_key: BRIDGES_PREVIEW_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    /// # Errors
    /// - `PRJ-201` for an unknown project, `PRJ-101` for a Git project.
    /// - `CFG-101` if a rule is not valid, `CFG-102` if the file cannot be read or is not TOML.
    fn execute(&self, request: Request<'_, Self>) -> Result<BridgesOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let input = &request.input;
        let path = project_file(&self.ports, input.project)?;
        let (_, snapshot) = self.ports.project_and_newest(input.project)?;
        check_main(&self.ports, input)?;
        let wanted = wanted_bridges(input, &read_project_file(&path)?)?;
        let Some(snapshot) = snapshot else {
            return Ok(BridgesOut {
                scanned: false,
                file_version: String::new(),
                report: rules_report(&wanted),
            });
        };
        let view = self.ports.bridges.judged(&wanted, snapshot.id)?;
        Ok(BridgesOut {
            scanned: true,
            file_version: String::new(),
            report: bridge_report(&view, self.ports.index.as_ref(), snapshot.id)?,
        })
    }
}
