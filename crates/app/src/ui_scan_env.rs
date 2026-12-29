//! The context of the commands of the UI as the environment of a base scan.

use std::sync::Arc;

use codeskimr_application::events::EventBus;
use codeskimr_application::ports::ProjectToolCheck;
use codeskimr_cli::GlobalOptions;

use crate::base_scan_service::ScanEnv;
use crate::locations::Locations;
use crate::running::RunningScans;
use crate::ui_commands::Context;
use crate::wiring::Secrets;

impl ScanEnv for Context {
    fn global(&self) -> &GlobalOptions {
        &self.global
    }
    fn locations(&self) -> &Locations {
        &self.locations
    }
    fn events(&self) -> &EventBus {
        &self.events
    }
    fn secrets(&self) -> &Arc<Secrets> {
        &self.secrets
    }
    fn tools(&self) -> &Arc<dyn ProjectToolCheck> {
        &self.tools
    }
    fn running(&self) -> &RunningScans {
        &self.running
    }
}
