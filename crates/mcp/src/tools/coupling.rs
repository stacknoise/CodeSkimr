//! `find_change_coupling` (ADR 0220).

use codeskimr_application::access;
use codeskimr_application::change_coupling::{CoupledPair, CouplingAsk, coupling_of};
use codeskimr_domain::Principal;
use serde::Serialize;
use serde_json::Value;

use super::{SnapshotInfo, Tools, to_json, truncation_notice};
use crate::args::CouplingArgs;
use crate::consts::READ_TOOL_PERMISSION;
use crate::error::{CodeReport, McpError};

#[derive(Serialize)]
struct Answer {
    snapshot: SnapshotInfo,
    /// Scans that were counted, and scans skipped as mass edits or made after an update.
    scans: u32,
    skipped: u32,
    /// Pairs that reach the minimum, before the filter for hidden pairs and the limit.
    total: u32,
    /// Of them the pairs without a dependency in the code.
    hidden: u32,
    pairs: Vec<CoupledPair>,
    notice: Option<CodeReport>,
}

impl Tools {
    /// Lists pairs of files that had other content in the same scans, most coupled first, each
    /// with the shared scans, the coupling in percent and whether the code has a dependency
    /// between them. The scans are the unit, not Git commits: one scan can bundle several
    /// commits, so the answer is a hint and no proof.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not read, `MCP-201` and `MCP-203` for the project, or the
    /// code of a failing port.
    pub fn find_change_coupling(
        &self,
        principal: &Principal,
        args: &CouplingArgs,
    ) -> Result<Value, McpError> {
        access::require(principal, READ_TOOL_PERMISSION)?;
        let scope = self.scope(args.project)?;
        let limit = self.apply_limit(args.limit);
        let ask = CouplingAsk {
            window: args.window,
            min_shared: args.min_shared,
            only_hidden: args.only_hidden.unwrap_or_default(),
            limit: Some(limit.value),
            ..CouplingAsk::default()
        };
        let report = coupling_of(
            (
                self.history.as_ref(),
                self.index.as_ref(),
                self.places.as_ref(),
            ),
            scope.project.id,
            &ask,
        )?;
        let shown = if ask.only_hidden {
            report.hidden
        } else {
            report.total
        };
        to_json(&Answer {
            snapshot: scope.info.clone(),
            scans: report.scans,
            skipped: report.skipped,
            total: report.total,
            hidden: report.hidden,
            notice: (shown > limit.value)
                .then(|| truncation_notice(limit.value, usize::try_from(shown).ok())),
            pairs: report.pairs,
        })
    }
}
