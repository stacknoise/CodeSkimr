//! The commands "does this exist already?" (issue #892): `search.constants` finds constants and
//! keys by name, `search.similar` finds functions that resemble a function or a piece of code.
//! Both ask the MCP tools `find_constants` and `find_similar_code`, so the UI, the console and an
//! agent get the same answer (ADR 0092, ADR 0099).

use std::sync::{Arc, OnceLock};

use codeskimr_application::access;
use codeskimr_application::config::Config;
use codeskimr_application::error::CodedError;
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_domain::Permission;
use codeskimr_mcp::{ConstantsArgs, SimilarArgs, Tools};
use codeskimr_storage::SqliteStore;
use serde::Deserialize;
use serde_json::Value;

use super::consts::{
    LOOKUP_CONSTANTS, LOOKUP_CONSTANTS_DESCRIPTION, LOOKUP_CONSTANTS_TITLE, LOOKUP_SIMILAR,
    LOOKUP_SIMILAR_DESCRIPTION, LOOKUP_SIMILAR_TITLE,
};
use crate::locations::Locations;
use crate::mcp::lookup_tools;
use crate::wiring::Secrets;

/// The tools of the two commands, built when a question is asked first: loading the language packs
/// for them is not worth the time before anybody asks.
pub struct LookupTools {
    store: Arc<SqliteStore>,
    config: Config,
    locations: Locations,
    secrets: Arc<Secrets>,
    tools: OnceLock<Arc<Tools>>,
}

impl LookupTools {
    /// Tools that are built over `store` on first use.
    pub fn new(
        store: &Arc<SqliteStore>,
        config: &Config,
        (locations, secrets): (&Locations, &Arc<Secrets>),
    ) -> Arc<Self> {
        Arc::new(Self {
            store: Arc::clone(store),
            config: config.clone(),
            locations: locations.clone(),
            secrets: Arc::clone(secrets),
            tools: OnceLock::new(),
        })
    }

    fn get(&self) -> Result<Arc<Tools>, CodedError> {
        if let Some(tools) = self.tools.get() {
            return Ok(Arc::clone(tools));
        }
        let built = lookup_tools(
            Arc::clone(&self.store),
            &self.config,
            (&self.locations, &self.secrets),
        )?;
        let tools = Arc::new(built);
        // A second caller that built them at the same moment keeps the first one's.
        let _ = self.tools.set(Arc::clone(&tools));
        Ok(tools)
    }
}

/// The input of `search.constants`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConstantsInput {
    /// Id of the project.
    pub project: u64,
    /// Part of the constant name; the characters must appear in this order.
    pub query: String,
    /// Number of results; the configured default if left out.
    pub limit: Option<u32>,
}

/// The input of `search.similar`: a stored function or a piece of code, never both.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SimilarInput {
    /// Id of the project.
    pub project: u64,
    /// Id or qualified name of a function.
    pub symbol: Option<String>,
    /// Code to compare with the project.
    pub snippet: Option<String>,
    /// Id of the language pack the snippet is written in.
    pub language: Option<String>,
    /// Smallest similarity in percent.
    pub min_similarity_percent: Option<u32>,
    /// Number of results; the configured default if left out.
    pub limit: Option<u32>,
}

/// Finds constants and keys by name.
pub struct SearchConstants {
    pub(super) tools: Arc<LookupTools>,
}

impl Command for SearchConstants {
    type Input = ConstantsInput;
    type Output = Value;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(LOOKUP_CONSTANTS),
        title_key: LOOKUP_CONSTANTS_TITLE,
        description_key: LOOKUP_CONSTANTS_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<Value, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let input = request.input;
        let args = ConstantsArgs {
            query: input.query,
            project: Some(input.project),
            limit: input.limit,
        };
        self.tools
            .get()?
            .find_constants(request.principal, &args)
            .map_err(CodedError::caused_by)
    }
}

/// Finds functions that resemble a function or a piece of code.
pub struct SearchSimilar {
    pub(super) tools: Arc<LookupTools>,
}

impl Command for SearchSimilar {
    type Input = SimilarInput;
    type Output = Value;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(LOOKUP_SIMILAR),
        title_key: LOOKUP_SIMILAR_TITLE,
        description_key: LOOKUP_SIMILAR_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<Value, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let input = request.input;
        let args = SimilarArgs {
            symbol: input.symbol,
            snippet: input.snippet,
            language: input.language,
            min_similarity_percent: input.min_similarity_percent,
            project: Some(input.project),
            limit: input.limit,
        };
        self.tools
            .get()?
            .find_similar_code(request.principal, &args)
            .map_err(CodedError::caused_by)
    }
}
