//! The settings the UI saves in the data folder (ADR 0103, ADR 0118): the memory limit per indexer
//! and the numbers, switches, lists and choices of the tables that `UI_EDIT_*_TABLES` name.
//!
//! They sit in one small file beside the preferences. The configuration reads the file as a layer
//! between the user file and the project file (`LayerSource::Ui`), so a value saved here wins over
//! the user file and loses against a `--set` flag. The file is read again at every start; a file
//! that is missing, too large or not valid is the same as no settings, and a name or value that
//! the configuration would refuse is dropped, so that no file can keep the program from starting.
//! The commands that write the file are in `ui_commands`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use codeskimr_application::config::{Config, ConfigLayer, LayerSource, MAX_INDEXER_MEMORY_MB};
use serde::{Deserialize, Serialize};

use crate::consts::{
    EDIT_NOW, EDIT_SCAN, EDIT_START, HEADER_LANGUAGE_CHOICES, UI_EDIT_CHOICE_KEYS,
    UI_EDIT_LEVEL2_KEYS, UI_EDIT_LEVEL2_START_KEYS, UI_EDIT_LIST_KEYS, UI_EDIT_LOCKED_KEYS,
    UI_EDIT_NOW_TABLES, UI_EDIT_SCAN_TABLES, UI_EDIT_START_TABLES, UI_KEY_SEPARATOR,
    UI_LAYER_ASSIGN, UI_LAYER_HEADER, UI_LAYER_NEWLINE, UI_LAYER_TABLE, UI_LIST_MAX_ENTRIES,
    UI_LIST_MAX_ENTRY_CHARS, UI_SETTINGS_FILE, UI_SETTINGS_MAX_BYTES, UI_TEXT_LIST_KEY,
};

/// A value the UI saves for a setting: a switch, a number, a list of texts or one word of a choice.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UiValue {
    /// A switch.
    Bool(bool),
    /// A whole number.
    Int(i64),
    /// A number with a fraction.
    Float(f64),
    /// A list of texts.
    List(Vec<String>),
    /// One word out of a fixed set.
    Text(String),
}

/// The kind of value a setting holds, from its default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Bool,
    Int,
    Float,
    List,
    /// A list of texts of which the empty text is a valid entry (`conventions.allowed_strings`,
    /// ADR 0246).
    TextList,
    /// One of these words.
    Choice(&'static [&'static str]),
}

/// When a saved value counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Applies {
    /// Every scan, check and export reads the files again, so it counts from the next one.
    Scan,
    /// The running program reads the value again at every use, so it counts at once.
    Now,
    /// The running program read the value when it started, so it counts from the next start.
    Start,
}

impl Applies {
    /// The word `settings.effective` uses for it.
    #[must_use]
    pub const fn edit_word(self) -> &'static str {
        match self {
            Self::Scan => EDIT_SCAN,
            Self::Start => EDIT_START,
            Self::Now => EDIT_NOW,
        }
    }
}

impl Kind {
    /// The kind of a default written as TOML text; `None` for text, lists and tables.
    fn of(text: &str) -> Option<Self> {
        if text.parse::<bool>().is_ok() {
            Some(Self::Bool)
        } else if text.parse::<i64>().is_ok() {
            Some(Self::Int)
        } else if text.parse::<f64>().is_ok_and(f64::is_finite) {
            Some(Self::Float)
        } else {
            None
        }
    }

    /// The value in the form this kind keeps, or `None` if it does not fit.
    fn fit(self, value: UiValue) -> Option<UiValue> {
        match (self, value) {
            (Self::Bool, value @ UiValue::Bool(_)) | (Self::Int, value @ UiValue::Int(_)) => {
                Some(value)
            }
            (Self::Float, value @ UiValue::Float(number)) => number.is_finite().then_some(value),
            #[allow(clippy::cast_precision_loss)]
            (Self::Float, UiValue::Int(number)) => Some(UiValue::Float(number as f64)),
            (Self::List, UiValue::List(entries)) => fit_list(entries, false),
            (Self::TextList, UiValue::List(entries)) => fit_list(entries, true),
            (Self::Choice(words), UiValue::Text(word)) => words
                .contains(&word.as_str())
                .then_some(UiValue::Text(word)),
            _ => None,
        }
    }
}

/// The list without repeats and, unless `keep_empty`, without empty entries; `None` if it is too
/// long or an entry is.
fn fit_list(entries: Vec<String>, keep_empty: bool) -> Option<UiValue> {
    let mut kept: Vec<String> = Vec::new();
    for entry in entries {
        let text = entry.trim().to_owned();
        if text.chars().count() > UI_LIST_MAX_ENTRY_CHARS {
            return None;
        }
        if (keep_empty || !text.is_empty()) && !kept.contains(&text) {
            kept.push(text);
        }
    }
    (kept.len() <= UI_LIST_MAX_ENTRIES).then_some(UiValue::List(kept))
}

impl UiValue {
    /// The value as TOML text.
    fn toml_text(&self) -> String {
        match self {
            Self::Bool(flag) => flag.to_string(),
            Self::Int(number) => number.to_string(),
            Self::Float(number) => format!("{number:?}"),
            // A JSON array of strings is also a TOML array of basic strings.
            Self::List(entries) => serde_json::to_string(entries).unwrap_or_default(),
            // A JSON string is also a TOML basic string.
            Self::Text(word) => serde_json::to_string(word).unwrap_or_default(),
        }
    }
}

/// How the UI may change one setting: the kind of its value and when the change counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Editable {
    kind: Kind,
    /// When a saved value counts.
    pub applies: Applies,
}

/// The words the UI offers for `key`, if it is a choice.
fn choices_of(key: &str) -> Option<&'static [&'static str]> {
    UI_EDIT_CHOICE_KEYS
        .contains(&key)
        .then_some(HEADER_LANGUAGE_CHOICES.as_slice())
}

/// Whether the UI may save a value for `key`, and how. Only numbers and switches of the tables the
/// constants name, the lists of `UI_EDIT_LIST_KEYS` and the choices of `UI_EDIT_CHOICE_KEYS`; everything else (the switch of level 2, the port, the editor link, folders and
/// texts) stays with the configuration file.
#[must_use]
pub fn editable(key: &str) -> Option<Editable> {
    if UI_EDIT_LOCKED_KEYS.contains(&key) {
        return None;
    }
    let table = key.split(UI_KEY_SEPARATOR).next()?;
    let applies = if UI_EDIT_NOW_TABLES.contains(&table) {
        Applies::Now
    } else if UI_EDIT_SCAN_TABLES.contains(&table) || UI_EDIT_LEVEL2_KEYS.contains(&key) {
        Applies::Scan
    } else if UI_EDIT_START_TABLES.contains(&table) || UI_EDIT_LEVEL2_START_KEYS.contains(&key) {
        Applies::Start
    } else {
        return None;
    };
    let default = Config::effective(&[])
        .ok()?
        .into_iter()
        .find(|setting| setting.key == key)?;
    let kind = if let Some(words) = choices_of(key) {
        Kind::Choice(words)
    } else if key == UI_TEXT_LIST_KEY {
        Kind::TextList
    } else if UI_EDIT_LIST_KEYS.contains(&key) {
        Kind::List
    } else {
        Kind::of(&default.value)?
    };
    Some(Editable { kind, applies })
}

impl Editable {
    /// The value in the form of this setting, or `None` if its kind does not fit.
    #[must_use]
    pub fn fit(self, value: UiValue) -> Option<UiValue> {
        self.kind.fit(value)
    }
}

/// What the UI has saved: the memory limit in megabytes per indexer, by the name of the indexer
/// (`0` means the indexer follows `level2.max_memory_mb`), and the other values by the dotted key
/// of the setting. An entry that is not in a map has no saved value.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct UiSettings {
    /// Memory limit per indexer in megabytes.
    pub indexer_memory_mb: BTreeMap<String, u32>,
    /// Saved values of the settings the UI may change, by dotted key.
    pub values: BTreeMap<String, UiValue>,
}

/// The names of the indexers the configuration knows, from its defaults.
pub fn known_indexers() -> Vec<String> {
    Config::defaults()
        .map(|config| config.level2.indexer_memory_mb.into_keys().collect())
        .unwrap_or_default()
}

impl UiSettings {
    /// Keeps only what the configuration would accept: a known indexer and a value in range.
    fn sanitized(mut self) -> Self {
        let known = known_indexers();
        self.indexer_memory_mb
            .retain(|name, megabytes| known.contains(name) && *megabytes <= MAX_INDEXER_MEMORY_MB);
        self.values = std::mem::take(&mut self.values)
            .into_iter()
            .filter_map(|(key, value)| {
                let fitted = editable(&key)?.fit(value)?;
                Some((key, fitted))
            })
            .collect();
        self
    }

    /// Whether nothing is saved.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.indexer_memory_mb.is_empty() && self.values.is_empty()
    }

    /// The text of the configuration layer these settings make.
    fn layer_text(&self) -> String {
        let memory = self
            .indexer_memory_mb
            .iter()
            .map(|(name, megabytes)| format!("{name}{UI_LAYER_ASSIGN}{megabytes}"));
        let mut tables: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        for (key, value) in &self.values {
            if let Some((table, name)) = key.rsplit_once(UI_KEY_SEPARATOR) {
                tables
                    .entry(table)
                    .or_default()
                    .push(format!("{name}{UI_LAYER_ASSIGN}{}", value.toml_text()));
            }
        }
        let mut lines = vec![UI_LAYER_HEADER.to_owned()];
        lines.extend(memory);
        for (table, entries) in tables {
            lines.push(format!("{}{table}{}", UI_LAYER_TABLE.0, UI_LAYER_TABLE.1));
            lines.extend(entries);
        }
        lines.join(UI_LAYER_NEWLINE)
    }

    /// The configuration layer these settings make; `None` if nothing is saved or the
    /// configuration would not read it.
    #[must_use]
    pub fn to_layer(&self) -> Option<ConfigLayer> {
        if self.is_empty() {
            return None;
        }
        ConfigLayer::parse(LayerSource::Ui, &self.layer_text()).ok()
    }

    /// The text that is written to the file; `None` if the settings cannot be turned into text.
    pub fn to_file_text(&self) -> Option<String> {
        serde_json::to_string(self).ok()
    }
}

/// The file of the saved settings in the data folder.
#[derive(Debug, Clone)]
pub struct UiSettingsFile {
    path: PathBuf,
}

impl UiSettingsFile {
    /// The file of the installation whose data folder is `data_dir`.
    #[must_use]
    pub fn in_dir(data_dir: &Path) -> Self {
        Self {
            path: data_dir.join(UI_SETTINGS_FILE),
        }
    }

    /// Where the file is.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The saved settings; none if there is no usable file.
    #[must_use]
    pub fn read(&self) -> UiSettings {
        let usable = fs::symlink_metadata(&self.path)
            .is_ok_and(|meta| meta.is_file() && meta.len() <= UI_SETTINGS_MAX_BYTES);
        usable
            .then(|| fs::read_to_string(&self.path).ok())
            .flatten()
            .and_then(|text| serde_json::from_str::<UiSettings>(&text).ok())
            .map(UiSettings::sanitized)
            .unwrap_or_default()
    }

    /// The configuration layer of the saved settings; none if nothing is saved.
    #[must_use]
    pub fn layer(&self) -> Option<ConfigLayer> {
        self.read().to_layer()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The empty text is a valid entry of the allowed texts only (ADR 0246).
    #[test]
    fn only_the_list_of_allowed_texts_keeps_the_empty_entry() {
        let list = || UiValue::List(vec![String::new(), "/".to_owned(), "/".to_owned()]);
        let fit = |key: &str| editable(key).unwrap().fit(list());
        let kept = UiValue::List(vec![String::new(), "/".to_owned()]);
        assert_eq!(fit("conventions.allowed_strings"), Some(kept));
        let dropped = UiValue::List(vec!["/".to_owned()]);
        assert_eq!(fit("conventions.test_folders"), Some(dropped));
    }

    /// The settings of the AI explanation decide whether source text leaves the machine, so none of
    /// them can be saved through the dialog or `ui_settings.set_value` (ADR 0187).
    #[test]
    fn no_setting_of_the_ai_explanation_is_editable() {
        let keys: Vec<_> = Config::effective(&[])
            .unwrap()
            .into_iter()
            .filter(|setting| setting.key.starts_with("explain.ai."))
            .collect();
        assert!(keys.len() >= 8);
        for setting in keys {
            assert!(editable(&setting.key).is_none(), "{}", setting.key);
        }
    }

    /// Every key the dialog can change has an explanation in both languages and an entry in the
    /// table of the web UI that points to it (ADR 0118): a missing one would show nothing.
    #[test]
    fn every_editable_key_has_an_explanation_in_both_languages() {
        let texts = [
            include_str!("../../../locales/en/parameters.ftl"),
            include_str!("../../../locales/de/parameters.ftl"),
        ];
        let table = include_str!("../../../web/src/features/settings/consts.ts");
        for setting in Config::effective(&[]).unwrap() {
            if editable(&setting.key).is_none() {
                continue;
            }
            let name = setting.key.replace(['.', '_'], "-");
            for text in texts {
                assert!(
                    text.contains(&format!("\nparameter-{name} = ")),
                    "no text for {}",
                    setting.key
                );
            }
            let entry = format!("  \"{}\":", setting.key);
            assert!(table.contains(&entry), "no table entry for {}", setting.key);
        }
    }

    /// The protective limits the UI lifts for the owner (ADR 0118): a new one in an editable table
    /// must be a deliberate decision, so this list has to change with it.
    #[test]
    fn the_editable_protective_limits_are_a_decided_list() {
        let mut found: Vec<String> = Config::effective(&[])
            .unwrap()
            .into_iter()
            .map(|setting| setting.key)
            .filter(|key| editable(key).is_some())
            .filter(|key| {
                key.starts_with("export.")
                    || key.starts_with("scan.max_")
                    || key.starts_with("scan.parse_timeout")
            })
            .collect();
        found.sort();
        assert_eq!(
            found,
            [
                "export.max_references",
                "scan.max_candidates",
                "scan.max_left_out_listed",
                "scan.max_memory_mb",
                "scan.max_scope_entries",
                "scan.max_signature_chars",
                "scan.max_source_mb",
                "scan.max_tsconfig_depth",
                "scan.max_workers",
                "scan.parse_timeout_ms",
            ]
        );
    }

    fn saved(entries: &[(&str, u32)]) -> UiSettings {
        UiSettings {
            indexer_memory_mb: entries
                .iter()
                .map(|(name, megabytes)| ((*name).to_owned(), *megabytes))
                .collect(),
            values: BTreeMap::new(),
        }
    }

    fn with_values(entries: &[(&str, UiValue)]) -> UiSettings {
        UiSettings {
            values: entries
                .iter()
                .map(|(key, value)| ((*key).to_owned(), value.clone()))
                .collect(),
            ..UiSettings::default()
        }
    }

    #[test]
    fn nothing_stored_means_no_settings_and_no_layer() {
        let dir = tempfile::tempdir().unwrap();
        let file = UiSettingsFile::in_dir(dir.path());
        assert_eq!(file.read(), UiSettings::default());
        assert!(file.layer().is_none());
    }

    #[test]
    fn what_is_stored_makes_a_layer_the_configuration_accepts() {
        let dir = tempfile::tempdir().unwrap();
        let file = UiSettingsFile::in_dir(dir.path());
        let settings = saved(&[("scip-typescript", 8192), ("scip-java", 0)]);
        fs::write(file.path(), settings.to_file_text().unwrap()).unwrap();
        assert_eq!(file.read(), settings);
        let layer = file.layer().unwrap();
        assert_eq!(layer.source(), LayerSource::Ui);
        let config = Config::resolve(&[layer]).unwrap();
        assert_eq!(config.level2.indexer_memory_mb["scip-typescript"], 8192);
    }

    #[test]
    fn a_damaged_foreign_or_out_of_range_file_never_reaches_the_configuration() {
        let dir = tempfile::tempdir().unwrap();
        let file = UiSettingsFile::in_dir(dir.path());
        for content in [
            "not json",
            "{\"other\":1}",
            "{\"indexer_memory_mb\":{\"made-up\":5}}",
            "{\"indexer_memory_mb\":{\"scip-java\":4294967295}}",
            "{\"indexer_memory_mb\":{\"scip-java\":-1}}",
        ] {
            fs::write(file.path(), content).unwrap();
            assert_eq!(file.read(), UiSettings::default(), "{content}");
            assert!(file.layer().is_none(), "{content}");
        }
        fs::write(file.path(), "x".repeat(10_000)).unwrap();
        assert_eq!(file.read(), UiSettings::default());
    }

    #[test]
    fn one_good_value_survives_next_to_a_bad_one() {
        let dir = tempfile::tempdir().unwrap();
        let file = UiSettingsFile::in_dir(dir.path());
        fs::write(
            file.path(),
            "{\"indexer_memory_mb\":{\"scip-java\":2048,\"made-up\":5}}",
        )
        .unwrap();
        assert_eq!(file.read(), saved(&[("scip-java", 2048)]));
    }

    #[test]
    fn numbers_and_switches_of_the_open_tables_make_a_layer() {
        let settings = with_values(&[
            ("scan.max_workers", UiValue::Int(4)),
            ("metrics.instability_stable_max", UiValue::Float(0.4)),
            ("conventions.max_parameters", UiValue::Int(6)),
        ]);
        let config = Config::resolve(&[settings.to_layer().unwrap()]).unwrap();
        assert_eq!(config.scan.max_workers, 4);
        assert_eq!(config.conventions.max_parameters, 6);
    }

    #[test]
    fn a_whole_number_for_a_fractional_setting_is_kept_as_a_fraction() {
        let dir = tempfile::tempdir().unwrap();
        let file = UiSettingsFile::in_dir(dir.path());
        let settings = with_values(&[("metrics.instability_stable_max", UiValue::Int(1))]);
        fs::write(file.path(), settings.to_file_text().unwrap()).unwrap();
        assert_eq!(
            file.read().values["metrics.instability_stable_max"],
            UiValue::Float(1.0)
        );
        assert!(file.layer().is_some());
    }

    #[test]
    fn only_the_open_tables_and_matching_kinds_are_kept() {
        let dir = tempfile::tempdir().unwrap();
        let file = UiSettingsFile::in_dir(dir.path());
        let settings = with_values(&[
            ("level2.enabled", UiValue::Bool(true)),
            ("server.port", UiValue::Int(1)),
            ("scan.excluded_folders", UiValue::Int(1)),
            ("scan.max_workers", UiValue::Bool(true)),
            ("scan.nothing_like_it", UiValue::Int(1)),
            ("scan.parse_timeout_ms", UiValue::Int(8000)),
        ]);
        fs::write(file.path(), settings.to_file_text().unwrap()).unwrap();
        assert_eq!(
            file.read(),
            with_values(&[("scan.parse_timeout_ms", UiValue::Int(8000))])
        );
    }

    #[test]
    fn the_header_language_is_a_choice_of_three_words() {
        let allowed = editable("scan.header_language").unwrap();
        assert_eq!(allowed.applies, Applies::Scan);
        for word in ["auto", "c", "cpp"] {
            let value = UiValue::Text(word.to_owned());
            assert_eq!(allowed.fit(value.clone()), Some(value));
        }
        for refused in [
            UiValue::Text("rust".to_owned()),
            UiValue::Text("C++".to_owned()),
            UiValue::Int(1),
        ] {
            assert_eq!(allowed.fit(refused), None);
        }
    }

    #[test]
    fn a_saved_header_language_reaches_the_configuration() {
        let dir = tempfile::tempdir().unwrap();
        let file = UiSettingsFile::in_dir(dir.path());
        let settings = with_values(&[("scan.header_language", UiValue::Text("cpp".to_owned()))]);
        fs::write(file.path(), settings.to_file_text().unwrap()).unwrap();
        let config = Config::resolve(&[file.layer().unwrap()]).unwrap();
        assert_eq!(config.scan.header_language, "cpp");
    }

    #[test]
    fn a_header_language_that_is_no_choice_is_dropped_from_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let file = UiSettingsFile::in_dir(dir.path());
        let settings = with_values(&[("scan.header_language", UiValue::Text("rust".to_owned()))]);
        fs::write(file.path(), settings.to_file_text().unwrap()).unwrap();
        assert!(file.read().is_empty());
    }

    #[test]
    fn a_setting_says_when_a_saved_value_counts() {
        assert_eq!(editable("scan.max_workers").unwrap().applies, Applies::Scan);
        assert_eq!(editable("mcp.max_limit").unwrap().applies, Applies::Start);
        assert_eq!(
            editable("explain.flow.max_nodes").unwrap().applies,
            Applies::Start
        );
        for key in ["mcp_log.keep_days", "mcp_log.keep_count", "mcp_log.keep_mb"] {
            assert_eq!(editable(key).unwrap().applies, Applies::Now, "{key}");
        }
        assert!(editable("level2.enabled").is_none());
        assert_eq!(
            editable("level2.min_mapped").unwrap().applies,
            Applies::Scan
        );
        assert_eq!(
            editable("level2.max_parallel_runs").unwrap().applies,
            Applies::Start
        );
        assert_eq!(
            editable("budgets.cold_start_ms").unwrap().applies,
            Applies::Start
        );
        for locked in [
            "level2.confirm_window_cooldown_seconds",
            "level2.ui_cooldown_seconds",
        ] {
            assert!(editable(locked).is_none(), "{locked} must stay locked");
        }
        assert!(
            editable("level2.runtime").is_none(),
            "level2.runtime must stay locked"
        );
        assert!(editable("editor.url_template").is_none());
        assert!(editable("ui.default_theme").is_none());
    }
}
