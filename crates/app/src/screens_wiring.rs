//! Builds the ports of the pages that live in `codeskimr_screens` (ADR 0213) and registers their
//! commands.

use std::sync::Arc;

use crate::clock::SystemClock;
use codeskimr_application::config::Config;
use codeskimr_application::error::CodedError;
use codeskimr_application::registry::Registry;
use codeskimr_application::test_reach::TestReach;
use codeskimr_screens::agent_setup::AgentSetupGet;
use codeskimr_screens::change_coupling::StatsChangeCoupling;
use codeskimr_screens::mcp_usage::McpLogStats;
use codeskimr_screens::test_reach::{TestsForSymbol, TestsUntested};
use codeskimr_server::CommandApi;
use codeskimr_storage::SqliteStore;

/// Registers the commands of all pages of `codeskimr_screens` over the store.
///
/// # Errors
///
/// A coded error if the registry refuses a command.
pub(crate) fn register(
    registry: &mut Registry,
    store: &Arc<SqliteStore>,
    config: &Config,
) -> Result<(), CodedError> {
    codeskimr_screens::register_pages(
        registry,
        store,
        config.metrics.clone(),
        (
            Arc::new(SystemClock),
            Arc::new(TestReach::new(store.clone(), config)),
        ),
    )?;
    codeskimr_screens::register_agent_setup(registry)?;
    codeskimr_screens::register_mcp_usage(
        registry,
        store.clone(),
        codeskimr_mcp::tool_overview_standard()?,
    )
}

/// Makes `tests.untested`, `tests.for_symbol`, `stats.change_coupling` and `mcp_log.stats` reachable over REST.
///
/// # Errors
///
/// A coded error if the API refuses a command.
pub(crate) fn expose(api: &mut CommandApi) -> Result<(), CodedError> {
    api.expose::<StatsChangeCoupling>()?;
    api.expose::<TestsUntested>()?;
    api.expose::<TestsForSymbol>()?;
    api.expose::<AgentSetupGet>()?;
    api.expose::<McpLogStats>()
}
