//! Where the files of a project can be read: its folder, or for a Git source the clone of the last
//! fetch (ADR 0255). Every function that reads source text, and not only the scan, asks here, so
//! a Git project works like a folder that the user had added.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{ProjectGroups, ProjectRemoval};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{FolderPath, Project, ProjectSource};
use codeskimr_source::{GitCache, sub_folder};

use crate::consts::PROJECT_PATH_SEPARATOR;
use crate::locations::Locations;

/// Finds the folder in which the files of a project lie.
#[derive(Clone)]
pub(crate) struct ProjectRoots {
    clones: GitCache,
    /// Tells where a sub project of a Git repository lies in the clone of its main project (ADR
    /// 0256); without it every Git project reads the root of the clone.
    groups: Option<Arc<dyn ProjectGroups>>,
}

impl std::fmt::Debug for ProjectRoots {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProjectRoots")
            .field("clones", &self.clones)
            .field("with_groups", &self.groups.is_some())
            .finish()
    }
}

impl ProjectRoots {
    /// Roots that look for clones in the Git cache of `locations`.
    pub(crate) fn new(locations: &Locations) -> Self {
        Self {
            clones: GitCache::new(locations.git_cache()),
            groups: None,
        }
    }

    /// The same roots, with the sub projects of Git repositories read below their sub path.
    pub(crate) fn with_groups(mut self, groups: Arc<dyn ProjectGroups>) -> Self {
        self.groups = Some(groups);
        self
    }

    /// The folder of `source`, `None` for a Git source that was not fetched yet or whose clone
    /// was deleted by hand.
    pub(crate) fn path_of(&self, source: &ProjectSource) -> Option<PathBuf> {
        match source {
            ProjectSource::Folder(folder) => Some(PathBuf::from(folder.as_str())),
            ProjectSource::Git { url, branch, .. } => {
                let clone = self.clones.checkout_dir(url, branch);
                clone.is_dir().then_some(clone)
            }
        }
    }

    /// The folder of `project`, or the failure `code` for a Git source without a clone.
    ///
    /// # Errors
    /// `code`, if no folder can be named.
    pub(crate) fn of_or(
        &self,
        project: &Project,
        code: ErrorCode,
    ) -> Result<FolderPath, CodedError> {
        self.of_project(project)
            .ok_or_else(|| CodedError::new(code))
    }

    /// The folder of `project`: the folder of its source, and for a sub project of a Git
    /// repository its sub path in the clone. The sub path is checked at every call, no link is
    /// followed (ADR 0256, B2); a sub path that does not hold gives `None`.
    pub(crate) fn of_project(&self, project: &Project) -> Option<FolderPath> {
        let clone = self.path_of(&project.source)?;
        let placement = match (&self.groups, &project.source) {
            (Some(groups), ProjectSource::Git { .. }) => groups.placement(project.id).ok()?,
            _ => None,
        };
        let Some(placement) = placement else {
            return FolderPath::new(path_text(&clone)).ok();
        };
        sub_folder(&clone, &placement.path)?;
        let folder = placement
            .path
            .as_str()
            .split(PROJECT_PATH_SEPARATOR)
            .fold(clone, |walked, part| walked.join(part));
        FolderPath::new(path_text(&folder)).ok()
    }

    /// The folder of `project` for the check of the conventions.
    ///
    /// # Errors
    /// `PRJ-101` if no folder can be named.
    pub(crate) fn of_checked(&self, project: &Project) -> Result<FolderPath, CodedError> {
        self.of_or(project, ErrorCode::ProjectSourceInvalid)
    }

    /// The folder of `project` for code that is explained; a Git source without a clone is
    /// `XPL-203` (the code is not on this machine).
    ///
    /// # Errors
    /// `XPL-203` if no folder can be named.
    pub(crate) fn of_explained(&self, project: &Project) -> Result<FolderPath, CodedError> {
        self.of_or(project, ErrorCode::SourceNotOnMachine)
    }
}

/// Deletes the clone of a Git source when no project uses it any more; returns the folder that
/// stays if it cannot be deleted (ADR 0256: a shared clone goes with its last project).
///
/// # Errors
/// A coded failure of the store.
pub(crate) fn remove_unused_clone(
    removal: &dyn ProjectRemoval,
    locations: &Locations,
    source: &ProjectSource,
) -> Result<Option<String>, CodedError> {
    if removal.clone_users(source)? > 0 {
        return Ok(None);
    }
    Ok(GitCache::new(locations.git_cache()).remove_or_report(source))
}

fn path_text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use codeskimr_domain::{BranchName, GitUrl};

    const REPOSITORY: &str = "https://example.org/shop.git";
    const BRANCH: &str = "main";

    pub(crate) fn locations(root: &Path) -> Locations {
        Locations {
            bases: Vec::new(),
            program_dir: None,
            user_config: None,
            languages_dir: root.join("languages"),
            data_dir: root.join("data"),
        }
    }

    fn git() -> (ProjectSource, GitUrl, BranchName) {
        let (url, branch) = (
            GitUrl::new(REPOSITORY).unwrap(),
            BranchName::new(BRANCH).unwrap(),
        );
        let source = ProjectSource::Git {
            url: url.clone(),
            branch: branch.clone(),
            credential: None,
        };
        (source, url, branch)
    }

    /// The clone folder of the test repository inside the data folder of `places`.
    fn clone_of(places: &Locations) -> PathBuf {
        let (_, url, branch) = git();
        GitCache::new(places.git_cache()).checkout_dir(&url, &branch)
    }

    #[test]
    fn a_folder_project_reads_its_own_folder() {
        let root = tempfile::tempdir().unwrap();
        let text = root.path().to_str().unwrap();
        let source = ProjectSource::Folder(FolderPath::new(text).unwrap());
        let roots = ProjectRoots::new(&locations(root.path()));
        assert_eq!(roots.path_of(&source), Some(PathBuf::from(text)));
    }

    #[test]
    fn a_git_project_has_no_root_before_its_first_clone() {
        let root = tempfile::tempdir().unwrap();
        let (source, _, _) = git();
        assert!(
            ProjectRoots::new(&locations(root.path()))
                .path_of(&source)
                .is_none()
        );
    }

    #[test]
    fn a_git_project_reads_its_clone() {
        let root = tempfile::tempdir().unwrap();
        let (source, _, _) = git();
        let places = locations(root.path());
        let clone = clone_of(&places);
        std::fs::create_dir_all(&clone).unwrap();
        assert_eq!(ProjectRoots::new(&places).path_of(&source), Some(clone));
    }

    fn name(text: &str) -> codeskimr_domain::ProjectName {
        codeskimr_domain::ProjectName::new(text).unwrap()
    }

    /// A store with a main project of the Git source and two sub projects.
    fn group() -> (Arc<codeskimr_storage::SqliteStore>, Vec<Project>) {
        use codeskimr_application::ports::{ProjectGroups, SubProjectRequest};
        let store = Arc::new(
            codeskimr_storage::SqliteStore::open_in_memory(std::num::NonZeroU32::new(3).unwrap())
                .unwrap(),
        );
        let sub = |label: &str, at: &str| SubProjectRequest {
            name: name(label),
            path: codeskimr_domain::RelativePath::new(at).unwrap(),
            source: git().0,
        };
        let group = store
            .add_group(
                name("shop"),
                git().0,
                &[sub("api", "src/api"), sub("web", "src/web")],
            )
            .unwrap();
        (store, group.subs)
    }

    #[test]
    fn a_sub_project_of_a_git_repository_reads_its_folder_in_the_clone() {
        let root = tempfile::tempdir().unwrap();
        let (source, _, _) = git();
        let places = locations(root.path());
        let clone = clone_of(&places);
        std::fs::create_dir_all(clone.join("src/api")).unwrap();
        let (store, subs) = group();
        let roots = ProjectRoots::new(&places).with_groups(store);
        let found = roots.of_project(&subs[0]).unwrap();
        assert_eq!(Path::new(found.as_str()), clone.join("src").join("api"));
        // The folder of the other sub project is not in the clone (not in the sparse set).
        assert!(roots.of_project(&subs[1]).is_none());
        // Without the groups every Git project reads the root of the clone.
        let plain = ProjectRoots::new(&places).of_project(&subs[0]).unwrap();
        assert_eq!(Path::new(plain.as_str()), clone);
        assert_eq!(subs[0].source, source);
    }

    #[cfg(unix)]
    #[test]
    fn a_sub_path_that_became_a_link_is_not_read() {
        let root = tempfile::tempdir().unwrap();
        let places = locations(root.path());
        let clone = clone_of(&places);
        std::fs::create_dir_all(clone.join("src")).unwrap();
        std::fs::create_dir_all(root.path().join("elsewhere")).unwrap();
        std::os::unix::fs::symlink(root.path().join("elsewhere"), clone.join("src/api")).unwrap();
        let (store, subs) = group();
        let roots = ProjectRoots::new(&places).with_groups(store);
        assert!(roots.of_project(&subs[0]).is_none());
    }
}
