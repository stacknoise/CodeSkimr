//! The command `bridges.suggest`: drafts of bridge rules from the `OpenAPI` files of a folder
//! project (ADR 0126, point 5). It only reads; a draft becomes a rule when the user writes it with
//! `bridges.set`, after choosing the language of both sides.

use std::path::Path;
use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::config::BridgeRule;
use codeskimr_application::error::CodedError;
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_domain::{Permission, ProjectId};
use serde::{Deserialize, Serialize};

use super::consts::{
    BRIDGES_SUGGEST, BRIDGES_SUGGEST_DESCRIPTION, BRIDGES_SUGGEST_TITLE, MAX_RULES_PER_CALL,
};
use super::explorer::ExplorerPorts;
use super::unused_keep::project_file;
use crate::bridge_proto::drafts_from_proto;
use crate::bridge_routes::{drafts_from_code, is_source_file};
use crate::bridge_suggest::{FileDrafts, code_files, drafts_from_openapi, interface_files};
use crate::bridge_yaml::drafts_from_yaml;
use crate::consts::{SUGGEST_PROTO_END, SUGGEST_YAML_ENDS};

/// The drafts of the interface file `path` with the text `text`, by the ending of its name.
fn drafts_from_file(path: &str, text: &str) -> Option<FileDrafts> {
    let lower = path.to_lowercase();
    if lower.ends_with(SUGGEST_PROTO_END) {
        Some(drafts_from_proto(text))
    } else if SUGGEST_YAML_ENDS.iter().any(|end| lower.ends_with(end)) {
        drafts_from_yaml(text)
    } else {
        drafts_from_openapi(text)
    }
}

/// The input of `bridges.suggest`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SuggestInput {
    /// Id of the project.
    pub project: u64,
}

/// An `OpenAPI` file that was read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SuggestedFile {
    /// Relative path of the file, with `/`.
    pub path: String,
    /// How many drafts the file gave.
    pub operations: usize,
    /// How many operations were left out because they have no `operationId`.
    pub skipped: usize,
}

/// A draft of a rule and the file it comes from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SuggestedRule {
    /// Relative path of the `OpenAPI` file.
    pub source: String,
    /// The draft; neither side names a language yet.
    #[serde(flatten)]
    pub rule: BridgeRule,
}

/// The answer of `bridges.suggest`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SuggestOut {
    /// The `OpenAPI` files that were found.
    pub files: Vec<SuggestedFile>,
    /// The drafts whose name no rule of the project has yet.
    pub suggestions: Vec<SuggestedRule>,
    /// How many drafts were left out because the project has a rule of that name already.
    pub already: usize,
    /// Whether more drafts than one call takes were found; the rest is not listed.
    pub truncated: bool,
    /// Whether the search for files stopped at one of its limits, so more files may exist.
    pub search_cut: bool,
}

/// Adds the drafts of the file `path` to `out`, leaving out the names in `known`.
fn take(out: &mut SuggestOut, known: &[BridgeRule], path: &str, read: FileDrafts) {
    if read.drafts.is_empty() && read.skipped == 0 {
        return;
    }
    out.files.push(SuggestedFile {
        path: path.to_owned(),
        operations: read.drafts.len(),
        skipped: read.skipped,
    });
    for rule in read.drafts {
        if known.iter().any(|have| have.name == rule.name)
            || out
                .suggestions
                .iter()
                .any(|have| have.rule.name == rule.name)
        {
            out.already += 1;
        } else if out.suggestions.len() >= MAX_RULES_PER_CALL {
            out.truncated = true;
        } else {
            out.suggestions.push(SuggestedRule {
                source: path.to_owned(),
                rule,
            });
        }
    }
}

/// The suggestions for the folder `root`, leaving out the names in `known` and not entering the
/// folders in `excluded` when it looks for source files.
pub(crate) fn suggestions(root: &Path, known: &[BridgeRule], excluded: &[String]) -> SuggestOut {
    let mut out = SuggestOut {
        files: Vec::new(),
        suggestions: Vec::new(),
        already: 0,
        truncated: false,
        search_cut: false,
    };
    let found = interface_files(root);
    out.search_cut = found.cut;
    for file in found.files {
        if let Some(read) = drafts_from_file(&file.path, &file.text) {
            take(&mut out, known, &file.path, read);
        }
    }
    let code = code_files(root, excluded, is_source_file);
    out.search_cut |= code.cut;
    for file in code.files {
        take(
            &mut out,
            known,
            &file.path,
            drafts_from_code(&file.path, &file.text),
        );
    }
    out
}

/// Suggests bridge rules from the `OpenAPI` files of a project.
pub struct BridgesSuggest {
    pub(super) ports: Arc<ExplorerPorts>,
}

impl Command for BridgesSuggest {
    type Input = SuggestInput;
    type Output = SuggestOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(BRIDGES_SUGGEST),
        title_key: BRIDGES_SUGGEST_TITLE,
        description_key: BRIDGES_SUGGEST_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project, `PRJ-101` for a Git
    /// project, `CFG-101` / `CFG-102` if the project file cannot be read.
    fn execute(&self, request: Request<'_, Self>) -> Result<SuggestOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let path = project_file(&self.ports, request.input.project)?;
        let found = self
            .ports
            .projects
            .project(ProjectId::new(request.input.project))?;
        let known = self.ports.bridges.rules(&found)?.rule;
        let root = path.parent().map(Path::to_path_buf).unwrap_or_default();
        Ok(suggestions(&root, &known, &self.ports.excluded_folders))
    }
}
