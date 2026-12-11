//! What the commands of the hotspots and the code map read.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::config::MetricThresholds;
use codeskimr_application::drift::DriftHistory;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{Clock, CodeMapRead, FileHistory, ProjectRepository};
use codeskimr_domain::{Permission, Principal, ProjectId};

/// What the hotspot commands read, and the thresholds they judge by.
pub struct HotspotPorts {
    /// The projects, to check that the one asked for exists.
    pub projects: Arc<dyn ProjectRepository>,
    /// The history of the files over the scans.
    pub history: Arc<dyn FileHistory>,
    /// The files of the newest snapshot, for the code map.
    pub code_map: Arc<dyn CodeMapRead>,
    /// The thresholds of the metrics; the complexity limit of a hotspot comes from them.
    pub thresholds: MetricThresholds,
}

impl HotspotPorts {
    /// The project a caller may read: `PRJ-201` if it does not exist.
    pub(crate) fn readable(
        &self,
        principal: Principal,
        project: u64,
    ) -> Result<ProjectId, CodedError> {
        access::require(&principal, Permission::Read)?;
        let id = ProjectId::new(project);
        self.projects.project(id)?;
        Ok(id)
    }
}

/// What the command of the architecture drift reads (ADR 0219).
pub struct DriftPorts {
    /// The projects, to check that the one asked for exists.
    pub projects: Arc<dyn ProjectRepository>,
    /// The figures of the scans.
    pub history: Arc<dyn DriftHistory>,
    /// The time, to count the windows back from now.
    pub clock: Arc<dyn Clock>,
}
