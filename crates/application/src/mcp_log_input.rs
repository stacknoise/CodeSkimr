//! What the page of the MCP log asks for (ADR 0131, ADR 0205): the filter and the sort of the list
//! as the caller names them, and the filter of the port they become.

use serde::Deserialize;

use crate::consts::{MCP_LOG_LIST_DEFAULT, MCP_LOG_LIST_MAX};
use crate::error::CodedError;
use crate::ports::{McpLogColumn, McpLogFilter, McpLogSort};
use codeskimr_codes::ErrorCode;

/// The sort of the list: a column and the direction.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct McpLogSortInput {
    /// `time`, `client`, `tool`, `project`, `symbol`, `duration`, `size`, `results` or `status`;
    /// another word is `API-101`.
    pub column: String,
    /// Largest value (or last text) first.
    #[serde(default)]
    pub descending: bool,
}

/// The input of `mcp_log.list`; every field narrows the list.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
pub struct McpLogListInput {
    /// Only this client, by its name: a client with any version matches.
    #[serde(default)]
    pub client: Option<String>,
    /// Only clients with this version.
    #[serde(default)]
    pub client_version: Option<String>,
    /// Only this tool.
    #[serde(default)]
    pub tool: Option<String>,
    /// Only this project.
    #[serde(default)]
    pub project: Option<u64>,
    /// Only calls that failed.
    #[serde(default)]
    pub errors_only: bool,
    /// Only calls at or after this time, in milliseconds since the Unix epoch.
    #[serde(default)]
    pub since_ms: Option<i64>,
    /// Only calls whose tool, symbol or parameters contain this text.
    #[serde(default)]
    pub search: Option<String>,
    /// How the list is sorted before it is cut; the newest call first if left out.
    #[serde(default)]
    pub sort: Option<McpLogSortInput>,
    /// At most this many calls; the default and the maximum are fixed.
    #[serde(default)]
    pub limit: Option<u32>,
}

impl McpLogListInput {
    /// The filter of the port.
    ///
    /// # Errors
    /// `API-101` for a sort column that is not known.
    pub fn filter(self) -> Result<McpLogFilter, CodedError> {
        let sort = self
            .sort
            .map(|sort| {
                McpLogColumn::from_label(&sort.column)
                    .map(|column| McpLogSort {
                        column,
                        descending: sort.descending,
                    })
                    .ok_or_else(|| CodedError::new(ErrorCode::RequestInvalid))
            })
            .transpose()?;
        Ok(McpLogFilter {
            client: self.client,
            client_version: self.client_version,
            tool: self.tool,
            project: self.project,
            errors_only: self.errors_only,
            since_ms: self.since_ms,
            search: self.search.filter(|text| !text.is_empty()),
            sort,
            limit: self
                .limit
                .unwrap_or(MCP_LOG_LIST_DEFAULT)
                .min(MCP_LOG_LIST_MAX),
        })
    }
}
