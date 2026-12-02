//! Writes the settings of the convention checks into the text of a project file (ADR 0134):
//! everything but the `[conventions]` table stays as it is, the table is written anew at the end.

use serde::Serialize;
use toml::{Table, Value};

use super::ConfigLayer;
use super::consts::{CONVENTIONS_TABLE_HEADER, keys};
use super::error::{ConfigError, LayerSource, Violation};
use super::layer_file::{opens_table, rewrite_with, without_tables_where};

/// One setting of the `conventions` table: the key without its table name, and the value, or
/// `None` to take the key out so the default counts again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConventionChange {
    /// The key, such as `max_parameters`.
    pub key: String,
    /// The new value; `None` removes the key.
    pub value: Option<ConventionValue>,
}

/// A value of the `conventions` table: a limit or a list of texts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConventionValue {
    /// A limit, such as `max_parameters`.
    Number(u32),
    /// A list of texts, such as `disabled_rules`.
    List(Vec<String>),
}

impl From<&ConventionValue> for Value {
    fn from(value: &ConventionValue) -> Self {
        match value {
            ConventionValue::Number(number) => Self::Integer(i64::from(*number)),
            ConventionValue::List(list) => {
                Self::Array(list.iter().cloned().map(Self::String).collect())
            }
        }
    }
}

/// The shape of the written table.
#[derive(Serialize)]
struct Written<'a> {
    conventions: &'a Table,
}

/// Whether a header line opens `[conventions]`; a table that only starts with the same letters,
/// such as `[conventions_notes]`, is not meant.
fn is_conventions_header(head: &str) -> bool {
    opens_table(head, &[CONVENTIONS_TABLE_HEADER])
}

/// The table `conventions` of `text`; empty if the file has none.
///
/// # Errors
/// - `CFG-102` if `text` is not TOML, `CFG-101` if `conventions` is not a table.
fn existing(text: &str) -> Result<Table, ConfigError> {
    let layer = ConfigLayer::parse(LayerSource::Project, text)?;
    match layer.table().get(keys::CONVENTIONS) {
        None => Ok(Table::new()),
        Some(Value::Table(table)) => Ok(table.clone()),
        Some(_) => Err(ConfigError::OutOfRange {
            key: keys::CONVENTIONS,
            violation: Violation::MustBeConventionsTable,
        }),
    }
}

/// The text of a project file with `changes` applied to its `[conventions]` table. The rest of
/// the file stays; the table is written anew at the end, so comments inside it are lost. The
/// result must be a valid project file.
///
/// # Errors
/// - `CFG-102` if `text` is not valid TOML (the file is then left alone).
/// - `CFG-101` if a value is not valid, or the table is not one.
pub fn with_conventions(text: &str, changes: &[ConventionChange]) -> Result<String, ConfigError> {
    let mut table = existing(text)?;
    for change in changes {
        match &change.value {
            Some(value) => table.insert(change.key.clone(), value.into()),
            None => table.remove(&change.key),
        };
    }
    let block = if table.is_empty() {
        String::new()
    } else {
        toml::to_string(&Written {
            conventions: &table,
        })
        .map_err(|_| ConfigError::OutOfRange {
            key: keys::CONVENTIONS,
            violation: Violation::MustBeConventionsTable,
        })?
    };
    let kept = without_tables_where(text, is_conventions_header);
    rewrite_with(text, &kept, &block)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    fn set(key: &str, value: ConventionValue) -> ConventionChange {
        ConventionChange {
            key: key.to_owned(),
            value: Some(value),
        }
    }

    fn number(value: u32) -> ConventionValue {
        ConventionValue::Number(value)
    }

    fn list(code: &str) -> ConventionValue {
        ConventionValue::List(vec![code.to_owned()])
    }

    fn read(text: &str) -> Config {
        let layer = ConfigLayer::parse(LayerSource::Project, text).unwrap();
        Config::resolve(&[layer]).unwrap()
    }

    #[test]
    fn a_value_is_written_at_the_end_and_the_rest_stays() {
        let text = "# mine\n[keys]\nmax_files = 7\n";
        let written = with_conventions(text, &[set("max_parameters", number(4))]).unwrap();
        assert!(written.starts_with("# mine\n[keys]\nmax_files = 7\n\n[conventions]\n"));
        assert_eq!(read(&written).conventions.max_parameters, 4);
    }

    #[test]
    fn other_keys_of_the_table_stay_and_none_takes_a_key_out() {
        let text =
            "[conventions]\nmax_parameters = 4\nduplicate_min_lines = 9\n\n[keys]\nmax_files = 7\n";
        let drop = ConventionChange {
            key: "max_parameters".to_owned(),
            value: None,
        };
        let written = with_conventions(text, &[drop]).unwrap();
        let config = read(&written);
        assert_eq!(config.conventions.duplicate_min_lines, 9);
        assert_eq!(config.conventions.max_parameters, 5);
        assert!(written.contains("[keys]\nmax_files = 7"));
    }

    #[test]
    fn the_last_key_leaves_no_empty_table_and_only_the_exact_header_matches() {
        let text = "[conventions]\nmax_parameters = 4\n\n[keys]\nmax_files = 7\n";
        let drop = ConventionChange {
            key: "max_parameters".to_owned(),
            value: None,
        };
        let written = with_conventions(text, &[drop]).unwrap();
        assert!(!written.contains("[conventions]"));
        assert!(written.contains("[keys]"));
        assert!(is_conventions_header("[conventions]"));
        assert!(!is_conventions_header("[conventions_notes]"));
    }

    #[test]
    fn invalid_values_and_broken_files_are_refused() {
        let bad = set("max_parameters", number(0));
        assert!(with_conventions("", &[bad]).is_err());
        let off = set("disabled_rules", list("CHK-103"));
        assert!(with_conventions("", &[off]).is_err());
        assert!(with_conventions("[scan", &[]).is_err());
    }

    #[test]
    fn a_rule_can_be_switched_off() {
        let off = set("disabled_rules", list("CHK-106"));
        let written = with_conventions("", &[off]).unwrap();
        assert_eq!(read(&written).conventions.disabled_rules, ["CHK-106"]);
    }

    #[test]
    fn a_severity_list_names_rules_and_no_rule_twice() {
        let resolve = |text: &str| {
            let layer = ConfigLayer::parse(LayerSource::Project, text).unwrap();
            Config::resolve(&[layer])
        };
        let ok =
            resolve("[conventions]\nwarning_rules = [\"CHK-103\"]\ninfo_rules = [\"CHK-106\"]\n");
        assert_eq!(ok.unwrap().conventions.warning_rules, ["CHK-103"]);
        for text in [
            "[conventions]\nwarning_rules = [\"CHK-999\"]\n",
            "[conventions]\ninfo_rules = [\"CHK-107\"]\n",
            "[conventions]\nwarning_rules = [\"CHK-101\"]\ninfo_rules = [\"CHK-101\"]\n",
        ] {
            assert!(resolve(text).is_err(), "{text}");
        }
    }
}
