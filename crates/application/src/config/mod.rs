//! Typed, validated configuration with the override chain of blueprint section 14.
//!
//! `config/default.toml` is embedded in the binary and holds every tunable value.
//! Overrides are applied in this order: user config file, the settings the UI
//! saved (ADR 0103), project config (`.codeskimr.toml`), command line flags. Reading the files is the job of the caller
//! (composition root); this module only turns text into a validated [`Config`].

mod bridges;
mod bridges_file;
mod consts;
mod conventions_file;
mod effective;
mod error;
mod layer;
mod layer_file;
mod model;
mod rules_file;
mod unused_file;
mod validate;

pub use bridges::{BridgeKind, BridgeRule, BridgeSide, Bridges};
pub use bridges_file::with_bridges;
pub use consts::{
    BRIDGE_ALL_PROJECTS, MAX_INDEXER_MEMORY_MB, PREFIX_MARK, PROJECT_CONFIG_FILE, SWITCHABLE_CHECKS,
};
pub use consts::{MAX_MCP_LOG_KEEP_COUNT, WORK_POLL_SECONDS_MIN};
pub use conventions_file::{ConventionChange, ConventionValue, with_conventions};
pub use effective::EffectiveSetting;
pub use error::{ConfigError, LayerSource, Violation};
pub use layer::ConfigLayer;
pub use layer_file::{
    LayerLimit, with_exact_layers, with_exact_layers_keeping_levels, with_layer_limits, with_layers,
};
pub use model::{
    AiProvider, Annotations, Budgets, Compare, Config, Conventions, CycleRule, Editor, Explain,
    ExplainAi, ExplainFlow, Export, ForbidRule, Graph, KeySources, LayerRule, Level2, LevelRule,
    McpLimits, McpLogKeep, MetricThresholds, Projects, PublicApiRule, Rules, Runtime, Scan,
    ScanLog, SideLane, Similarity, SnapshotRetention, Ui, Unused, UnusedIgnore, Watcher, Work,
};
pub use rules_file::with_rules;
pub use unused_file::{unused_ignore_in, with_unused_ignore};

use consts::NO_PREFIX;
use std::collections::BTreeMap;

use toml::{Table, Value};

impl Config {
    /// The built-in defaults from `config/default.toml`.
    ///
    /// # Errors
    /// Any `ConfigError`; with the shipped file this never happens (a test guards it).
    pub fn defaults() -> Result<Self, ConfigError> {
        Self::resolve(&[])
    }

    /// Applies `layers` in the given order on top of the defaults and validates the result.
    /// Pass them as user file, project file, command line, so later layers win.
    ///
    /// # Errors
    /// - `ConfigError::ParseFailed` (CFG-102) if the embedded defaults are not valid TOML.
    /// - `ConfigError::UnknownKey` (CFG-103) if a layer sets a key that does not exist.
    /// - `ConfigError::WrongType` or `ConfigError::OutOfRange` (CFG-101) for invalid values.
    pub fn resolve(layers: &[ConfigLayer]) -> Result<Self, ConfigError> {
        let merged = merge_layers(layers)?;
        typed(&merged.table)
    }
}

/// The result of laying the override chain over the defaults: the merged table and, for every
/// key that a layer set, the layer that set it last.
pub(super) struct Merged {
    pub(super) table: Table,
    pub(super) origins: BTreeMap<String, LayerSource>,
}

/// Applies `layers` in order on top of the defaults and notes where each value came from.
fn merge_layers(layers: &[ConfigLayer]) -> Result<Merged, ConfigError> {
    let defaults = parse_defaults()?;
    let mut table = defaults.clone();
    let mut origins = BTreeMap::new();
    for layer in layers {
        let wanted = trusted_table(layer, &table);
        if let Some(key) = layer::find_unknown_key(&wanted, &defaults, NO_PREFIX) {
            return Err(ConfigError::UnknownKey {
                source_layer: layer.source(),
                key,
            });
        }
        layer::deep_merge(&mut table, &wanted);
        layer::note_origins(&wanted, layer.source(), NO_PREFIX, &mut origins);
    }
    Ok(Merged { table, origins })
}

/// Turns a merged table into the typed, validated configuration.
fn typed(table: &Table) -> Result<Config, ConfigError> {
    let config: Config = Value::Table(table.clone())
        .try_into()
        .map_err(|cause| ConfigError::WrongType { cause })?;
    validate::validate(&config)?;
    Ok(config)
}

impl Config {
    /// The layers of the project as the domain model has them. Entries that do not form a valid
    /// layer are left out; [`Config::resolve`] has rejected them already.
    #[must_use]
    pub fn project_layers(&self) -> Vec<codeskimr_domain::Layer> {
        self.layers.iter().filter_map(LayerRule::to_layer).collect()
    }
}

/// What of a layer counts. The project file may not touch the tables of
/// `consts::UNTRUSTED_PROJECT_TABLES` (`level2`, `editor`, `ui`, `export`, `mcp_log`) or of `consts::UNTRUSTED_PROJECT_SUBTABLES` (`explain.ai`): a scanned repository must not
/// switch on running its own build scripts, allow other URL schemes, point the server at a
/// folder or lift the size limit of the export, so these tables are dropped before anything is checked or merged. The scan limits of
/// the project file only count as far as they lower what `merged` (defaults and user file)
/// already holds (#54).
fn trusted_table(layer: &ConfigLayer, merged: &Table) -> Table {
    let mut table = layer.table().clone();
    for (outer, inner) in consts::RETIRED_KEYS {
        if let Some(Value::Table(outer)) = table.get_mut(outer) {
            outer.remove(inner);
        }
    }
    if layer.source() == LayerSource::Project {
        for name in consts::UNTRUSTED_PROJECT_TABLES {
            table.remove(name);
        }
        for &(outer, inner) in consts::UNTRUSTED_PROJECT_SUBTABLES {
            if let Some(Value::Table(outer)) = table.get_mut(outer) {
                outer.remove(inner);
            }
        }
        lower_only(&mut table, merged);
    }
    table
}

/// Takes every scan limit out of `table` that is not lower than the one in `merged`.
fn lower_only(table: &mut Table, merged: &Table) {
    let Some(Value::Table(scan)) = table.get_mut(consts::SCAN_TABLE) else {
        return;
    };
    let Some(Value::Table(current)) = merged.get(consts::SCAN_TABLE) else {
        return;
    };
    for key in consts::LOWER_ONLY_SCAN_KEYS {
        let raised = matches!(
            (scan.get(key), current.get(key)),
            (Some(Value::Integer(wanted)), Some(Value::Integer(now))) if wanted > now
        );
        if raised {
            scan.remove(key);
        }
    }
}

fn parse_defaults() -> Result<Table, ConfigError> {
    consts::DEFAULT_CONFIG
        .parse::<Table>()
        .map_err(|cause| ConfigError::ParseFailed {
            source_layer: LayerSource::Default,
            cause,
        })
}
