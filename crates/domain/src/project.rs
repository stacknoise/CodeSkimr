//! Registered repositories and their source.

use crate::ModelError;
use crate::consts::{
    MODULE_NAME_SEPARATOR, NAME_SEPARATOR, ROOT_MODULE_NAME, URL_AUTHORITY_END, URL_SCHEME_MARKER,
};
use crate::qualified_name::QualifiedName;
use crate::secret_url::without_secrets;
use crate::vocabulary::{display_as, id_type, text_type};

id_type!(
    /// Identifies a registered project.
    ProjectId
);
text_type!(
    /// Display name of a project.
    ProjectName
);
text_type!(
    /// Absolute path of a local folder.
    FolderPath
);
/// Address of a Git repository. Credentials in the address are removed on creation, so a secret
/// never gets stored, shown or written into the `.git/config` of a clone (blueprint 12.2).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GitUrl(String);

impl GitUrl {
    /// Creates the address without credentials.
    ///
    /// # Errors
    ///
    /// Returns [`ModelError::Empty`] if the text is empty or only whitespace, and
    /// [`ModelError::ControlCharacter`] if it holds a control character.
    pub fn new(value: impl Into<String>) -> Result<Self, ModelError> {
        let text = value.into();
        if text.trim().is_empty() {
            Err(ModelError::Empty)
        } else if text.chars().any(char::is_control) {
            Err(ModelError::ControlCharacter)
        } else {
            Ok(Self(without_secrets(&text)))
        }
    }

    /// The address.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Scheme and authority (`https://host:port`), which identify the server; empty text for
    /// addresses without `://`.
    #[must_use]
    pub fn origin(&self) -> &str {
        let Some(marker) = self.0.find(URL_SCHEME_MARKER) else {
            return <&str>::default();
        };
        let start = marker + URL_SCHEME_MARKER.len();
        let after = self.0.get(start..).unwrap_or_default();
        let end = start + after.find(URL_AUTHORITY_END).unwrap_or(after.len());
        self.0.get(..end).unwrap_or_default()
    }
}

display_as!(GitUrl, value => value.0.as_str());

impl ::std::str::FromStr for GitUrl {
    type Err = ModelError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::new(text)
    }
}
text_type!(
    /// Name of a Git branch.
    BranchName
);
text_type!(
    /// Names a credential in the secret store. It is a reference only and never the secret itself
    /// (blueprint 12.2), so it may be stored, shown and logged.
    CredentialId
);
text_type!(
    /// Name of an architecture layer.
    LayerName
);

/// Where the code of a project comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectSource {
    /// A folder on this machine.
    Folder(FolderPath),
    /// A Git repository at one branch.
    Git {
        /// Repository address.
        url: GitUrl,
        /// Branch that is scanned.
        branch: BranchName,
        /// Credential to log in with; `None` means no login; the system's Git credential helper is not asked (ADR 0253).
        credential: Option<CredentialId>,
    },
}

impl ProjectSource {
    /// The place the code lives at (folder or repository address) and, for Git, the branch.
    #[must_use]
    pub fn place_and_branch(&self) -> (String, Option<String>) {
        match self {
            Self::Folder(folder) => (folder.to_string(), None),
            Self::Git { url, branch, .. } => (url.as_str().to_owned(), Some(branch.to_string())),
        }
    }
}

/// A named architecture layer made of namespace prefixes (blueprint 6.1, `LayerEdge`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layer {
    /// Name of the layer.
    pub name: LayerName,
    /// Namespaces that belong to the layer.
    pub namespaces: Vec<QualifiedName>,
    /// The other layers this layer may depend on (ADR 0054). `None` sets no limit; `Some` lists
    /// all allowed targets, so an empty list allows none.
    pub may_use: Option<Vec<LayerName>>,
    /// Where the layer stands in the pictures (ADR 0280). `None` is a row of its own at the
    /// position of the layer in the list.
    pub level: Option<LayerLevel>,
}

/// The place of a layer in the pictures; it changes no rule (ADR 0280).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerLevel {
    /// The number of the row. Layers with the same number share one row, outer rows first.
    Row(u32),
    /// The side lane: beside all rows, in no row.
    Side,
}

/// The row of the layer at `position` in `layers`: its own `level` number, else its position in
/// the list plus one. `None` for a layer in the side lane or a position that is no layer.
#[must_use]
pub fn layer_row(layers: &[Layer], position: usize) -> Option<u32> {
    match layers.get(position)?.level {
        Some(LayerLevel::Row(number)) => Some(number),
        Some(LayerLevel::Side) => None,
        None => Some(u32::try_from(position).map_or(u32::MAX, |at| at.saturating_add(1))),
    }
}

/// Position of the first layer that owns the namespace or symbol `name`.
#[must_use]
pub fn layer_position(layers: &[Layer], name: &str) -> Option<usize> {
    layers.iter().position(|layer| layer.owns(name))
}

/// Like [`layer_position`], and a layer that lists the module `(root)` also owns the symbols that
/// sit in no namespace of `owners` (ADR 0201, point 3).
#[must_use]
pub fn layer_position_in(
    layers: &[Layer],
    name: &str,
    is_root: impl Fn(&str) -> bool,
) -> Option<usize> {
    layers
        .iter()
        .position(|layer| layer.owns_in(name, &is_root))
}

impl Layer {
    /// Whether the layer lists the module `(root)` (ADR 0201).
    #[must_use]
    pub fn lists_root(&self) -> bool {
        self.namespaces
            .iter()
            .any(|namespace| namespace.as_str() == ROOT_MODULE_NAME)
    }

    /// Like [`Layer::owns`], and a layer that lists `(root)` also owns a symbol that sits in no
    /// namespace of the snapshot (`is_root` is `NamespaceOwners::is_root` of its namespace graph).
    #[must_use]
    pub fn owns_in(&self, name: &str, is_root: impl Fn(&str) -> bool) -> bool {
        self.owns(name) || (self.lists_root() && is_root(name))
    }

    /// Whether a dependency on `target` is allowed. Using a layer's own names is always allowed.
    #[must_use]
    pub fn allows(&self, target: &LayerName) -> bool {
        *target == self.name
            || self
                .may_use
                .as_ref()
                .is_none_or(|allowed| allowed.contains(target))
    }

    /// Whether a qualified name belongs to this layer: it equals one of the namespaces or lies
    /// below it, up to a separator, `.` or `::` (`App.Domain` owns `App.Domain.Order`, not `App.DomainX`).
    #[must_use]
    pub fn owns(&self, name: &str) -> bool {
        self.namespaces
            .iter()
            .any(|namespace| is_within(namespace.as_str(), name))
    }
}

/// Whether `name` equals `prefix` or lies below it, up to a separator, `.` or `::`
/// (`App.Domain` holds `App.Domain.Order`, not `App.DomainX`). The one rule of layers and of the
/// architecture rules (ADR 0104).
#[must_use]
pub fn is_within(prefix: &str, name: &str) -> bool {
    name == prefix
        || name.strip_prefix(prefix).is_some_and(|rest| {
            rest.starts_with(NAME_SEPARATOR) || rest.starts_with(MODULE_NAME_SEPARATOR)
        })
}

/// A registered repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    /// Identity.
    pub id: ProjectId,
    /// Display name.
    pub name: ProjectName,
    /// Where the code comes from.
    pub source: ProjectSource,
    /// Architecture layers, empty when none are defined.
    pub layers: Vec<Layer>,
}

impl Project {
    /// Whether one of the layers lists the module `(root)` (ADR 0201).
    #[must_use]
    pub fn lists_root(&self) -> bool {
        self.layers.iter().any(Layer::lists_root)
    }

    /// Like [`Project::layer_name_of`], and a layer that lists `(root)` also holds a symbol for
    /// which `is_root` says that it sits in no namespace of the snapshot
    /// (`NamespaceOwners::is_root` of its namespace graph).
    #[must_use]
    pub fn layer_name_in(
        &self,
        qualified_name: &str,
        is_root: impl Fn(&str) -> bool,
    ) -> Option<String> {
        layer_position_in(&self.layers, qualified_name, is_root)
            .and_then(|at| self.layers.get(at))
            .map(|layer| layer.name.as_str().to_owned())
    }

    /// The name of the first layer that owns the qualified name, `None` if no layer does.
    #[must_use]
    pub fn layer_name_of(&self, qualified_name: &str) -> Option<String> {
        self.layers
            .iter()
            .find(|layer| layer.owns(qualified_name))
            .map(|layer| layer.name.as_str().to_owned())
    }
}

#[cfg(test)]
mod git_url_tests {
    use super::*;

    #[test]
    fn an_address_with_a_control_character_is_refused() {
        // U+001F separates the address from the sub path in the catalog (ADR 0258).
        for bad in [
            "https://a.org/r.git\u{1f}x",
            "https://a.org/\nr.git",
            "a\u{7}b",
            "a\tb",
        ] {
            assert_eq!(
                GitUrl::new(bad),
                Err(ModelError::ControlCharacter),
                "{bad:?}"
            );
        }
        assert!(GitUrl::new("https://a.org/team/r.git").is_ok());
    }
}
