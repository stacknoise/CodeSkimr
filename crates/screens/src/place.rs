//! A symbol as a line on a screen: what the commands of the pages say of a symbol they list.

use codeskimr_application::ports::SymbolLabel;
use codeskimr_application::root_lookup::Layering;
use serde::Serialize;

/// A symbol on the screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Place {
    /// Id of the symbol.
    pub id: u64,
    /// Qualified name.
    pub qualified_name: String,
    /// Kind label.
    pub kind: &'static str,
    /// Name of the layer that owns it.
    pub layer: Option<String>,
}

/// The place of a symbol label in a project: its layer comes from the layer rules of the project.
#[must_use]
pub fn place(project: &Layering, label: &SymbolLabel) -> Place {
    Place {
        id: label.id.get(),
        qualified_name: label.qualified_name.to_string(),
        kind: label.kind.label(),
        layer: project.layer_of(label.qualified_name.as_str()),
    }
}
