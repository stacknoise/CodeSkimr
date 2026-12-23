//! Which tools a server offers (ADR 0241): all of them, or the few that an agent uses in every
//! task. A profile only takes tools away. It never adds one and never changes who may call a
//! tool: a tool that is not in the profile is not in the list and answers as an unknown tool.

use rmcp::model::Tool;
use serde_json::Value;

use crate::consts::{CORE_TOOLS, SCHEMA_DROPPED_KEYS};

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

/// Takes the keys of [`SCHEMA_DROPPED_KEYS`] out of the input schema of a tool, wherever they stand.
pub(crate) fn slim_schema(tool: &mut Tool) {
    let schema = std::sync::Arc::make_mut(&mut tool.input_schema);
    for key in SCHEMA_DROPPED_KEYS {
        schema.remove(key);
    }
    for value in schema.values_mut() {
        slim_value(value);
    }
}

fn slim_value(value: &mut Value) {
    match value {
        Value::Object(map) => {
            for key in SCHEMA_DROPPED_KEYS {
                map.remove(key);
            }
            map.values_mut().for_each(slim_value);
        }
        Value::Array(items) => items.iter_mut().for_each(slim_value),
        _ => {}
    }
}

#[cfg(test)]
#[path = "profile_tests.rs"]
mod tests;
