//! The one `ArchitectureEdits` of a store (ADR 0188): the limit of writes is counted in the
//! service, so the commands of the UI and the MCP tool of the same process must share it.

use std::sync::Arc;

use codeskimr_application::architecture_edit::ArchitectureEdits;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{FileText, ProjectFileText, ProjectRepository};
use codeskimr_application::registry::Registry;
use codeskimr_domain::ProjectId;
use codeskimr_screens::architecture::ArchitecturePorts;
use codeskimr_storage::SqliteStore;

use crate::locations::Locations;
use crate::project_file::{
    project_file_of, read_project_file, require_version, update_project_file, version_of,
};
use crate::project_roots::ProjectRoots;
use crate::store_service::PerStore;

/// The services built so far.
static SERVICES: PerStore<ArchitectureEdits> = PerStore::new();

/// The service of `store`; the same one for every call with the same store.
pub fn architecture_edits(
    store: &Arc<SqliteStore>,
    locations: &Locations,
) -> Arc<ArchitectureEdits> {
    SERVICES.of(store, || {
        ArchitectureEdits::new(
            store.clone(),
            Arc::new(ProjectFiles::new(
                store.clone(),
                ProjectRoots::new(locations),
            )),
        )
    })
}

/// Registers the commands of the setting over the catalog that knows the projects and keeps the
/// setting.
///
/// # Errors
///
/// A coded error if the registry refuses a command (one registered twice).
pub fn register(
    registry: &mut Registry,
    (store, locations): (&Arc<SqliteStore>, &Locations),
) -> Result<(), CodedError> {
    let ports = ArchitecturePorts {
        edits: architecture_edits(store, locations),
        projects: store.clone(),
    };
    codeskimr_screens::register_architecture(registry, ports)
}

/// The project files of the projects, for the writing of layers and rules by agents.
pub(crate) struct ProjectFiles {
    projects: Arc<dyn ProjectRepository>,
    roots: ProjectRoots,
}

impl ProjectFiles {
    pub(crate) fn new(projects: Arc<dyn ProjectRepository>, roots: ProjectRoots) -> Self {
        Self { projects, roots }
    }

    fn file_of(&self, project: ProjectId) -> Result<std::path::PathBuf, CodedError> {
        project_file_of(self.projects.as_ref(), &self.roots, project)
    }
}

impl ProjectFileText for ProjectFiles {
    fn read(&self, project: ProjectId) -> Result<FileText, CodedError> {
        let text = read_project_file(&self.file_of(project)?)?;
        Ok(FileText {
            version: version_of(&text),
            text,
        })
    }

    fn replace(&self, project: ProjectId, expected: &str, text: &str) -> Result<(), CodedError> {
        update_project_file(&self.file_of(project)?, |old| {
            require_version(old, Some(expected))?;
            Ok((text.to_owned(), ()))
        })
    }
}
