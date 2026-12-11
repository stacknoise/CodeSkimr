//! `get_drift`: how layer violations, module cycles and coupling develop from scan to scan
//! (ADR 0219). It only reads and needs `read`.

use codeskimr_application::access;
use codeskimr_application::drift::{DriftRequest, Grouping, drift_report};
use codeskimr_domain::Principal;
use serde_json::Value;

use super::{Tools, to_json};
use crate::args::{DriftArgs, DriftGroup};
use crate::consts::READ_TOOL_PERMISSION;
use crate::error::McpError;

impl From<DriftGroup> for Grouping {
    fn from(group: DriftGroup) -> Self {
        match group {
            DriftGroup::Scan => Self::Scan,
            DriftGroup::Day => Self::Day,
            DriftGroup::Week => Self::Week,
        }
    }
}

impl Tools {
    /// The series of the figures, the markers for a new program version and for changed rules,
    /// and the table now / 30 days ago / 6 months ago. The same answer as `stats.drift`.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not read, `MCP-201` for the project, or the code of a
    /// failing port.
    pub fn get_drift(&self, principal: &Principal, args: &DriftArgs) -> Result<Value, McpError> {
        access::require(principal, READ_TOOL_PERMISSION)?;
        let project = self.project(args.project)?;
        let request = DriftRequest {
            window_days: args.window_days,
            grouping: args.group.map(Grouping::from).unwrap_or_default(),
            now: self.clock.now().0,
        };
        to_json(&drift_report(self.drift.as_ref(), project.id, &request)?)
    }
}
