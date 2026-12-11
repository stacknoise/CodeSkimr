//! The registration of the commands of the pages.

use std::sync::Arc;

use codeskimr_application::config::MetricThresholds;
use codeskimr_application::drift::DriftHistory;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{Clock, CodeIndex, CodeMapRead, UsageIndex};
use codeskimr_application::ports::{FileHistory, ProjectRepository};
use codeskimr_application::registry::Registry;
use codeskimr_application::test_reach::TestReach;

use crate::code_map::StatsCodeMap;
use crate::drift::StatsDrift;
use crate::hotspots::{StatsHotspotSeries, StatsHotspots};
use crate::ports::{DriftPorts, HotspotPorts, PathPorts, TestReachPorts};
use crate::symbol_path::SymbolPath;
use crate::test_reach::{TestsForSymbol, TestsUntested};

/// Registers the commands of the hotspots, the series of a file and the code map.
///
/// # Errors
///
/// A coded error if the registry refuses a command (one registered twice).
pub fn register_hotspots(registry: &mut Registry, ports: HotspotPorts) -> Result<(), CodedError> {
    let ports = Arc::new(ports);
    registry
        .register(StatsHotspots {
            ports: Arc::clone(&ports),
        })
        .map_err(CodedError::caused_by)?;
    registry
        .register(StatsHotspotSeries {
            ports: Arc::clone(&ports),
        })
        .map_err(CodedError::caused_by)?;
    registry
        .register(StatsCodeMap { ports })
        .map_err(CodedError::caused_by)
}

/// Registers the command of the architecture drift (ADR 0219).
///
/// # Errors
///
/// A coded error if the registry refuses the command (registered twice).
pub fn register_drift(registry: &mut Registry, ports: DriftPorts) -> Result<(), CodedError> {
    registry
        .register(StatsDrift {
            ports: Arc::new(ports),
        })
        .map_err(CodedError::caused_by)
}

/// Registers the commands of the view "Tests and code" (ADR 0218).
///
/// # Errors
///
/// A coded error if the registry refuses a command (one registered twice).
pub fn register_test_reach(
    registry: &mut Registry,
    ports: TestReachPorts,
) -> Result<(), CodedError> {
    let ports = Arc::new(ports);
    registry
        .register(TestsUntested {
            ports: Arc::clone(&ports),
        })
        .map_err(CodedError::caused_by)?;
    registry
        .register(TestsForSymbol { ports })
        .map_err(CodedError::caused_by)
}

/// Registers the command of the shortest call path between two symbols (ADR 0217), reading
/// everything from one store.
///
/// # Errors
///
/// A coded error if the registry refuses the command (one registered twice).
pub fn register_symbol_path<S>(registry: &mut Registry, store: &Arc<S>) -> Result<(), CodedError>
where
    S: ProjectRepository + CodeIndex + UsageIndex + 'static,
{
    registry
        .register(SymbolPath {
            ports: Arc::new(PathPorts {
                projects: store.clone(),
                index: store.clone(),
                usages: store.clone(),
            }),
        })
        .map_err(CodedError::caused_by)
}

/// The ports of the hotspot commands, all read from one store.
fn hotspot_ports<S>(store: &Arc<S>, thresholds: MetricThresholds) -> HotspotPorts
where
    S: ProjectRepository + FileHistory + CodeMapRead + 'static,
{
    HotspotPorts {
        projects: store.clone(),
        history: store.clone(),
        code_map: store.clone(),
        thresholds,
    }
}

/// Registers the commands of all pages of this crate over one store that implements their ports.
///
/// # Errors
///
/// A coded error if the registry refuses a command (one registered twice).
pub fn register_pages<S>(
    registry: &mut Registry,
    store: &Arc<S>,
    thresholds: MetricThresholds,
    (clock, reach): (Arc<dyn Clock>, Arc<TestReach>),
) -> Result<(), CodedError>
where
    S: ProjectRepository
        + FileHistory
        + CodeMapRead
        + DriftHistory
        + CodeIndex
        + UsageIndex
        + 'static,
{
    register_symbol_path(registry, store)?;
    register_hotspots(registry, hotspot_ports(store, thresholds))?;
    register_drift(
        registry,
        DriftPorts {
            projects: store.clone(),
            history: store.clone(),
            clock,
        },
    )?;
    register_test_reach(
        registry,
        TestReachPorts {
            projects: store.clone(),
            index: store.clone(),
            reach,
        },
    )
}
