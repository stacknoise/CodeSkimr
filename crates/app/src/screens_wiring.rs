//! Builds the ports of the pages that live in `codeskimr_screens` (ADR 0213) and registers their
//! commands.

use std::sync::Arc;

use crate::clock::SystemClock;
use crate::locations::Locations;
use crate::shared_keystore::Secrets;
use crate::source_arg::classify;
use crate::wiring::{folder_browser, git_browser};
use codeskimr_application::config::Config;
use codeskimr_application::error::CodedError;
use codeskimr_application::registry::Registry;
use codeskimr_application::test_reach::TestReach;
use codeskimr_domain::ProjectSource;
use codeskimr_screens::agent_setup::AgentSetupGet;
use codeskimr_screens::browse::{BrowseProject, BrowseSource};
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

/// Makes `tests.untested`, `tests.for_symbol`, `stats.change_coupling`, `mcp_log.stats`,
/// `agent_setup.get` and `projects.browse` reachable over REST.
///
/// # Errors
///
/// A coded error if the API refuses a command.
pub(crate) fn expose(api: &mut CommandApi) -> Result<(), CodedError> {
    expose_tests(api)?;
    api.expose::<BrowseProject>()?;
    api.expose::<AgentSetupGet>()?;
    api.expose::<McpLogStats>()
}

/// The commands of the views over the tests and the change coupling.
fn expose_tests(api: &mut CommandApi) -> Result<(), CodedError> {
    api.expose::<StatsChangeCoupling>()?;
    api.expose::<TestsUntested>()?;
    api.expose::<TestsForSymbol>()
}

/// Tells the folder of the text of the dialog "Add project" with the rules of `projects.add`.
struct TypedSource;

impl BrowseSource for TypedSource {
    fn source(
        &self,
        text: &str,
        branch: Option<&str>,
        credential: Option<&str>,
    ) -> Result<ProjectSource, CodedError> {
        let spec = classify(text, branch)?;
        let spec = match credential {
            Some(name) => spec.with_credential(name)?,
            None => spec,
        };
        Ok(spec.source)
    }
}

/// Registers `projects.browse`, the look into a folder for sub projects (ADR 0256).
///
/// # Errors
///
/// `PRS` failures if the language packs cannot be loaded, or a coded error if the registry refuses
/// the command.
pub(crate) fn register_browse(
    registry: &mut Registry,
    config: &Config,
    (locations, secrets): (&Locations, &Arc<Secrets>),
) -> Result<(), CodedError> {
    codeskimr_screens::register_browse(
        registry,
        (
            folder_browser(config, locations)?,
            git_browser(config, locations, secrets)?,
            Arc::new(TypedSource),
        ),
        config.scan.max_scope_entries,
    )
}

/// Registers the commands of the dialog "Add project": the folder dialog and the browse of a
/// source.
///
/// # Errors
///
/// A coded error if the registry refuses a command, or the failures of [`register_browse`].
pub(crate) fn register_dialogs(
    registry: &mut Registry,
    config: &Config,
    context: &crate::ui_commands::Context,
) -> Result<(), CodedError> {
    register_browse(registry, config, (&context.locations, &context.secrets))?;
    crate::ui_commands::register_folder_dialog(registry)
}
