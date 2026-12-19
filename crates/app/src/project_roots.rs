//! Where the files of a project can be read: its folder, or for a Git source the clone of the last
//! fetch (ADR 0255). Every function that reads source text, and not only the scan, asks here, so
//! a Git project works like a folder that the user had added.

use std::path::{Path, PathBuf};

use codeskimr_application::config::PROJECT_CONFIG_FILE;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{SourceRoot, SourceRoots};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{FolderPath, Project, ProjectSource};
use codeskimr_source::GitCache;

use crate::consts::PROJECT_FILES_DIR;
use crate::locations::Locations;

/// What the user may do about the project file of a repository that is ignored (ADR 0255).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IgnoredRepoFile {
    /// The project has no local project file yet: the repository file can be taken over.
    Adoptable,
    /// The project has a local project file already, which alone counts.
    LocalExists,
}

/// Finds the folder in which the files of a project lie.
#[derive(Debug, Clone)]
pub(crate) struct ProjectRoots {
    clones: GitCache,
    files: PathBuf,
}

impl ProjectRoots {
    /// Roots that look for clones in the Git cache of `locations`.
    pub(crate) fn new(locations: &Locations) -> Self {
        Self {
            clones: GitCache::new(locations.git_cache()),
            files: locations.data_dir.join(PROJECT_FILES_DIR),
        }
    }

    /// The folder of the project file `.codeskimr.toml` and the baseline of `project`: its own
    /// folder, or for a Git project a folder of the program in the data folder (never the clone, a
    /// file of the repository is ignored; ADR 0255). The folder may not exist yet.
    pub(crate) fn file_dir(&self, project: &Project) -> PathBuf {
        match &project.source {
            ProjectSource::Folder(folder) => PathBuf::from(folder.as_str()),
            ProjectSource::Git { .. } => self.files.join(project.id.get().to_string()),
        }
    }

    /// [`Self::file_dir`], made if it is missing for a Git project, for the functions that write.
    /// The folder of a folder project is never made: if it is gone, writing fails.
    ///
    /// # Errors
    /// `CFG-104` if the folder cannot be made.
    pub(crate) fn writable_file_dir(&self, project: &Project) -> Result<PathBuf, CodedError> {
        let dir = self.file_dir(project);
        if matches!(project.source, ProjectSource::Git { .. }) {
            std::fs::create_dir_all(&dir)
                .map_err(|_| CodedError::new(ErrorCode::ProjectFileNotWritable))?;
        }
        Ok(dir)
    }

    /// Deletes the local project files of a Git project (only that one folder, a link is not
    /// followed); a folder project has none of its own and its folder is never touched.
    pub(crate) fn forget_files(&self, project: &Project) {
        if matches!(project.source, ProjectSource::Git { .. }) {
            let _ = std::fs::remove_dir_all(self.file_dir(project));
        }
    }

    /// What there is to do about the project file that the clone of a Git source holds, if it
    /// holds one: the program ignores it and tells the user so (ADR 0255), and offers to take it
    /// over as long as the project has no local project file. A folder source never has one.
    pub(crate) fn ignored_repo_file(&self, project: &Project) -> Option<IgnoredRepoFile> {
        let clone = self
            .path_of(&project.source)
            .filter(|_| !matches!(project.source, ProjectSource::Folder(_)))?;
        std::fs::symlink_metadata(clone.join(PROJECT_CONFIG_FILE))
            .is_ok_and(|meta| meta.is_file())
            .then_some(())?;
        let local = std::fs::read_to_string(self.file_dir(project).join(PROJECT_CONFIG_FILE));
        Some(if local.is_ok_and(|text| !text.trim().is_empty()) {
            IgnoredRepoFile::LocalExists
        } else {
            IgnoredRepoFile::Adoptable
        })
    }

    /// [`Self::writable_file_dir`] as the text type that readers and writers of source take.
    ///
    /// # Errors
    /// `CFG-104` if the folder cannot be made or named.
    pub(crate) fn files_folder(&self, project: &Project) -> Result<FolderPath, CodedError> {
        let dir = self.writable_file_dir(project)?;
        FolderPath::new(path_text(&dir))
            .map_err(|_| CodedError::new(ErrorCode::ProjectFileNotWritable))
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
        self.of(&project.source)
            .ok_or_else(|| CodedError::new(code))
    }

    /// The folder of `project` for code that is explained; a Git source without a clone is
    /// `XPL-203` (the code is not on this machine).
    ///
    /// # Errors
    /// `XPL-203` if no folder can be named.
    pub(crate) fn of_explained(&self, project: &Project) -> Result<FolderPath, CodedError> {
        self.of_or(project, ErrorCode::SourceNotOnMachine)
    }

    /// The same as [`Self::path_of`], as the text type that the readers of source take.
    pub(crate) fn of(&self, source: &ProjectSource) -> Option<FolderPath> {
        let path = self.path_of(source)?;
        FolderPath::new(path_text(&path)).ok()
    }
}

impl SourceRoots for ProjectRoots {
    fn root_of(&self, project: &Project) -> Option<SourceRoot> {
        Some(SourceRoot {
            code: self.of(&project.source)?,
            files: self.files_folder(project).ok()?,
        })
    }
}

fn path_text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use codeskimr_domain::{BranchName, GitUrl, ProjectId, ProjectName};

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

    pub(crate) fn git() -> (ProjectSource, GitUrl, BranchName) {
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

    #[test]
    fn a_folder_project_reads_its_own_folder() {
        let root = tempfile::tempdir().unwrap();
        let text = root.path().to_str().unwrap();
        let source = ProjectSource::Folder(FolderPath::new(text).unwrap());
        let roots = ProjectRoots::new(&locations(root.path()));
        assert_eq!(roots.of(&source).unwrap().as_str(), text);
    }

    #[test]
    fn a_git_project_has_no_root_before_its_first_clone() {
        let root = tempfile::tempdir().unwrap();
        let (source, _, _) = git();
        assert!(
            ProjectRoots::new(&locations(root.path()))
                .of(&source)
                .is_none()
        );
    }

    fn setup() -> (
        tempfile::TempDir,
        Locations,
        (ProjectSource, GitUrl, BranchName),
    ) {
        let root = tempfile::tempdir().unwrap();
        let places = locations(root.path());
        (root, places, git())
    }

    fn shop(source: ProjectSource) -> Project {
        Project {
            id: ProjectId::new(3),
            name: ProjectName::new("shop").unwrap(),
            source,
            layers: Vec::new(),
        }
    }

    #[test]
    fn a_git_project_reads_its_clone() {
        let root = tempfile::tempdir().unwrap();
        let (source, url, branch) = git();
        let places = locations(root.path());
        let clone = GitCache::new(places.git_cache()).checkout_dir(&url, &branch);
        std::fs::create_dir_all(&clone).unwrap();
        assert_eq!(ProjectRoots::new(&places).path_of(&source), Some(clone));
    }

    #[test]
    fn a_toml_in_the_clone_is_noticed_as_ignored_and_never_a_project_file() {
        let (_root, places, (source, url, branch)) = setup();
        let roots = ProjectRoots::new(&places);
        let clone = GitCache::new(places.git_cache()).checkout_dir(&url, &branch);
        std::fs::create_dir_all(&clone).unwrap();
        let project = shop(source);
        assert_eq!(roots.ignored_repo_file(&project), None);
        std::fs::write(clone.join(PROJECT_CONFIG_FILE), "").unwrap();
        assert_eq!(
            roots.ignored_repo_file(&project),
            Some(IgnoredRepoFile::Adoptable)
        );
        let dir = roots.file_dir(&project);
        assert_eq!(dir, places.data_dir.join(PROJECT_FILES_DIR).join("3"));
        assert!(!dir.starts_with(&clone));
        let local = roots.writable_file_dir(&project).unwrap();
        std::fs::write(local.join(PROJECT_CONFIG_FILE), "[scan]\n").unwrap();
        assert_eq!(
            roots.ignored_repo_file(&project),
            Some(IgnoredRepoFile::LocalExists)
        );
    }

    #[test]
    fn forgetting_removes_the_local_files_of_a_git_project_only() {
        let root = tempfile::tempdir().unwrap();
        let (source, _, _) = git();
        let places = locations(root.path());
        let roots = ProjectRoots::new(&places);
        let project = shop(source);
        let dir = roots.writable_file_dir(&project).unwrap();
        std::fs::write(dir.join(PROJECT_CONFIG_FILE), "").unwrap();
        roots.forget_files(&project);
        assert!(!dir.exists());
        let folder = FolderPath::new(root.path().to_str().unwrap()).unwrap();
        let kept = Project {
            source: ProjectSource::Folder(folder),
            ..project
        };
        roots.forget_files(&kept);
        assert!(root.path().exists());
    }

    #[test]
    fn a_git_project_is_read_in_its_clone_and_keeps_its_files_apart() {
        let (_root, places, (source, url, branch)) = setup();
        let roots = ProjectRoots::new(&places);
        let project = shop(source);
        assert!(roots.root_of(&project).is_none());
        let clone = GitCache::new(places.git_cache()).checkout_dir(&url, &branch);
        std::fs::create_dir_all(&clone).unwrap();
        let place = roots.root_of(&project).unwrap();
        assert_eq!(place.code.as_str(), clone.to_str().unwrap());
        assert_ne!(place.files, place.code);
        assert!(place.files.as_str().ends_with('3'));
    }
}
