//! Which tools a server offers (ADR 0241): all of them, or the few that an agent uses in every
//! task. A profile only takes tools away. It never adds one and never changes who may call a
//! tool: a tool that is not in the profile is not in the list and answers as an unknown tool.

use rmcp::model::Tool;
use serde_json::Value;

use crate::consts::{CORE_TOOLS, SCHEMA_DROPPED_KEYS, SCHEMA_PROPERTIES};

/// The set of tools a server offers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ToolProfile {
    /// Every tool (the default).
    #[default]
    All,
    /// The tools of [`CORE_TOOLS`]: a short tool list for the start of every conversation.
    Core,
}

impl ToolProfile {
    /// Whether the profile offers the tool `name`.
    #[must_use]
    pub fn offers(self, name: &str) -> bool {
        match self {
            Self::All => true,
            Self::Core => CORE_TOOLS.contains(&name),
        }
    }
}

/// Takes the keys of [`SCHEMA_DROPPED_KEYS`] out of the input schema of a tool, wherever they
/// stand as keywords. The names of the arguments (the keys of `properties`) stay, even if an
/// argument is called `format`.
pub(crate) fn slim_schema(tool: &mut Tool) {
    let schema = std::sync::Arc::make_mut(&mut tool.input_schema);
    for key in SCHEMA_DROPPED_KEYS {
        schema.remove(key);
    }
    for (key, value) in schema.iter_mut() {
        slim_value(value, key == SCHEMA_PROPERTIES);
    }
}

/// `names` is true for an object whose keys are argument names: they are kept, their schemas are
/// slimmed.
fn slim_value(value: &mut Value, names: bool) {
    match value {
        Value::Object(map) => {
            if !names {
                for key in SCHEMA_DROPPED_KEYS {
                    map.remove(key);
                }
            }
            for (key, inner) in map.iter_mut() {
                slim_value(inner, !names && key == SCHEMA_PROPERTIES);
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|item| slim_value(item, false)),
        _ => {}
    }
}

#[cfg(test)]
#[path = "profile_tests.rs"]
mod tests;
