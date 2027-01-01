//! What the commands of the hotspots and the code map read.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::cancel::CancelToken;
use codeskimr_application::compare::BaseRequest;
use codeskimr_application::config::MetricThresholds;
use codeskimr_application::current::current_snapshot;
use codeskimr_application::drift::DriftHistory;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    Clock, CodeIndex, CodeMapRead, FileHistory, GitHistoryStore, ProjectRepository,
    ReferencePlaces, SymbolKey, SymbolLabel, UsageIndex, UsagePage,
};
use codeskimr_application::test_reach::TestReach;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    Direction, Permission, Principal, Project, ProjectId, Snapshot, SnapshotId, SymbolId,
    UsageQuery,
};

use crate::consts::{DIRECT_DEPTH, USAGES_LIMIT};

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

/// What the command of the call path reads.
pub struct PathPorts {
    /// The projects.
    pub projects: Arc<dyn ProjectRepository>,
    /// The symbols of a snapshot.
    pub index: Arc<dyn CodeIndex>,
    /// The references between them.
    pub usages: Arc<dyn UsageIndex>,
}

impl PathPorts {
    /// The project and the id of its newest snapshot; `ProjectNotScanned` if there is none.
    pub(crate) fn current(&self, id: ProjectId) -> Result<(Project, SnapshotId), CodedError> {
        current_snapshot(self.projects.as_ref(), self.index.as_ref(), id)
    }

    /// The label of a symbol of the snapshot; `SymbolNotFound` if the snapshot has none with the id.
    pub(crate) fn symbol_label(
        &self,
        snapshot: SnapshotId,
        id: u64,
    ) -> Result<SymbolLabel, CodedError> {
        let detail = self
            .index
            .symbol(snapshot, &SymbolKey::Id(SymbolId::new(id)))?
            .ok_or_else(|| CodedError::new(ErrorCode::SymbolNotFound))?;
        Ok(SymbolLabel {
            id: detail.symbol.id,
            qualified_name: detail.symbol.qualified_name,
            kind: detail.symbol.kind,
        })
    }

    /// The direct references out of or into one symbol, the first `USAGES_LIMIT` of them.
    pub(crate) fn references(
        &self,
        snapshot: SnapshotId,
        (symbol, direction): (SymbolId, Direction),
        include_tests: bool,
    ) -> Result<UsagePage, CodedError> {
        let query = UsageQuery {
            symbol,
            direction,
            depth: DIRECT_DEPTH,
            include_tests,
        };
        self.usages.usages(snapshot, &query, USAGES_LIMIT)
    }
}

/// What the commands of the view "Tests and code" (ADR 0218) read.
pub struct TestReachPorts {
    /// The projects, to check that the one asked for exists.
    pub projects: Arc<dyn ProjectRepository>,
    /// The snapshots of the projects.
    pub index: Arc<dyn CodeIndex>,
    /// The reach of the tests, read and computed.
    pub reach: Arc<TestReach>,
}

impl TestReachPorts {
    /// The newest snapshot of a project the caller may read; `None` before the first scan.
    pub(crate) fn newest(
        &self,
        principal: Principal,
        project: u64,
    ) -> Result<Option<Snapshot>, CodedError> {
        access::require(&principal, Permission::Read)?;
        let id = ProjectId::new(project);
        self.projects.project(id)?;
        self.index.latest_snapshot(id)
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

/// What the commands of the Git history settings read and write (ADR 0263).
pub struct GitHistoryPorts {
    /// The projects, to check that the one asked for exists.
    pub projects: Arc<dyn ProjectRepository>,
    /// The settings and the stored history.
    pub store: Arc<dyn GitHistoryStore>,
    /// The symbols of the newest snapshot, to name the ones a ticket changed.
    pub index: Arc<dyn CodeIndex>,
    /// The time, to count the months back from now.
    pub clock: Arc<dyn Clock>,
    /// The thresholds of the metrics; the complexity limit of a Git hotspot comes from them.
    pub thresholds: MetricThresholds,
}

/// What the command that resolves the base of "change since" reads (ADR 0263).
pub struct BasePorts {
    /// The projects, to check that the one asked for exists.
    pub projects: Arc<dyn ProjectRepository>,
    /// The scan log, which knows commit, branch and tag of every scan.
    pub index: Arc<dyn CodeIndex>,
}

/// What a scan of a base reports back (ADR 0305).
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct BaseScanned {
    /// Id of the project.
    pub project: u64,
    /// Id of the base snapshot that was written.
    pub snapshot: u64,
    /// Number of scanned files.
    pub files: u32,
    /// Number of symbols found.
    pub symbols: u32,
    /// Duration in seconds.
    pub seconds: f64,
}

/// The scans of the base of a comparison that the browser starts (ADR 0305). The adapter queues
/// the scan with the other scans, lets the stop button reach it, and joins a request for a state
/// that is being scanned already to that scan.
pub trait BaseScans: Send + Sync {
    /// Scans the state `request` names and returns what was stored. The scan also ends when
    /// `stop` is cancelled (a scan of the timer of the work of agents, ADR 0315); the browser
    /// passes a token that is never cancelled, its stop button works through the project.
    ///
    /// # Errors
    /// The code of the failed stage, `CMP-403` to `CMP-407` for the base itself.
    fn scan(
        &self,
        principal: Principal,
        project: ProjectId,
        request: &BaseRequest,
        stop: &CancelToken,
    ) -> Result<BaseScanned, CodedError>;

    /// Deletes every base scan of `project` and returns how many there were.
    ///
    /// # Errors
    /// A coded failure of the storage.
    fn delete(&self, project: ProjectId) -> Result<u32, CodedError>;
}

/// What the command of the ambiguous places (`RES-301`) reads.
pub struct AmbiguousPorts {
    /// The projects.
    pub projects: Arc<dyn ProjectRepository>,
    /// The snapshots of the projects.
    pub index: Arc<dyn CodeIndex>,
    /// The references of a snapshot.
    pub places: Arc<dyn ReferencePlaces>,
}

/// What the command that maps a stack trace reads (ADR 0311).
pub struct TracePorts {
    /// The projects, to check that the one asked for exists.
    pub projects: Arc<dyn ProjectRepository>,
    /// The scans of the project and the symbols of a snapshot.
    pub index: Arc<dyn CodeIndex>,
}
