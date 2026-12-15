//! `refresh: "if_stale"` of the reading tools (ADR 0232): an incremental scan before the answer,
//! only if the folder changed since the newest snapshot and only for a caller who may scan.

use codeskimr_application::access;
use codeskimr_codes::Coded;
use codeskimr_domain::Principal;
use serde::Serialize;

use super::Tools;
use crate::consts::{
    REFRESH_IF_STALE, REFRESH_NEVER, REFRESH_OUTCOME_FAILED, REFRESH_OUTCOME_FRESH,
    REFRESH_OUTCOME_NO_PERMISSION, REFRESH_OUTCOME_NO_SNAPSHOT, REFRESH_OUTCOME_SCANNED,
    REFRESH_OUTCOME_UNKNOWN, SCAN_TOOL_PERMISSION,
};
use crate::error::McpError;

/// What a caller asked for with `refresh`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RefreshMode {
    /// Leave the snapshot as it is.
    Never,
    /// Scan first if the folder changed.
    IfStale,
}

impl RefreshMode {
    /// The mode named by an argument.
    ///
    /// # Errors
    /// `MCP-101` for a value that is neither `never` nor `if_stale`.
    pub(crate) fn parse(text: &str) -> Result<Self, McpError> {
        match text {
            REFRESH_NEVER => Ok(Self::Never),
            REFRESH_IF_STALE => Ok(Self::IfStale),
            other => Err(McpError::ArgumentsInvalid(other.to_owned())),
        }
    }
}

/// What `refresh` did, as the answer tells it.
#[derive(Debug, Serialize)]
pub(crate) struct RefreshReport {
    /// What was asked for.
    mode: &'static str,
    /// What happened (`fresh`, `scanned`, `unknown`, `no_permission`, `failed`, `no_snapshot`).
    outcome: &'static str,
    /// How many paths differed from the snapshot before the scan.
    changed: u64,
    /// The code of the failure, for `failed`.
    #[serde(skip_serializing_if = "Option::is_none")]
    code: Option<&'static str>,
}

impl RefreshReport {
    /// Whether the report is of a scan that wrote the newest snapshot just now.
    pub(crate) fn scanned(&self) -> bool {
        self.outcome == REFRESH_OUTCOME_SCANNED
    }

    fn new(outcome: &'static str, changed: u64) -> Self {
        Self {
            mode: REFRESH_IF_STALE,
            outcome,
            changed,
            code: None,
        }
    }
}

impl Tools {
    /// Scans the changed files of the project before a reading tool answers, if `mode` asks for it
    /// and the folder changed. It never fails the tool: what went wrong is in the report, and the
    /// answer then says `snapshot.stale` as it is.
    pub(crate) fn refresh_if_stale(
        &self,
        principal: Principal,
        project: Option<u64>,
    ) -> Result<RefreshReport, McpError> {
        let project = self.project(project)?;
        if self.index().latest_snapshot(project.id)?.is_none() {
            return Ok(RefreshReport::new(REFRESH_OUTCOME_NO_SNAPSHOT, 0));
        }
        // The right comes before the folder is read: a caller who may not scan gets the reading of
        // the last moments, so `refresh` is no way to force a pass over the folder.
        let may_scan = access::require(&principal, SCAN_TOOL_PERMISSION).is_ok();
        let fresh = self.freshness_for(project.id, may_scan);
        let changed = fresh.changed_more + fresh.changed.len() as u64;
        match fresh.stale {
            None => Ok(RefreshReport::new(REFRESH_OUTCOME_UNKNOWN, 0)),
            Some(false) => Ok(RefreshReport::new(REFRESH_OUTCOME_FRESH, 0)),
            Some(true) if !may_scan => {
                Ok(RefreshReport::new(REFRESH_OUTCOME_NO_PERMISSION, changed))
            }
            Some(true) => Ok(match self.scanner().rescan(&principal, project.id) {
                Ok(_) => RefreshReport::new(REFRESH_OUTCOME_SCANNED, changed),
                Err(error) => RefreshReport {
                    code: Some(error.code().id()),
                    ..RefreshReport::new(REFRESH_OUTCOME_FAILED, changed)
                },
            }),
        }
    }
}
