//! What the MCP log keeps, read from the settings each time it is asked (ADR 0131).
//!
//! The limits are the table `[mcp_log]` of the configuration. The settings that the UI saves
//! reach a running program through this source: the pruning of the log and the page "MCP" ask it
//! again at every use, so a changed parameter counts at once and the page shows the same values.

use std::sync::Arc;

use codeskimr_application::config::{Config, McpLogKeep};
use codeskimr_application::ports::{McpLogKeepSource, McpLogLimits};
use codeskimr_cli::GlobalOptions;

use crate::config_files;
use crate::locations::Locations;

/// The limits the settings name.
fn limits_of(keep: &McpLogKeep) -> McpLogLimits {
    McpLogLimits::new(keep.keep_days, keep.keep_count, keep.keep_mb)
}

/// The source of the limits: the configuration read anew; if it cannot be read, the limits the
/// program started with.
pub fn keep_source(locations: &Locations, start: &Config) -> McpLogKeepSource {
    let locations = locations.clone();
    let kept = limits_of(&start.mcp_log);
    Arc::new(move || {
        config_files::load(&locations, &GlobalOptions::default(), None)
            .map_or(kept, |config| limits_of(&config.mcp_log))
    })
}

#[cfg(test)]
#[path = "mcp_log_keep_tests.rs"]
mod tests;
