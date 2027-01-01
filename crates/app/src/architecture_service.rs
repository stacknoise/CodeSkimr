//! The one `ArchitectureEdits` of a store (ADR 0188): the limit of writes is counted in the
//! service, so the commands of the UI and the MCP tool of the same process must share it.

use std::sync::Arc;

use codeskimr_application::architecture_edit::ArchitectureEdits;
use codeskimr_application::config::PROJECT_CONFIG_FILE;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    FileText, ProjectFileText, ProjectRepository, RepoFileAdoption,
};
use codeskimr_application::registry::Registry;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{ProjectId, ProjectSource};
use codeskimr_screens::architecture::ArchitecturePorts;
use codeskimr_storage::SqliteStore;

use crate::locations::Locations;
use crate::project_file::{
    project_file_of, read_project_file, require_version, update_project_file, version_of,
};
use crate::project_roots::ProjectRoots;
use crate::rules_check::config_of;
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
                ProjectRoots::new(locations).with_groups(store.clone()),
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

impl RepoFileAdoption for ProjectFiles {
    fn adopt(&self, project: ProjectId) -> Result<(), CodedError> {
        let refused = || CodedError::new(ErrorCode::RepoFileNotAdoptable);
        let project = self.projects.project(project)?;
        let clone = match &project.source {
            ProjectSource::Git { .. } => self.roots.path_of(&project.source),
            ProjectSource::Folder(_) => None,
        };
        let text = read_project_file(&clone.ok_or_else(refused)?.join(PROJECT_CONFIG_FILE))?;
        if text.trim().is_empty() {
            return Err(refused());
        }
        config_of(&text)?;
        let local = self
            .roots
            .writable_file_dir(&project)?
            .join(PROJECT_CONFIG_FILE);
        update_project_file(&local, |old| {
            if old.trim().is_empty() {
                Ok((text, ()))
            } else {
                Err(refused())
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;
    use std::path::PathBuf;

    use codeskimr_codes::Coded;
    use codeskimr_domain::{FolderPath, Project, ProjectName};
    use codeskimr_source::GitCache;

    use super::*;
    use crate::locations::Locations;
    use crate::project_roots::tests::{git, locations};

    const TEXT: &str = "[[layers]]\nname = \"core\"\nnamespaces = [\"core\"]\n";
    const OTHER: &str = "[scan]\nexcluded_folders = [\"bin\"]\n";

    fn refused(result: Result<(), CodedError>) -> bool {
        result.is_err_and(|error| error.code() == ErrorCode::RepoFileNotAdoptable)
    }

    /// The data folder under `root` and the store in it.
    fn open(root: &tempfile::TempDir) -> (Locations, Arc<SqliteStore>) {
        let places = locations(root.path());
        let store = Arc::new(SqliteStore::open(&places.database(), NonZeroU32::MIN).unwrap());
        (places, store)
    }

    /// A Git project in a fresh data folder, the folder of its clone (not made yet) and the
    /// service over them.
    fn shop() -> (tempfile::TempDir, ProjectFiles, Project, PathBuf) {
        let root = tempfile::tempdir().unwrap();
        let (places, store) = open(&root);
        let (source, url, branch) = git();
        let project = store
            .register_project(ProjectName::new("shop").unwrap(), source)
            .unwrap();
        let clone = GitCache::new(places.git_cache()).checkout_dir(&url, &branch);
        let files = ProjectFiles::new(store, ProjectRoots::new(&places));
        (root, files, project, clone)
    }

    #[test]
    fn the_file_of_the_repository_is_taken_over_once_and_only_into_an_empty_local_file() {
        let (_root, files, project, clone) = shop();
        assert!(refused(files.adopt(project.id)), "no clone yet");
        std::fs::create_dir_all(&clone).unwrap();
        assert!(refused(files.adopt(project.id)), "no file in the clone");
        std::fs::write(clone.join(PROJECT_CONFIG_FILE), TEXT).unwrap();
        files.adopt(project.id).unwrap();
        assert_eq!(files.read(project.id).unwrap().text, TEXT);
        std::fs::write(clone.join(PROJECT_CONFIG_FILE), OTHER).unwrap();
        assert!(refused(files.adopt(project.id)), "a local file wins");
        assert_eq!(files.read(project.id).unwrap().text, TEXT);
    }

    #[test]
    fn a_repository_file_that_is_no_valid_project_file_is_not_taken_over() {
        let (_root, files, project, clone) = shop();
        std::fs::create_dir_all(&clone).unwrap();
        std::fs::write(clone.join(PROJECT_CONFIG_FILE), "[layers\nbroken").unwrap();
        let failure = files.adopt(project.id).unwrap_err();
        assert_ne!(failure.code(), ErrorCode::RepoFileNotAdoptable);
        assert_eq!(files.read(project.id).unwrap().text, "");
    }

    #[test]
    fn a_folder_project_has_nothing_to_take_over() {
        let root = tempfile::tempdir().unwrap();
        let (places, store) = open(&root);
        let folder = FolderPath::new(root.path().to_str().unwrap()).unwrap();
        let project = store
            .register_project(
                ProjectName::new("own").unwrap(),
                ProjectSource::Folder(folder),
            )
            .unwrap();
        std::fs::write(root.path().join(PROJECT_CONFIG_FILE), TEXT).unwrap();
        let files = ProjectFiles::new(store, ProjectRoots::new(&places));
        assert!(refused(files.adopt(project.id)));
    }
}
