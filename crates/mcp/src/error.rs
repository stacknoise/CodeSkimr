//! Errors of the MCP tools and how they reach the caller (blueprint 11.5).

use std::collections::BTreeMap;
use std::fmt;

use codeskimr_application::error::CodedError;
use codeskimr_codes::{Coded, ErrorCode, ErrorDetail};
use serde::Serialize;

use crate::consts::{
    CANDIDATE_SEPARATOR, ID_SEPARATOR, NOT_INDEXED_ENDINGS, PARAM_CANDIDATES, PARAM_DETAIL,
    PARAM_NOT_INDEXED, PARAM_PROJECT, PARAM_REASON, PARAM_SETTING, PARAM_SYMBOL,
};

/// Why a tool call failed. Each variant has exactly one registered code.
#[derive(Debug)]
pub enum McpError {
    /// An argument is missing or has a wrong value (`MCP-101`); the text says which.
    ArgumentsInvalid(String),
    /// An argument breaks a rule that the caller can read (`MCP-101`): `reason` names the rule and
    /// `setting` the configuration key that holds its value.
    ArgumentBreaksRule {
        /// The argument.
        detail: &'static str,
        /// The rule, a fixed word such as `too_large`.
        reason: &'static str,
        /// The configuration key that sets the limit of the rule.
        setting: &'static str,
    },
    /// The project is not registered (`MCP-201`).
    ProjectNotRegistered(u64),
    /// The symbol does not exist in the newest snapshot (`MCP-202`). A short name that fits
    /// several symbols lists their qualified names as `candidates`.
    SymbolNotFound {
        /// The text the caller sent.
        symbol: String,
        /// The qualified names that the text could mean; empty if nothing fits.
        candidates: Vec<String>,
    },
    /// The project has no snapshot yet (`MCP-203`).
    ProjectNotScanned(u64),
    /// MCP is switched off in the settings (`MCP-204`, ADR 0131).
    SwitchedOff,
    /// A port failed; its own code is kept.
    Port(CodedError),
}

impl From<CodedError> for McpError {
    fn from(error: CodedError) -> Self {
        Self::Port(error)
    }
}

impl Coded for McpError {
    fn code(&self) -> ErrorCode {
        match self {
            Self::ArgumentsInvalid(_) | Self::ArgumentBreaksRule { .. } => {
                ErrorCode::ToolArgumentsInvalid
            }
            Self::ProjectNotRegistered(_) => ErrorCode::ProjectNotRegistered,
            Self::SymbolNotFound { .. } => ErrorCode::SymbolNotFound,
            Self::ProjectNotScanned(_) => ErrorCode::ProjectNotScanned,
            Self::SwitchedOff => ErrorCode::McpSwitchedOff,
            Self::Port(error) => error.code(),
        }
    }
}

impl fmt::Display for McpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code().id())?;
        f.write_str(ID_SEPARATOR)?;
        f.write_str(self.code().description())
    }
}

impl std::error::Error for McpError {}

/// A code with its English description and parameters: the shape of a tool error and of a notice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CodeReport {
    /// Registered code such as `MCP-202`.
    pub code: &'static str,
    /// English developer description of the code.
    pub description: &'static str,
    /// Values that explain this occurrence.
    pub params: BTreeMap<&'static str, String>,
}

impl CodeReport {
    /// A report of `code` with the given parameters.
    #[must_use]
    pub fn new<const N: usize>(code: ErrorCode, params: [(&'static str, String); N]) -> Self {
        Self {
            code: code.id(),
            description: code.description(),
            params: BTreeMap::from(params),
        }
    }
}

impl CodeReport {
    /// The report with one more parameter.
    #[must_use]
    pub fn with_param(mut self, name: &'static str, value: String) -> Self {
        self.params.insert(name, value);
        self
    }

    /// The report with the details of an error (ADR 0296) as parameters. A detail never
    /// replaces a parameter that is set already.
    #[must_use]
    pub fn with_details(mut self, details: Vec<ErrorDetail>) -> Self {
        for detail in details {
            self.params.entry(detail.name).or_insert(detail.value);
        }
        self
    }
}

impl McpError {
    /// The report sent to the caller.
    #[must_use]
    pub fn report(&self) -> CodeReport {
        let code = self.code();
        match self {
            Self::ArgumentsInvalid(detail) => {
                CodeReport::new(code, [(PARAM_DETAIL, detail.clone())])
            }
            Self::ArgumentBreaksRule {
                detail,
                reason,
                setting,
            } => CodeReport::new(
                code,
                [
                    (PARAM_DETAIL, (*detail).to_owned()),
                    (PARAM_REASON, (*reason).to_owned()),
                    (PARAM_SETTING, (*setting).to_owned()),
                ],
            ),
            Self::ProjectNotRegistered(project) | Self::ProjectNotScanned(project) => {
                CodeReport::new(code, [(PARAM_PROJECT, project.to_string())])
            }
            Self::SymbolNotFound { symbol, candidates } => {
                let mut report = CodeReport::new(code, [(PARAM_SYMBOL, symbol.clone())]);
                if !candidates.is_empty() {
                    report =
                        report.with_param(PARAM_CANDIDATES, candidates.join(CANDIDATE_SEPARATOR));
                }
                match not_indexed_ending(symbol) {
                    Some(ending) => report.with_param(PARAM_NOT_INDEXED, ending.to_owned()),
                    None => report,
                }
            }
            Self::SwitchedOff => CodeReport::new(code, []),
            Self::Port(error) => CodeReport::new(code, []).with_details(error.details()),
        }
    }
}

/// The ending of the style sheet that `symbol` is named like, if it is one: such files are not
/// indexed, so no symbol can have that name.
fn not_indexed_ending(symbol: &str) -> Option<&'static str> {
    let lower = symbol.to_lowercase();
    NOT_INDEXED_ENDINGS
        .into_iter()
        .find(|ending| lower.ends_with(ending))
        .map(|ending| ending.trim_start_matches('.'))
}
