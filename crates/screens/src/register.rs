//! The registration of the commands of the pages.

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::registry::Registry;

use crate::change_coupling::{CouplingPorts, StatsChangeCoupling};
use crate::code_map::StatsCodeMap;
use crate::hotspots::{StatsHotspotSeries, StatsHotspots};
use crate::ports::HotspotPorts;
use codeskimr_application::config::MetricThresholds;
use codeskimr_application::ports::{
    CodeIndex, CodeMapRead, FileHistory, ProjectRepository, ReferencePlaces,
};

/// What one store has to give for the pages of the statistics.
pub trait StatsStore:
    ProjectRepository + FileHistory + CodeMapRead + CodeIndex + ReferencePlaces + 'static
{
}

impl<S> StatsStore for S where
    S: ProjectRepository + FileHistory + CodeMapRead + CodeIndex + ReferencePlaces + 'static
{
}

/// Registers the commands of the hotspots, the series of a file, the code map and the change
/// coupling, all read from one store.
///
/// # Errors
///
/// A coded error if the registry refuses a command (one registered twice).
pub fn register_hotspots<S: StatsStore>(
    registry: &mut Registry,
    store: &Arc<S>,
    thresholds: MetricThresholds,
) -> Result<(), CodedError> {
    let ports = Arc::new(HotspotPorts {
        projects: store.clone(),
        history: store.clone(),
        code_map: store.clone(),
        thresholds,
    });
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
        .map_err(CodedError::caused_by)?;
    registry
        .register(StatsChangeCoupling {
            ports: Arc::new(CouplingPorts {
                projects: store.clone(),
                history: store.clone(),
                index: store.clone(),
                references: store.clone(),
            }),
        })
        .map_err(CodedError::caused_by)
}
