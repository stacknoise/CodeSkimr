//! `find_change_coupling` (ADR 0220).

use codeskimr_application::change_coupling::{CoupledPair, CouplingAsk, LIMIT_MAX, coupling_of};
use codeskimr_domain::Principal;
use serde::Serialize;
use serde_json::Value;

use super::{PageWindow, SnapshotInfo, Tools, to_json};
use crate::args::CouplingArgs;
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
    /// The `offset` of the next page of `pairs`; nothing if the last pair is listed. Only the
    /// strongest pairs up to the most the check reads can be paged.
    next_offset: Option<usize>,
    pairs: Vec<CoupledPair>,
    notice: Option<CodeReport>,
}

/// The question of the call: the page is read from the start, up to its end and one more.
fn ask_of(args: &CouplingArgs, window: PageWindow) -> CouplingAsk {
    CouplingAsk {
        window: args.window,
        min_shared: args.min_shared,
        only_hidden: args.only_hidden.unwrap_or_default(),
        limit: Some(window.fetch_limit()),
        ..CouplingAsk::default()
    }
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
        let (scope, window) = self.paged(*principal, (args.offset, args.limit), |tools| {
            tools.scope(args.project)
        })?;
        let ask = ask_of(args, window);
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
        let readable = usize::try_from(shown.min(LIMIT_MAX)).unwrap_or(usize::MAX);
        let next_offset = window.next_offset(readable);
        let (pairs, _) = window.page_of(report.pairs);
        to_json(&Answer {
            snapshot: scope.info.clone(),
            scans: report.scans,
            skipped: report.skipped,
            total: report.total,
            hidden: report.hidden,
            next_offset,
            notice: window.notice(next_offset, usize::try_from(shown).ok()),
            pairs,
        })
    }
}
