//! Builds the ports of the pages that live in `codeskimr_screens` (ADR 0213) and registers their
//! commands.

use std::sync::Arc;

use codeskimr_application::config::Config;
use codeskimr_application::error::CodedError;
use codeskimr_application::registry::Registry;
use codeskimr_application::test_reach::TestReach;
use codeskimr_screens::ports::{HotspotPorts, TestReachPorts};
use codeskimr_screens::test_reach::{TestsForSymbol, TestsUntested};
use codeskimr_server::CommandApi;
use codeskimr_storage::SqliteStore;

/// Registers the commands of the hotspots, the series of a file, the code map and the view "Tests
/// and code" (ADR 0218).
///
/// # Errors
///
/// A coded error if the registry refuses a command.
pub(crate) fn register(
    registry: &mut Registry,
    store: &Arc<SqliteStore>,
    config: &Config,
) -> Result<(), CodedError> {
    codeskimr_screens::register_hotspots(
        registry,
        HotspotPorts {
            projects: store.clone(),
            history: store.clone(),
            code_map: store.clone(),
            thresholds: config.metrics.clone(),
        },
    )?;
    codeskimr_screens::register_test_reach(
        registry,
        TestReachPorts {
            projects: store.clone(),
            index: store.clone(),
            reach: Arc::new(TestReach::new(store.clone(), config)),
        },
    )
}

/// Makes `tests.untested` and `tests.for_symbol` reachable over REST.
///
/// # Errors
///
/// A coded error if the API refuses a command.
pub(crate) fn expose(api: &mut CommandApi) -> Result<(), CodedError> {
    api.expose::<TestsUntested>()?;
    api.expose::<TestsForSymbol>()
}
