//! `find_syntax_errors`.

use codeskimr_application::access;
use codeskimr_domain::Principal;
use serde::Serialize;
use serde_json::Value;

use super::{SnapshotInfo, Tools, to_json, truncation_notice};
use crate::args::SyntaxErrorsArgs;
use crate::consts::READ_TOOL_PERMISSION;
use crate::error::{CodeReport, McpError};

#[derive(Serialize)]
struct FirstSymbol {
    qualified_name: String,
    kind: String,
}

#[derive(Serialize)]
struct File {
    path: String,
    language: String,
    loc: u32,
    /// The first symbol the file declares that is not a namespace or module; `None` if the parser
    /// found none.
    symbol: Option<FirstSymbol>,
}

#[derive(Serialize)]
struct Answer {
    snapshot: SnapshotInfo,
    total: usize,
    files: Vec<File>,
    notice: Option<CodeReport>,
}

impl Tools {
    /// Lists the files of the newest scan that the parser read with syntax errors (`PRS-103`), so
    /// that an agent knows where symbols and usages may be missing and does not take "no usage" for
    /// the truth there.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not read, `MCP-201` and `MCP-203` for the project, or the
    /// code of a failing port.
    pub fn find_syntax_errors(
        &self,
        principal: &Principal,
        args: &SyntaxErrorsArgs,
    ) -> Result<Value, McpError> {
        access::require(principal, READ_TOOL_PERMISSION)?;
        let scope = self.scope(args.project)?;
        let limit = self.apply_limit(args.limit);
        let found = self.catalog().syntax_error_files(scope.project.id)?;
        let max = usize::try_from(limit.value).unwrap_or(usize::MAX);
        let cut = found.len() > max;
        to_json(&Answer {
            snapshot: scope.info,
            total: found.len(),
            files: found
                .iter()
                .take(max)
                .map(|file| File {
                    path: file.path.as_str().to_owned(),
                    language: file.language.as_str().to_owned(),
                    loc: file.loc,
                    symbol: file.symbol.as_ref().map(|symbol| FirstSymbol {
                        qualified_name: symbol.name.clone(),
                        kind: symbol.kind.clone(),
                    }),
                })
                .collect(),
            notice: cut.then(|| truncation_notice(limit.value, Some(found.len()))),
        })
    }
}
