//! `list_snapshots`: the snapshots of a project that are kept, with the ids that `impact_of_diff`
//! takes as `base` and `target` (ADR 0155). It only reads and needs `read`.

use codeskimr_application::access;
use codeskimr_application::compare::snapshot_list;
use codeskimr_domain::Principal;
use serde_json::Value;

use super::{Tools, to_json};
use crate::args::ProjectArgs;
use crate::consts::READ_TOOL_PERMISSION;
use crate::error::McpError;

impl Tools {
    /// The kept snapshots of a project, newest first: per snapshot the scan that wrote it, the
    /// time, the commit, the number of files and symbols, the scans that confirmed it, the time
    /// per step of saving and its languages. The same answer as `snapshots.list`.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not read, `MCP-201` and `MCP-203` for the project, or the
    /// code of a failing port.
    pub fn list_snapshots(
        &self,
        principal: &Principal,
        args: &ProjectArgs,
    ) -> Result<Value, McpError> {
        access::require(principal, READ_TOOL_PERMISSION)?;
        let project = self.project(args.project)?;
        to_json(&snapshot_list(self.index(), project.id)?)
    }
}
