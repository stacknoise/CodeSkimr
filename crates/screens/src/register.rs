//! The registration of the commands of the pages.

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::registry::Registry;

use crate::code_map::StatsCodeMap;
use crate::hotspots::{StatsHotspotSeries, StatsHotspots};
use crate::ports::HotspotPorts;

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
