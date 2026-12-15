//! The layers of a project as a screen shows them: with the symbols of the module `(root)`
//! (ADR 0201).

use std::ops::Deref;

use codeskimr_domain::{Project, RootLookup, SnapshotId};

use crate::error::CodedError;
use crate::ports::CodeIndex;

/// A project with the lookup of the root symbols of one snapshot, so that a layer that lists
/// `(root)` also holds the symbols that sit in no namespace. It reads like the project.
#[derive(Debug, Clone)]
pub struct Layering {
    project: Project,
    root: RootLookup,
}

impl Layering {
    /// Reads the namespace graph of the snapshot only if a layer of the project lists `(root)`;
    /// otherwise no symbol is of the root, as before.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    pub fn load(
        project: Project,
        index: &dyn CodeIndex,
        snapshot: SnapshotId,
    ) -> Result<Self, CodedError> {
        let root = if project.lists_root() {
            index.namespace_graph(snapshot)?.root_lookup()
        } else {
            RootLookup::default()
        };
        Ok(Self { project, root })
    }

    /// The name of the first layer that owns the qualified name, `None` if no layer does.
    #[must_use]
    pub fn layer_of(&self, qualified_name: &str) -> Option<String> {
        self.project
            .layer_name_in(qualified_name, |name| self.root.is_root(name))
    }
}

impl Deref for Layering {
    type Target = Project;

    fn deref(&self) -> &Project {
        &self.project
    }
}
