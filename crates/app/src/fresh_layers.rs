//! The layers of a project, read from its project file again before a scan that the running
//! program starts for MCP, so that `rescan` sees the same layers as `codeskimr scan` (ADR 0031).

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{ProjectRepository, ProjectScanner, Rescanned};
use codeskimr_domain::{Principal, ProjectId};
use codeskimr_storage::SqliteStore;

use crate::locations::Locations;
use crate::project_roots::ProjectRoots;
use crate::rules_check::project_file_state;

/// Saves the layers of the project file, if they differ from the stored ones, and then scans.
/// Saving rebuilds the layer graph of the newest snapshot, which the scan carries on from.
pub struct FreshLayers {
    inner: Box<dyn ProjectScanner>,
    store: Arc<SqliteStore>,
    roots: ProjectRoots,
}

impl FreshLayers {
    /// Wraps `inner`; the layers are saved into `store`, the project files lie where `locations`
    /// say.
    pub fn new(
        inner: impl ProjectScanner + 'static,
        store: Arc<SqliteStore>,
        locations: &Locations,
    ) -> Self {
        let roots = ProjectRoots::new(locations).with_groups(store.clone());
        Self {
            inner: Box::new(inner),
            store,
            roots,
        }
    }

    /// The layers of the project file (for a Git project, its local one) become the stored ones.
    fn refresh(&self, project: ProjectId) -> Result<(), CodedError> {
        let mut stored = self.store.project(project)?;
        let Some(layers) = project_file_state(&self.roots.file_dir(&stored))?.layers else {
            return Ok(());
        };
        if stored.layers != layers {
            stored.layers = layers;
            self.store.save_project(&stored)?;
        }
        Ok(())
    }
}

impl ProjectScanner for FreshLayers {
    fn rescan_paths(
        &self,
        principal: &Principal,
        project: ProjectId,
        paths: &[String],
    ) -> Result<Rescanned, CodedError> {
        self.refresh(project)?;
        self.inner.rescan_paths(principal, project, paths)
    }
}

#[cfg(test)]
#[path = "fresh_layers_tests.rs"]
mod tests;
