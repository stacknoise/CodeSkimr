//! The command `stats.drift`: the drift of the architecture over the scans (ADR 0219). The
//! command line (`codeskimr drift`) and the MCP tool (`get_drift`) give the same answer through the
//! same use case.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::drift::{DriftReport, DriftRequest, Grouping, drift_report};
use codeskimr_application::error::CodedError;
use codeskimr_application::registry::{Command, CommandDescriptor, Request};
use codeskimr_domain::{Permission, ProjectId};
use serde::Deserialize;

use crate::consts::{STATS_DRIFT, STATS_DRIFT_DESCRIPTION, STATS_DRIFT_TITLE};
use crate::diff_descriptor;
use crate::ports::DriftPorts;

/// The input of `stats.drift`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct DriftInput {
    /// Id of the project.
    pub project: u64,
    /// The last days to show; all scans if left out.
    #[serde(default)]
    pub window_days: Option<u32>,
    /// `scan`, `day` or `week`; one point for every scan if left out.
    #[serde(default)]
    pub grouping: Option<Grouping>,
}

/// The series of the figures, the markers and the table of a project.
pub struct StatsDrift {
    pub(super) ports: Arc<DriftPorts>,
}

impl Command for StatsDrift {
    type Input = DriftInput;
    type Output = DriftReport;

    const DESCRIPTOR: CommandDescriptor =
        diff_descriptor(STATS_DRIFT, STATS_DRIFT_TITLE, STATS_DRIFT_DESCRIPTION);

    fn execute(&self, request: Request<'_, Self>) -> Result<DriftReport, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let project = ProjectId::new(request.input.project);
        self.ports.projects.project(project)?;
        let ask = DriftRequest {
            window_days: request.input.window_days,
            grouping: request.input.grouping.unwrap_or_default(),
            now: self.ports.clock.now().0,
        };
        drift_report(self.ports.history.as_ref(), project, &ask)
    }
}
