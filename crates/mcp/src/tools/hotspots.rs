//! `get_hotspots` (ADR 0194): the files that change often and are complex.

use codeskimr_application::access;
use codeskimr_application::hotspot_rank::{MIN_SCANS, Ranked, change_limit, rank, window_of};
use codeskimr_domain::Principal;
use serde::Serialize;
use serde_json::Value;

use super::{Scope, SnapshotInfo, Tools, to_json, truncation_notice};
use crate::args::HotspotsArgs;
use crate::consts::READ_TOOL_PERMISSION;
use crate::error::{CodeReport, McpError};

#[derive(Serialize)]
struct File {
    /// Position by changes times complexity, 1 for the file that heads the list.
    rank: u32,
    path: String,
    /// In how many scans of the window the file had other content than before.
    changes: u32,
    /// The highest cyclomatic complexity of its callables now.
    complexity: u32,
    /// The same at the start of the window; absent if the file is younger than the window.
    complexity_before: Option<u32>,
    /// `worse`, `better` or `same` against the start of the window; absent without one.
    trend: Option<&'static str>,
    loc: u32,
}

fn file(ranked: Ranked) -> File {
    File {
        rank: ranked.rank,
        path: ranked.file.path,
        changes: ranked.file.changes,
        complexity: ranked.file.complexity,
        complexity_before: ranked.file.complexity_before,
        trend: ranked
            .trend
            .map(codeskimr_application::hotspot_rank::Trend::label),
        loc: ranked.file.loc,
    }
}

#[derive(Serialize)]
struct Answer {
    snapshot: SnapshotInfo,
    /// Scans of the window that have a history.
    scans: u32,
    /// Whether there are enough scans for a safe judgement.
    enough: bool,
    min_scans: u32,
    /// The number of changes from which a file counts as often changed in these scans.
    change_limit: u32,
    /// Files with a history, also those beyond the limit.
    total: u32,
    files: Vec<File>,
    notice: Option<CodeReport>,
}

impl Tools {
    /// Ranks the files of the newest snapshot by how often they changed in the last scans times
    /// their complexity, each with its trend. A change is a scan in which the file had other
    /// content than in the scan before; Git is not read.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not read, `MCP-201` and `MCP-203` for the project, or the
    /// code of a failing port.
    pub fn get_hotspots(
        &self,
        principal: &Principal,
        args: &HotspotsArgs,
    ) -> Result<Value, McpError> {
        access::require(principal, READ_TOOL_PERMISSION)?;
        let scope = self.scope(args.project)?;
        to_json(&self.hotspot_answer(&scope, args)?)
    }

    /// The ranked files of the newest snapshot of `scope`, cut to the limit of the call.
    fn hotspot_answer(&self, scope: &Scope, args: &HotspotsArgs) -> Result<Answer, McpError> {
        let limit = self.apply_limit(args.limit);
        let window = window_of(args.window);
        let found = self
            .history
            .hotspots(scope.project.id, window, limit.value, None)?;
        Ok(Answer {
            snapshot: scope.info.clone(),
            scans: found.scans,
            enough: found.scans >= MIN_SCANS,
            min_scans: MIN_SCANS,
            change_limit: change_limit(found.scans),
            total: found.total,
            notice: (found.total > limit.value)
                .then(|| truncation_notice(limit.value, usize::try_from(found.total).ok())),
            files: rank(found.files).into_iter().map(file).collect(),
        })
    }
}
