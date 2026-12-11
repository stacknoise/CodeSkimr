//! The registration of the commands of the pages.

use std::sync::Arc;

use codeskimr_application::config::MetricThresholds;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    CodeIndex, CodeMapRead, FileHistory, ProjectRepository, UsageIndex,
};
use codeskimr_application::registry::Registry;

use crate::code_map::StatsCodeMap;
use crate::hotspots::{StatsHotspotSeries, StatsHotspots};
use crate::ports::{HotspotPorts, PathPorts};
use crate::symbol_path::SymbolPath;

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

/// Registers the commands of all pages of this crate; the composition root gives it the one store
/// that implements their ports and the thresholds of the metrics.
///
/// # Errors
///
/// A coded error if the registry refuses a command (one registered twice).
pub fn register_pages<S>(
    registry: &mut Registry,
    store: &Arc<S>,
    thresholds: MetricThresholds,
) -> Result<(), CodedError>
where
    S: ProjectRepository + CodeIndex + UsageIndex + FileHistory + CodeMapRead + 'static,
{
    register_symbol_path(registry, store)?;
    register_hotspots(
        registry,
        HotspotPorts {
            projects: store.clone(),
            history: store.clone(),
            code_map: store.clone(),
            thresholds,
        },
    )
}
