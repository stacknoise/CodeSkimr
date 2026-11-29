//! Writes the bridge rules into the text of a project file (ADR 0126): everything but the
//! `bridges` tables stays as it is, the tables are written anew at the end.

use serde::Serialize;

use super::bridges::BridgeRule;
use super::consts::{BRIDGES_ARRAY_HEADER, BRIDGES_TABLE_HEADER, RULES_NAME_END, keys};
use super::error::{ConfigError, Violation};
use super::layer_file::{rewrite_with, without_tables_where};

/// The shape of the written tables.
#[derive(Serialize)]
struct Written<'a> {
    bridges: Table<'a>,
}

#[derive(Serialize)]
struct Table<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    max_links: Option<u32>,
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    rule: &'a [BridgeRule],
}

/// Whether a header line opens `[bridges]` or a table below it, such as `[[bridges.rule]]`; a
/// table that only starts with the same letters, such as `[bridges_notes]`, is not meant.
fn is_bridges_header(head: &str) -> bool {
    [BRIDGES_TABLE_HEADER, BRIDGES_ARRAY_HEADER]
        .iter()
        .any(|start| {
            head.strip_prefix(start)
                .is_some_and(|rest| rest.starts_with(RULES_NAME_END))
        })
}

/// The text of a project file with `rules` as its bridge rules and `max_links` as the most links a
/// rule may make (`None` leaves the default). The rest of the file, comments included, stays; the
/// old `bridges` tables are replaced.
///
/// # Errors
/// - `CFG-102` if `text` is not valid TOML (the file is then left alone).
/// - `CFG-101` if the rules are not valid: a name or contract is empty, a side has no condition,
///   or two rules have the same name.
pub fn with_bridges(
    text: &str,
    max_links: Option<u32>,
    rules: &[BridgeRule],
) -> Result<String, ConfigError> {
    let block = if max_links.is_none() && rules.is_empty() {
        String::new()
    } else {
        toml::to_string(&Written {
            bridges: Table {
                max_links,
                rule: rules,
            },
        })
        .map_err(|_| ConfigError::OutOfRange {
            key: keys::BRIDGES,
            violation: Violation::MustBeBridgeRule,
        })?
    };
    let kept = without_tables_where(text, is_bridges_header);
    rewrite_with(text, &kept, &block)
}

#[cfg(test)]
#[path = "bridges_file_tests.rs"]
mod tests;
