//! Where the files of a project can be read: its folder, or for a Git source the clone of the last
//! fetch (ADR 0255). Every function that reads source text, and not only the scan, asks here, so
//! a Git project works like a folder that the user had added.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use codeskimr_application::config::PROJECT_CONFIG_FILE;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{ProjectGroups, ProjectRemoval, SourceRoot, SourceRoots};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{FolderPath, Project, ProjectSource};
use codeskimr_source::{GitCache, folder_sub_project, sub_folder};

use crate::consts::{
    DEBUG_CLONES, DEBUG_FILES, DEBUG_GROUPS, DEBUG_NAME, PROJECT_FILES_DIR, PROJECT_PATH_SEPARATOR,
};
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

/// One place of the program on this machine: where it lies and whether it is there now.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct LocalPlace {
    /// The path on the machine that runs the program.
    pub path: String,
    /// Whether the folder exists now (a clone may be gone before the first fetch or by hand).
    pub present: bool,
}

/// Where a Git project keeps its data on this machine (ADR 0255): the clone that the program
/// only reads, and the local project file folder that it writes.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct LocalPlaces {
    /// The clone of the repository.
    pub clone: LocalPlace,
    /// The folder of the local project file and the baseline.
    pub project_file: LocalPlace,
}

/// Finds the folder in which the files of a project lie.
#[derive(Clone)]
pub(crate) struct ProjectRoots {
    clones: GitCache,
    /// Tells where a sub project of a Git repository lies in the clone of its main project (ADR
    /// 0256); without it a Git project has no folder to read (fail closed).
    groups: Option<Arc<dyn ProjectGroups>>,
    files: PathBuf,
}

impl std::fmt::Debug for ProjectRoots {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct(DEBUG_NAME)
            .field(DEBUG_CLONES, &self.clones)
            .field(DEBUG_GROUPS, &self.groups.is_some())
            .field(DEBUG_FILES, &self.files)
            .finish()
    }
}

impl ProjectRoots {
    /// Roots that look for clones in the Git cache of `locations`.
    pub(crate) fn new(locations: &Locations) -> Self {
        Self {
            clones: GitCache::new(locations.git_cache()),
            groups: None,
            files: locations.data_dir.join(PROJECT_FILES_DIR),
        }
    }

    /// The same roots, with the sub projects of Git repositories read below their sub path.
    pub(crate) fn with_groups(mut self, groups: Arc<dyn ProjectGroups>) -> Self {
        self.groups = Some(groups);
        self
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

    /// The places of a Git project on this machine, nothing for a folder project (it lies where
    /// its user put it). Nothing is made: a folder that is not there yet is named, not created.
    pub(crate) fn local_places(&self, project: &Project) -> Option<LocalPlaces> {
        let ProjectSource::Git { url, branch, .. } = &project.source else {
            return None;
        };
        let place = |dir: PathBuf| LocalPlace {
            present: dir.is_dir(),
            path: path_text(&dir),
        };
        Some(LocalPlaces {
            clone: place(self.clones.checkout_dir(url, branch)),
            project_file: place(self.file_dir(project)),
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
        self.of_project(project)
            .ok_or_else(|| CodedError::new(code))
    }

    /// The folder of `project`: the folder of its source, and for a sub project of a Git
    /// repository its sub path in the clone. The sub path is checked at every call, no link is
    /// followed (ADR 0256, B2); a sub path that does not hold gives `None`. Roots built without
    /// the groups name no folder for a Git project (fail closed).
    pub(crate) fn of_project(&self, project: &Project) -> Option<FolderPath> {
        let clone = self.path_of(&project.source)?;
        if let (Some(groups), ProjectSource::Folder(_)) = (&self.groups, &project.source) {
            let placement = groups.placement(project.id).ok()?;
            let checked = match placement {
                Some(placement) => folder_sub_project(&clone, &placement.path)?,
                None => clone,
            };
            return FolderPath::new(path_text(&checked)).ok();
        }
        let placement = match (&self.groups, &project.source) {
            (Some(groups), ProjectSource::Git { .. }) => groups.placement(project.id).ok()?,
            // A Git project cannot be placed without the groups: reading the root of the clone
            // would skip the check of the sub path, so nothing is read.
            (None, ProjectSource::Git { .. }) => return None,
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

impl SourceRoots for ProjectRoots {
    fn root_of(&self, project: &Project) -> Option<SourceRoot> {
        Some(SourceRoot {
            code: self.of_project(project)?,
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

    /// A temporary data folder, its locations and the clone folder of the test repository in it.
    fn clone_setup() -> (tempfile::TempDir, Locations, PathBuf) {
        let root = tempfile::tempdir().unwrap();
        let places = locations(root.path());
        let (_, url, branch) = git();
        let clone = GitCache::new(places.git_cache()).checkout_dir(&url, &branch);
        (root, places, clone)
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
        let (_root, places, clone) = clone_setup();
        let (source, _, _) = git();
        std::fs::create_dir_all(&clone).unwrap();
        assert_eq!(ProjectRoots::new(&places).path_of(&source), Some(clone));
    }

    fn name(text: &str) -> codeskimr_domain::ProjectName {
        codeskimr_domain::ProjectName::new(text).unwrap()
    }

    fn memory_store() -> Arc<codeskimr_storage::SqliteStore> {
        Arc::new(
            codeskimr_storage::SqliteStore::open_in_memory(std::num::NonZeroU32::new(3).unwrap())
                .unwrap(),
        )
    }

    /// A store with a main project of the Git source and two sub projects.
    fn group() -> (Arc<codeskimr_storage::SqliteStore>, Vec<Project>) {
        use codeskimr_application::ports::{ProjectGroups, SubProjectRequest};
        let store = memory_store();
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
        let (_root, places, clone) = clone_setup();
        let (source, _, _) = git();
        std::fs::create_dir_all(clone.join("src/api")).unwrap();
        let (store, subs) = group();
        let roots = ProjectRoots::new(&places).with_groups(store);
        let found = roots.of_project(&subs[0]).unwrap();
        assert_eq!(Path::new(found.as_str()), clone.join("src").join("api"));
        // The folder of the other sub project is not in the clone (not in the sparse set).
        assert!(roots.of_project(&subs[1]).is_none());
        // Without the groups a Git project has no folder to read: nothing is read unchecked.
        assert!(ProjectRoots::new(&places).of_project(&subs[0]).is_none());
        assert_eq!(subs[0].source, source);
    }

    #[cfg(unix)]
    #[test]
    fn a_sub_path_that_became_a_link_is_not_read() {
        let (root, places, clone) = clone_setup();
        std::fs::create_dir_all(clone.join("src")).unwrap();
        std::fs::create_dir_all(root.path().join("elsewhere")).unwrap();
        std::os::unix::fs::symlink(root.path().join("elsewhere"), clone.join("src/api")).unwrap();
        let (store, subs) = group();
        let roots = ProjectRoots::new(&places).with_groups(store);
        assert!(roots.of_project(&subs[0]).is_none());
    }

    /// A store with a main project of a folder and its sub project `src/api` in it.
    fn folder_group(main: &Path) -> (Arc<codeskimr_storage::SqliteStore>, Project) {
        use codeskimr_application::ports::{ProjectGroups, SubProjectRequest};
        let store = memory_store();
        let folder = |dir: &Path| {
            ProjectSource::Folder(FolderPath::new(dir.to_string_lossy().into_owned()).unwrap())
        };
        let request = SubProjectRequest {
            name: name("api"),
            path: codeskimr_domain::RelativePath::new("src/api").unwrap(),
            source: folder(&main.join("src").join("api")),
        };
        let group = store
            .add_group(name("shop"), folder(main), &[request])
            .unwrap();
        (store, group.subs[0].clone())
    }

    #[cfg(unix)]
    #[test]
    fn a_sub_project_of_a_folder_is_checked_again_at_every_read() {
        let (root, places, _) = clone_setup();
        let main = root.path().join("main");
        std::fs::create_dir_all(main.join("src/api")).unwrap();
        let (store, sub) = folder_group(&main);
        let roots = ProjectRoots::new(&places).with_groups(store);
        assert!(roots.of_project(&sub).is_some());
        std::fs::remove_dir(main.join("src/api")).unwrap();
        std::fs::create_dir_all(root.path().join("elsewhere")).unwrap();
        std::os::unix::fs::symlink(root.path().join("elsewhere"), main.join("src/api")).unwrap();
        assert!(roots.of_project(&sub).is_none());
    }

    #[test]
    fn the_places_of_a_git_project_are_named_without_making_them() {
        let (_root, places, (source, url, branch)) = setup();
        let roots = ProjectRoots::new(&places);
        let project = shop(source);
        let clone = GitCache::new(places.git_cache()).checkout_dir(&url, &branch);
        let before = roots.local_places(&project).unwrap();
        assert_eq!(before.clone.path, path_text(&clone));
        assert!(!before.clone.present);
        assert_eq!(
            before.project_file.path,
            path_text(&places.data_dir.join(PROJECT_FILES_DIR).join("3"))
        );
        assert!(!before.project_file.present);
        assert!(!clone.exists(), "naming a place does not make it");
        std::fs::create_dir_all(&clone).unwrap();
        assert!(roots.local_places(&project).unwrap().clone.present);
    }

    #[test]
    fn a_folder_project_has_no_places_of_the_program() {
        let (_root, places, _) = setup();
        let folder = shop(ProjectSource::Folder(
            FolderPath::new(path_text(places.data_dir.as_path())).unwrap(),
        ));
        assert_eq!(ProjectRoots::new(&places).local_places(&folder), None);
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
        let store = memory_store();
        let main = codeskimr_application::ports::ProjectGroups::add_group(
            &*store,
            name("shop"),
            source,
            &[],
        )
        .unwrap()
        .main;
        let roots = ProjectRoots::new(&places).with_groups(store);
        let project = main;
        assert!(roots.root_of(&project).is_none());
        let clone = GitCache::new(places.git_cache()).checkout_dir(&url, &branch);
        std::fs::create_dir_all(&clone).unwrap();
        let place = roots.root_of(&project).unwrap();
        assert_eq!(place.code.as_str(), clone.to_str().unwrap());
        assert_ne!(place.files, place.code);
        assert!(
            place
                .files
                .as_str()
                .ends_with(&project.id.get().to_string())
        );
    }
}
