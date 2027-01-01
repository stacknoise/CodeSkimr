//! The typed configuration. There is no string-keyed access anywhere (blueprint section 14).

use codeskimr_domain::{
    AnnotationLimits, FingerprintParams, Layer, LayerLevel, LayerName, LayoutParams, ModelError,
    NodeSize, QualifiedName, RiskLimits, glob_matches, is_within,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::time::Duration;

use super::Bridges;
use super::consts::{MEMORY_FOLLOWS_GLOBAL, NO_INDEXER};
use crate::consts::BYTES_PER_MIB;
use crate::ports::{ImportLimits, IndexLimits};

/// The complete, validated configuration. Built by [`crate::config::Config::resolve`].
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// The architecture layers of the scanned project, in order (ADR 0031). Empty means none.
    pub layers: Vec<LayerRule>,
    /// What the project says about symbols without a usage (ADR 0101).
    pub unused: Unused,
    /// The architecture rules of the project (ADR 0104 to 0107).
    pub rules: Rules,
    /// The bridge rules of the project (ADR 0126).
    pub bridges: Bridges,
    /// Thresholds that rate metric values as good, medium or poor.
    pub metrics: MetricThresholds,
    /// Performance budgets.
    pub budgets: Budgets,
    /// Limits for MCP responses.
    pub mcp: McpLimits,
    /// How long and how much of the MCP log is kept (ADR 0131).
    pub mcp_log: McpLogKeep,
    /// The size warning of the snapshots (ADR 0272).
    pub snapshots: SnapshotRetention,
    /// The log of the scans of a project (ADR 0155).
    pub scans: ScanLog,
    /// Main projects with sub projects (ADR 0256).
    pub projects: Projects,
    /// File watcher behaviour.
    pub watcher: Watcher,
    /// Syntax fingerprints for similar-code search and duplicate detection.
    pub similarity: Similarity,
    /// Limits of the convention checks.
    pub conventions: Conventions,
    /// Scan behaviour.
    pub scan: Scan,
    /// Level 2 references from SCIP indexes.
    pub level2: Level2,
    /// The local server.
    pub server: Server,
    /// The link that opens a source position in the editor.
    pub editor: Editor,
    /// The web UI.
    pub ui: Ui,
    /// The picture of the dependency map.
    pub graph: Graph,
    /// The HTML export (ADR 0090).
    pub export: Export,
    /// Limits of the comparison of two scans (ADR 0097).
    pub compare: Compare,
    /// The area "Work in progress" (ADR 0315).
    pub work: Work,
    /// The explanation of code in the Explorer (ADR 0158).
    pub explain: Explain,
    /// Limits of annotations and alerts (ADR 0068).
    pub annotations: Annotations,
    /// Where `find_constants` looks for configuration and translation keys.
    pub keys: KeySources,
}

/// The folders of a project whose files hold keys that `find_constants` lists (blueprint 10.4):
/// the keys of TOML files below `config_folders` and the message ids of Fluent files below
/// `i18n_folders`. Folders are relative to the project root; one that is not there is skipped.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeySources {
    /// Folders with `.toml` files.
    pub config_folders: Vec<String>,
    /// Folders with `.ftl` files.
    pub i18n_folders: Vec<String>,
    /// Most files read per call; the rest is not looked at.
    pub max_files: u32,
    /// Largest file that is read, in kilobytes; larger ones are skipped.
    pub max_file_kb: u32,
    /// Folder levels below a configured folder that are looked into.
    pub max_depth: u32,
}

/// The table `unused` of `.codeskimr.toml`: what the project says about symbols without a usage.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unused {
    /// The symbols that stay on purpose, as `[[unused.ignore]]` tables (ADR 0101).
    pub ignore: Vec<UnusedIgnore>,
}

/// One entry of the exception list: the symbols that stay although nobody uses them.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct UnusedIgnore {
    /// Globs on the relative path of the file that declares the symbol.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paths: Vec<String>,
    /// Globs on the qualified name of the symbol.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub symbols: Vec<String>,
    /// Why the symbols stay; mandatory, so the team can read the reason in the repository.
    pub reason: String,
}

impl UnusedIgnore {
    /// Whether the entry is well formed: a reason, at least one list, no empty pattern.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let lists = [&self.paths, &self.symbols];
        !self.reason.trim().is_empty()
            && lists.iter().any(|list| !list.is_empty())
            && lists
                .iter()
                .all(|list| list.iter().all(|pattern| !pattern.trim().is_empty()))
    }

    /// Whether the entry covers a symbol in the file `path` with the qualified name
    /// `qualified_name`: every list the entry has must hold a glob that matches.
    #[must_use]
    pub fn covers(&self, path: &str, qualified_name: &str) -> bool {
        let hit = |globs: &[String], text: &str| {
            globs.is_empty() || globs.iter().any(|glob| glob_matches(glob, text))
        };
        hit(&self.paths, path) && hit(&self.symbols, qualified_name)
    }
}

/// The table `rules` of `.codeskimr.toml`: the architecture rules besides the layers (ADR 0104).
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    /// Whether cycles between modules are a violation (ADR 0105).
    pub cycles: CycleRule,
    /// `[[rules.forbid]]`: modules that must not use each other (ADR 0106).
    pub forbid: Vec<ForbidRule>,
    /// `[[rules.public_api]]`: modules whose inside is closed to others (ADR 0107).
    pub public_api: Vec<PublicApiRule>,
}

/// What the project says about cycles between modules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CycleRule {
    /// Cycles are not checked.
    #[default]
    Off,
    /// A cycle between modules is a violation.
    Deny,
}

/// Whether `text` is a qualified-name prefix that a rule can name.
fn is_prefix(text: &str) -> bool {
    QualifiedName::new(text).is_ok()
}

/// One entry of `[[rules.forbid]]`: the module `from` must not use the module `to`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ForbidRule {
    /// Prefix of the module that must not use `to`.
    pub from: String,
    /// Prefix of the module that must not be used.
    pub to: String,
    /// Why, shown on the screen; optional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl ForbidRule {
    /// Whether the entry is well formed: two valid prefixes, neither inside the other.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        is_prefix(&self.from)
            && is_prefix(&self.to)
            && !is_within(&self.from, &self.to)
            && !is_within(&self.to, &self.from)
    }
}

/// One entry of `[[rules.public_api]]`: names in `internal` may be used from inside `module` only.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PublicApiRule {
    /// Prefix of the module.
    pub module: String,
    /// Prefixes of its inside; each lies in `module` and is not `module` itself.
    pub internal: Vec<String>,
}

impl PublicApiRule {
    /// Whether the entry is well formed: a valid module and at least one valid inside below it.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        is_prefix(&self.module)
            && !self.internal.is_empty()
            && self.internal.iter().all(|inside| {
                is_prefix(inside) && inside != &self.module && is_within(&self.module, inside)
            })
    }
}

/// One architecture layer as written in `.codeskimr.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LayerRule {
    /// Name of the layer, unique in the project.
    pub name: String,
    /// Qualified-name prefixes that belong to the layer; the first layer that owns a name wins.
    pub namespaces: Vec<String>,
    /// Names of the layers this layer may depend on (ADR 0054). Missing means no limit; an empty
    /// list means none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub may_use: Option<Vec<String>>,
    /// Where the layer stands in the pictures (ADR 0280): the number of its row (1 or more) or
    /// the side lane. Missing means a row of its own at the position of the layer in the list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<LevelRule>,
}

/// The `level` of a layer as written in `.codeskimr.toml`: a row number or `"side"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(untagged)]
pub enum LevelRule {
    /// The number of the row; 0 is not valid.
    Row(u32),
    /// The side lane.
    Side(SideLane),
}

/// The one text a `level` may name instead of a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SideLane {
    /// Beside all rows.
    Side,
}

impl LevelRule {
    /// The domain value, or `None` for the row number 0.
    #[must_use]
    pub fn to_level(self) -> Option<LayerLevel> {
        match self {
            Self::Row(0) => None,
            Self::Row(number) => Some(LayerLevel::Row(number)),
            Self::Side(_) => Some(LayerLevel::Side),
        }
    }
}

impl From<LayerLevel> for LevelRule {
    fn from(level: LayerLevel) -> Self {
        match level {
            LayerLevel::Row(number) => Self::Row(number),
            LayerLevel::Side => Self::Side(SideLane::Side),
        }
    }
}

impl LayerRule {
    /// The domain layer, or `None` if the name, a namespace or an allowed layer is not valid.
    #[must_use]
    pub fn to_layer(&self) -> Option<Layer> {
        let namespaces: Result<Vec<_>, _> =
            self.namespaces.iter().map(QualifiedName::new).collect();
        let may_use = match &self.may_use {
            Some(names) => Some(
                names
                    .iter()
                    .map(LayerName::new)
                    .collect::<Result<Vec<_>, _>>()
                    .ok()?,
            ),
            None => None,
        };
        let level = match self.level {
            Some(rule) => Some(rule.to_level()?),
            None => None,
        };
        Some(Layer {
            name: LayerName::new(&self.name).ok()?,
            namespaces: namespaces.ok()?,
            may_use,
            level,
        })
    }

    /// Whether every allowed layer is one of the declared `names`.
    pub(super) fn uses_only(&self, names: &HashSet<&str>) -> bool {
        self.may_use
            .iter()
            .flatten()
            .all(|used| names.contains(used.as_str()))
    }
}

/// Thresholds for the metric ratings.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MetricThresholds {
    /// Cyclomatic complexity up to this value is good.
    pub cyclomatic_good_max: u32,
    /// Cyclomatic complexity up to this value is medium.
    pub cyclomatic_medium_max: u32,
    /// Maintainability index from this value is good.
    pub maintainability_good_min: u32,
    /// Maintainability index from this value is medium.
    pub maintainability_medium_min: u32,
    /// Instability up to this value is stable.
    pub instability_stable_max: f64,
    /// Instability up to this value is medium.
    pub instability_medium_max: f64,
}

/// Performance budgets of blueprint section 16.1, in the unit named by the field.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Budgets {
    /// Cold start until the UI is usable, in milliseconds.
    pub cold_start_ms: u32,
    /// Quick search per keystroke, in milliseconds.
    pub search_keystroke_ms: u32,
    /// Switching the selected type in the explorer, in milliseconds.
    pub explorer_switch_ms: u32,
    /// Usages query at depth 2, in milliseconds.
    pub usages_query_ms: u32,
    /// Graph layout of up to 200 nodes, in milliseconds.
    pub graph_layout_ms: u32,
    /// Full scan of 100k lines of code, in milliseconds.
    pub full_scan_100k_loc_ms: u32,
    /// Incremental re-scan after saving one file, in milliseconds.
    pub incremental_rescan_ms: u32,
    /// Loading the Rust and C# packs on a first scan, in milliseconds.
    pub pack_load_ms: u32,
    /// The questions of one statistics overview on a project of 100,000 references, in
    /// milliseconds.
    pub statistics_overview_ms: u32,
    /// Comparing two scans with the usages of the changed symbols on a project of 20,000 symbols
    /// and 100,000 references, in milliseconds.
    pub scan_compare_ms: u32,
    /// Finding the design patterns of a project of 100,000 lines, in milliseconds (ADR 0152).
    pub patterns_find_ms: u32,
    /// Checking the conventions of a whole project of 100,000 lines, in milliseconds (ADR 0183).
    pub conventions_check_ms: u32,
    /// Idle CPU load in percent.
    pub idle_cpu_percent: u32,
    /// Memory for 1M lines of code, in megabytes.
    pub memory_1m_loc_mb: u32,
    /// Regression against the stored baseline that fails the benchmark, in percent.
    pub regression_tolerance_percent: u32,
}

/// Limits for MCP responses.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct McpLimits {
    /// Number of results when the caller gives no limit.
    pub default_limit: u32,
    /// Largest number of results a caller may ask for.
    pub max_limit: u32,
    /// Steps a usages walk goes when the caller gives no depth.
    pub default_depth: u32,
    /// Most steps a walk may go; the depth of the impact analysis.
    pub max_depth: u32,
    /// Similarity in percent from which `find_similar_code` lists a function, when the caller
    /// gives none.
    pub default_similarity_percent: u32,
    /// Largest snippet `find_similar_code` takes, in bytes.
    pub max_snippet_bytes: u32,
    /// Entries in each list of the answer of `get_context` for the budget `short`.
    pub context_items_short: u32,
    /// Entries in each list of the answer of `get_context` for the budget `medium`.
    pub context_items_medium: u32,
    /// Entries in each list of the answer of `get_context` for the budget `long`.
    pub context_items_long: u32,
}

/// How long and how much of the log of the MCP calls is kept (ADR 0131). The oldest calls go first
/// when one of the three limits is passed.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct McpLogKeep {
    /// Calls older than this many days are forgotten.
    pub keep_days: u32,
    /// At most this many calls are kept.
    pub keep_count: u32,
    /// At most this many megabytes of text are kept.
    pub keep_mb: u32,
}

/// Snapshot size warning (ADR 0272).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotRetention {
    /// The size of the file of a project in megabytes above which the tab "Scan" warns (ADR 0272).
    pub warn_size_mb: u32,
}

/// The log of the scans of a project (ADR 0155).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScanLog {
    /// Number of last scans kept in the log per project.
    pub recent_count: u32,
    /// The most scans one project may be set to keep in the log.
    pub recent_max: u32,
}

/// Main projects with sub projects (ADR 0256).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Projects {
    /// Where the scans of sub projects that a page shows together differ by more than this many
    /// days, the page warns that one of them is older.
    pub stale_hint: u32,
}

/// File watcher behaviour.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Watcher {
    /// File events within this window are collapsed into one re-scan, in milliseconds.
    pub debounce_ms: u32,
    /// A batch of file events is handed over at the latest this long after its first event, in
    /// milliseconds.
    pub max_wait_ms: u32,
}

/// Limits of the convention checks (blueprint 3, `check_conventions`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Conventions {
    /// Longest allowed function in code lines.
    pub max_function_lines: u32,
    /// Highest allowed cognitive complexity of a function (ADR 0048).
    pub max_cognitive_complexity: u32,
    /// Most parameters a function may have (ADR 0048).
    pub max_parameters: u32,
    /// Most parameters a constructor may have (ADR 0159); `0` means the same limit as
    /// `max_parameters`.
    pub max_constructor_parameters: u32,
    /// Fingerprint similarity in percent from which two functions count as duplicates.
    pub duplicate_similarity_percent: u32,
    /// Fewest code lines a function needs to be compared for duplicates; shorter ones are too
    /// small for a copy to mean anything (measured on this repository: 5 lines give 21 findings, 8 give 9).
    pub duplicate_min_lines: u32,
    /// Most functions that may share a fingerprint for it to make them candidates for the duplicate
    /// check; a fingerprint that more functions share is boilerplate and costs the square of that
    /// number.
    pub duplicate_max_owners: u32,
    /// Folder names whose files are tests; no convention check looks at them.
    pub test_folders: Vec<String>,
    /// Globs on the path relative to the project whose files are tests; no convention check looks
    /// at them (ADR 0150). `*` stays inside one folder, `**` crosses folders, so
    /// `**/*.testing.ts` is a test file at any depth.
    pub test_patterns: Vec<String>,
    /// Names of calls whose first string argument only describes and is no literal of `CHK-101`
    /// (ADR 0149): the last name of the call (`t` for `t(...)` and `i18n.t(...)`), or a prefix
    /// that ends in `*` (`ensure*`). Keyword and further arguments still count.
    pub exempt_calls: Vec<String>,
    /// Numbers that are no literals of `CHK-101` besides the exceptions of the language packs
    /// (ADR 0246), written as in the code without separators and type suffix (`2`, `-1`, `0.5`).
    /// A negative entry matches the number with a minus sign directly before it.
    pub allowed_numbers: Vec<String>,
    /// Texts that are no literals of `CHK-101` besides the exceptions of the language packs
    /// (ADR 0246): the text between the quotes, such as `/` or `utf-8`.
    pub allowed_strings: Vec<String>,
    /// Codes of the convention rules that are switched off (ADR 0134); their findings are left out.
    pub disabled_rules: Vec<String>,
    /// Codes of the convention rules whose findings are warnings (ADR 0161); they do not fail a
    /// check. A rule in no list is an error.
    pub warning_rules: Vec<String>,
    /// Codes of the convention rules whose findings are notes (ADR 0161).
    pub info_rules: Vec<String>,
}

impl Conventions {
    /// The most parameters a constructor may have: `max_constructor_parameters`, or
    /// `max_parameters` when that is `0` (ADR 0159).
    #[must_use]
    pub fn constructor_parameter_limit(&self) -> u32 {
        if self.max_constructor_parameters == 0 {
            self.max_parameters
        } else {
            self.max_constructor_parameters
        }
    }
}

/// Scan behaviour.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scan {
    /// The language a `.h` header is read as: `auto` decides by the files of the project, a
    /// language id fixes it (ADR 0174).
    pub header_language: String,
    /// Folder names that are never scanned, at any depth.
    pub excluded_folders: Vec<String>,
    /// Time limit for parsing one file, in milliseconds.
    pub parse_timeout_ms: u32,
    /// Most threads that analyse files at the same time; 0 means one per core.
    pub max_workers: u32,
    /// Largest total size of the scanned files of one source, in megabytes.
    pub max_source_mb: u32,
    /// Most characters of a signature (for a constant: its declaration with the value); a longer
    /// one is cut and ends with `…`.
    pub max_signature_chars: u32,
    /// Most configuration files a chain of `extends` passes when the aliases of imports are read
    /// (`tsconfig.json`); a longer chain gives no aliases (ADR 0146).
    pub max_tsconfig_depth: u32,
    /// Most symbols a place may reach through the bare name; more and level 1 gives the place up
    /// (`RES-304`, ADR 0084).
    pub max_candidates: u32,
    /// Most memory a scan may add to what the program held when it started, in megabytes; more
    /// and the scan is stopped (`PRJ-503`, ADR 0087).
    pub max_memory_mb: u32,
    /// Most files a scan names when it left them out; the others are only counted.
    pub max_left_out_listed: u32,
    /// Most entries (languages and folders together) that the scope of one project may leave out
    /// (ADR 0102).
    pub max_scope_entries: u32,
    /// Depth down to which the overview of a project's scope lists folders; the project folder is
    /// depth 0.
    pub overview_depth: u32,
    /// Most folders the overview of a project's scope lists; the others are counted.
    pub overview_max_folders: u32,
}

/// Settings and limits of level 2: running indexers and importing their indexes (ADR 0033).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Level2 {
    /// Master switch for running indexers. Only the user config and command line flags can set
    /// it; the project file cannot (ADR 0033, decision 9).
    pub enabled: bool,
    /// Longest time one indexer may run, in seconds.
    pub timeout_seconds: u32,
    /// Most memory one indexer with its child processes may hold, in megabytes.
    pub max_memory_mb: u32,
    /// Most bytes one indexer may write in total (console and output directory).
    pub max_output_bytes: u64,
    /// Largest index file that is read, in bytes.
    pub max_index_bytes: u64,
    /// Smallest share `mapped / (mapped + unmapped)` among the uses of project symbols (symbols
    /// the index defines itself; library symbols are not counted), from 0 to 1.
    pub min_mapped: f64,
    /// Most symbols one index may make level 2 create (ADR 0055); an index that wants more fails
    /// as a whole.
    pub max_created_symbols: u32,
    /// Fewest uses of project symbols an index must hold for a verdict; fewer gives the hint
    /// `RES-305` instead of an error (ADR 0170). 0 turns this off.
    pub min_project_uses: u32,
    /// Smallest share of the lines of code of the project that a language must hold for a failed
    /// import (`RES-302`) to count; below it the hint `RES-305` is given instead (ADR 0254). From
    /// 0 to 1; 0 turns this off.
    pub min_language_share: f64,
    /// Pause in seconds after the console window of the confirmation was opened, during which no
    /// other window is opened for any project (ADR 0071, decision 4a).
    pub confirm_window_cooldown_seconds: u32,
    /// Most level 2 runs at the same time over all projects (ADR 0072).
    pub max_parallel_runs: u32,
    /// Pause in seconds after a run that the browser started has ended, before the same project
    /// may start another one from the browser (ADR 0072).
    pub ui_cooldown_seconds: u32,
    /// Most memory in megabytes per indexer, by the name of the indexer; `0` means the indexer
    /// follows `max_memory_mb` (ADR 0100).
    pub indexer_memory_mb: BTreeMap<String, u32>,
    /// Where the indexers run: as programs of the user or in containers (ADR 0138).
    pub runtime: Runtime,
    /// Places of the compilation database of a C or C++ project, relative to the project folder,
    /// tried before `compile_commands.json` and `build/compile_commands.json` (ADR 0186).
    pub compile_commands: Vec<String>,
}

/// Where level 2 runs its indexers (ADR 0138).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Runtime {
    /// The indexers run as programs of the user, as before.
    #[default]
    Native,
    /// Every indexer runs in a container of Docker or Podman.
    Container,
}

/// The local server (blueprint 10.3).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Server {
    /// TCP port on the loopback address.
    pub port: u16,
}

/// The editor link of the UI (blueprint 15.4, ADR 0028).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Editor {
    /// URL template with the placeholders `{path}` and `{line}`.
    pub url_template: String,
    /// The schemes a template may use.
    pub allowed_schemes: Vec<String>,
}

/// The web UI (blueprint 15.3, ADR 0028).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ui {
    /// Name of the theme used until the user chooses one.
    pub default_theme: String,
    /// Folder with the built UI.
    pub dir: String,
    /// How long a one-time launch code is valid, in seconds.
    pub launch_code_seconds: u32,
    /// How often the projects screen asks for the level 2 state while the confirmation window is
    /// open, in seconds (ADR 0071, decision 3).
    pub level2_poll_seconds: u32,
    /// How long the projects screen keeps asking, in seconds.
    pub level2_poll_max_seconds: u32,
    /// Ids of the languages whose usages the screens mark as an approximation.
    pub approximate_languages: Vec<String>,
}

/// Limits of annotations and alerts (blueprint 14, ADR 0068).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Annotations {
    /// Days a dismissed alert is kept before it is purged.
    pub dismissed_retention_days: u32,
    /// Most characters of the text of an annotation.
    pub max_text_chars: u32,
    /// Most characters of the title of a task.
    pub max_title_chars: u32,
    /// Most characters of the assignee of a task.
    pub max_assignee_chars: u32,
    /// Most characters of the qualified name of the symbol an annotation is put on.
    pub max_name_chars: u32,
    /// Most characters of one parameter type of that symbol.
    pub max_parameter_chars: u32,
    /// Most parameter types of that symbol.
    pub max_parameters: u32,
    /// Rows of a list of annotations or alerts when the caller gives no limit.
    pub default_page_size: u32,
    /// Most rows of one page of such a list.
    pub max_page_size: u32,
}

impl Annotations {
    /// The limits for the texts of annotations.
    #[must_use]
    pub const fn limits(&self) -> AnnotationLimits {
        AnnotationLimits {
            max_text_chars: self.max_text_chars,
            max_title_chars: self.max_title_chars,
        }
    }
}

/// Syntax fingerprints (blueprint 10.4).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Similarity {
    /// Number of syntax tokens per hashed n-gram.
    pub ngram_size: u32,
    /// Number of consecutive n-grams per winnowing window.
    pub window_size: u32,
    /// Functions with fewer syntax tokens get no fingerprints.
    pub min_tokens: u32,
}

impl Similarity {
    /// The winnowing parameters of this section.
    ///
    /// # Errors
    /// [`ModelError::NotPositive`] if a value is zero; a resolved [`Config`] never is.
    pub fn fingerprint_params(&self) -> Result<FingerprintParams, ModelError> {
        FingerprintParams::new(widen(self.ngram_size), widen(self.window_size))
    }
}

fn widen(value: u32) -> usize {
    usize::try_from(value).unwrap_or(usize::MAX)
}

/// The HTML export of a project (blueprint 15, ADR 0090).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Export {
    /// Most references a project may have to be exported. The page holds every reference once
    /// more per direction, so a larger project gives a file of hundreds of megabytes that no
    /// browser opens; the export is refused with `EXP-502` instead.
    pub max_references: u32,
}

/// The explanation of code in the Explorer (ADR 0158).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Explain {
    /// The flow diagram.
    pub flow: ExplainFlow,
    /// The explanation by an AI provider (ADR 0187).
    pub ai: ExplainAi,
}

/// The flow diagram of a symbol (ADR 0158).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExplainFlow {
    /// Most nodes a diagram shows unfolded; a symbol with more is shown with the inner branches
    /// folded.
    pub max_nodes: u32,
}

pub use crate::ports::{AiProvider, ExplainAi};

/// The comparison of two scans and the change view (ADR 0097).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Compare {
    /// Most symbols one list of a comparison holds; the answer says when it is cut.
    pub max_symbols: u32,
    /// Most usages listed per symbol whose usages a change can break.
    pub max_usages: u32,
    /// Most lines per side that the comparison of two symbols compares line by line (ADR 0154).
    pub max_lines: u32,
    /// From how many direct callers a changed symbol counts as widely used (ADR 0291).
    pub risk_many_callers: u32,
    /// How many soft reasons make a changed symbol medium (ADR 0291).
    pub risk_soft_for_medium: u32,
    /// Smallest move of the cyclomatic complexity that counts as worse or better (ADR 0114).
    pub metric_min_cc: u32,
    /// Smallest move of the maintainability index, in points, that counts.
    pub metric_min_mi: u32,
    /// Smallest move of the efferent coupling that counts.
    pub metric_min_ce: u32,
    /// Smallest move of the instability, in thousandths, that counts.
    pub metric_min_instability: u32,
    /// Growth in lines from which an object is marked as grown a lot; lines are never worse alone.
    pub metric_loc_growth: u32,
    /// Most files of the tree of a base commit that is written into the work folder (ADR 0305). A larger tree stops the base scan with CMP-405.
    pub base_scan_max_files: u32,
    /// Most entries (files and folders) of the tree of a base commit that are read before it is written (ADR 0305); a larger tree stops the base scan with CMP-405.
    pub base_scan_max_entries: u32,
    /// Most bytes of the whole tree of a base commit (ADR 0305). The free disk space must be at least twice this value before anything is written.
    pub base_scan_max_bytes: u64,
    /// Most bytes of one file of a base commit (ADR 0305); a larger file stops the base scan with CMP-405.
    pub base_scan_max_file_bytes: u64,
    /// Deepest folder level of the tree of a base commit (ADR 0305).
    pub base_scan_max_depth: u32,
    /// Most seconds the tree of a base commit may take to be written (ADR 0305).
    pub base_scan_max_seconds: u32,
    /// How many base scans may start per project and hour (ADR 0305).
    pub base_scan_per_hour: u32,
    /// Most seconds the fetch of a base commit that the clone does not have may take (ADR 0305).
    pub base_fetch_seconds: u32,
    /// Most bytes the fetch of a base commit may load (ADR 0305).
    pub base_fetch_max_bytes: u64,
    /// How many snapshots of base scans a project keeps; at least 1 (ADR 0305).
    pub base_snapshots_kept: u32,
}

/// The area "Work in progress": branches and folders that an agent works on (ADR 0315).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Work {
    /// Switches the area "Work in progress" on: only then the menu entry shows and branches are polled (ADR 0315).
    pub enabled: bool,
    /// Seconds between two polls of the remote for new tips of followed branches; at least 15 (ADR 0315).
    pub poll_seconds: u32,
    /// Most refs a remote may offer in one poll; more fails the poll (ADR 0315).
    pub max_refs: u32,
    /// Most bytes of the list of refs of one poll; more fails the poll (ADR 0315).
    pub max_ref_list_bytes: u64,
    /// Depth of the shallow fetch of a branch tip; at most 200 (ADR 0315).
    pub fetch_depth: u32,
    /// Most bytes the fetch of a branch tip may load (ADR 0315).
    pub fetch_max_bytes: u64,
    /// Most seconds the fetch of a branch tip may take (ADR 0315).
    pub fetch_seconds: u32,
    /// How many branches are followed per project (ADR 0315).
    pub max_branches: u32,
    /// How many work states are scanned per project and hour (ADR 0315).
    pub scans_per_hour: u32,
    /// How many polls run at the same time on this machine (ADR 0315).
    pub machine_polls_parallel: u32,
    /// How many work states are scanned per hour on this machine, over all projects (ADR 0315).
    pub machine_scans_per_hour: u32,
    /// How many states of one work are kept; at least 1 (ADR 0315).
    pub states_kept: u32,
    /// Days the states of a work are kept after it was merged or dropped (ADR 0315).
    pub keep_days_after_merge: u32,
    /// Largest task file of a branch that is read, in bytes (ADR 0315).
    pub task_file_bytes: u64,
    /// Most characters of a foreign name in the text to copy for an agent (ADR 0315).
    pub copy_name_chars: u32,
    /// Most characters of a plan that an agent hands in (ADR 0317).
    pub plan_chars: u32,
    /// Most plans an agent may hand in per work and hour (ADR 0317).
    pub plan_writes_per_hour: u32,
    /// Most objections listed in the text to copy (ADR 0315).
    pub copy_items: u32,
    /// Most characters of the whole text to copy (ADR 0315).
    pub copy_chars: u32,
    /// How many steps of callees count for "environment changed" of a checked item (ADR 0315).
    pub env_depth: u32,
    /// Folders under which a folder source may lie; empty means no folder source (ADR 0315).
    pub folder_roots: Vec<String>,
}

/// The picture of the dependency map (blueprint 15, screen 3), in layout units.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Graph {
    /// Width of the box of one layer.
    pub node_width: u32,
    /// Height of the box of one layer.
    pub node_height: u32,
    /// Vertical space between two rows.
    pub rank_gap: u32,
    /// Horizontal space between two boxes of a row.
    pub node_gap: u32,
    /// Most sweeps against crossing edges.
    pub sweeps: u32,
    /// Number of passes that move the boxes towards their neighbours.
    pub placement_passes: u32,
    /// Most boxes in one line of a row; a longer row wraps into several lines, so that a project
    /// with hundreds of namespaces stays readable.
    pub row_boxes: u32,
    /// Fewest places that use a module for it to count as a risk (ADR 0108).
    pub risk_min_incoming: u32,
    /// How much less stable, in thousandths, the module a risky module depends on must be.
    pub risk_instability_gap: u32,
    /// Most risks the module map lists.
    pub risk_max: u32,
    /// Most modules the module map draws and lists.
    pub max_modules: u32,
    /// Most files the file level of the matrix and the bundled view draws (ADR 0193).
    pub max_files: u32,
    /// Most places of one dependency between modules that are listed.
    pub max_places: u32,
    /// Most layers that a suggestion from the dependencies proposes (ADR 0145).
    pub suggest_max_layers: u32,
}

impl Graph {
    /// The size of one box.
    #[must_use]
    pub const fn node_size(&self) -> NodeSize {
        NodeSize {
            width: self.node_width,
            height: self.node_height,
        }
    }

    /// The limits of a risky module (ADR 0108).
    #[must_use]
    pub fn risk_limits(&self) -> RiskLimits {
        RiskLimits {
            min_incoming: self.risk_min_incoming,
            instability_gap: self.risk_instability_gap,
            max_risks: usize::try_from(self.risk_max).unwrap_or(usize::MAX),
        }
    }

    /// The spacing and effort of the layout.
    #[must_use]
    pub const fn layout_params(&self) -> LayoutParams {
        LayoutParams {
            rank_gap: self.rank_gap,
            node_gap: self.node_gap,
            sweeps: self.sweeps,
            placement_passes: self.placement_passes,
        }
    }
}

impl Level2 {
    /// The limits of the import of an index.
    #[must_use]
    pub const fn import_limits(&self) -> ImportLimits {
        ImportLimits {
            max_index_bytes: self.max_index_bytes,
            min_mapped: self.min_mapped,
            min_project_uses: self.min_project_uses,
            min_language_share: self.min_language_share,
            max_created_symbols: self.max_created_symbols,
        }
    }

    /// The limits of one run of any indexer: the global memory limit.
    #[must_use]
    pub fn limits(&self) -> IndexLimits {
        self.limits_of(NO_INDEXER)
    }

    /// The limits of one run of the indexer called `indexer`: its own memory limit if
    /// `indexer_memory_mb` sets one, else the global one (ADR 0100).
    #[must_use]
    pub fn limits_of(&self, indexer: &str) -> IndexLimits {
        let own = self
            .indexer_memory_mb
            .get(indexer)
            .copied()
            .filter(|megabytes| *megabytes != MEMORY_FOLLOWS_GLOBAL);
        IndexLimits {
            timeout: Duration::from_secs(u64::from(self.timeout_seconds)),
            max_memory_bytes: u64::from(own.unwrap_or(self.max_memory_mb))
                .saturating_mul(BYTES_PER_MIB),
            max_output_bytes: self.max_output_bytes,
        }
    }
}
