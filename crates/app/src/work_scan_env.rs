//! The environment of the scans of fetched branch tips (ADR 0315): what a base scan needs of the
//! program around it, held apart from the commands of the UI.

use std::sync::Arc;

use codeskimr_application::events::EventBus;
use codeskimr_application::ports::ProjectToolCheck;
use codeskimr_cli::GlobalOptions;

use crate::base_scan_service::scan_env_from_fields;
use crate::locations::Locations;
use crate::running::RunningScans;
use crate::wiring::Secrets;

/// The parts of the running program that a base scan uses.
pub(crate) struct WorkScanEnv {
    pub global: GlobalOptions,
    pub locations: Locations,
    pub events: EventBus,
    pub secrets: Arc<Secrets>,
    pub tools: Arc<dyn ProjectToolCheck>,
    pub running: RunningScans,
}

scan_env_from_fields!(WorkScanEnv);
