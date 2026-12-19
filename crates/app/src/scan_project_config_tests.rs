//! Which file a scan reads its `.codeskimr.toml` from: the project folder, or for a Git project
//! the local file in the data folder and never a file of the repository (ADR 0255).

use codeskimr_cli::GlobalOptions;
use codeskimr_domain::{
    BranchName, FolderPath, GitUrl, Project, ProjectId, ProjectName, ProjectSource,
};
use codeskimr_source::GitCache;

use super::project_config;
use crate::consts::PROJECT_FILES_DIR;
use crate::locations::Locations;
use crate::project_roots::tests::locations;

const REPOSITORY: &str = "https://example.org/shop.git";
const BRANCH: &str = "main";
const PROJECT_FILE: &str = ".codeskimr.toml";
const EXCLUDING: &str = "[scan]\nexcluded_folders = [\"vendor\"]\n";
const EXCLUDED: &str = "vendor";
const OTHER: &str = "[scan]\nexcluded_folders = [\"third_party\"]\n";
const OTHER_EXCLUDED: &str = "third_party";
const PROJECT: u64 = 7;

fn project(source: ProjectSource) -> Project {
    Project {
        id: ProjectId::new(PROJECT),
        name: ProjectName::new("shop").unwrap(),
        source,
        layers: Vec::new(),
    }
}

fn git() -> (GitUrl, BranchName) {
    (
        GitUrl::new(REPOSITORY).unwrap(),
        BranchName::new(BRANCH).unwrap(),
    )
}

fn git_project() -> Project {
    let (url, branch) = git();
    project(ProjectSource::Git {
        url,
        branch,
        credential: None,
    })
}

/// A clone of the Git project whose repository holds a project file that excludes `vendor`.
fn clone_with_a_file(locations: &Locations) {
    let (url, branch) = git();
    let clone = GitCache::new(locations.git_cache()).checkout_dir(&url, &branch);
    std::fs::create_dir_all(&clone).unwrap();
    std::fs::write(clone.join(PROJECT_FILE), EXCLUDING).unwrap();
}

#[test]
fn a_folder_project_reads_the_file_of_its_folder() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join(PROJECT_FILE), EXCLUDING).unwrap();
    let folder = FolderPath::new(root.path().to_str().unwrap()).unwrap();
    let config = project_config(
        &project(ProjectSource::Folder(folder)),
        &GlobalOptions::default(),
        &locations(root.path()),
    )
    .unwrap();
    assert_eq!(config.scan.excluded_folders, [EXCLUDED]);
}

#[test]
fn a_git_project_reads_its_local_file_and_not_the_one_in_the_clone() {
    let root = tempfile::tempdir().unwrap();
    let locations = locations(root.path());
    clone_with_a_file(&locations);
    let local = locations
        .data_dir
        .join(PROJECT_FILES_DIR)
        .join(PROJECT.to_string());
    std::fs::create_dir_all(&local).unwrap();
    std::fs::write(local.join(PROJECT_FILE), OTHER).unwrap();
    let config = project_config(&git_project(), &GlobalOptions::default(), &locations).unwrap();
    assert_eq!(config.scan.excluded_folders, [OTHER_EXCLUDED]);
}

#[test]
fn a_git_project_without_a_local_file_ignores_the_file_of_the_clone() {
    let root = tempfile::tempdir().unwrap();
    let locations = locations(root.path());
    clone_with_a_file(&locations);
    let config = project_config(&git_project(), &GlobalOptions::default(), &locations).unwrap();
    assert!(!config.scan.excluded_folders.iter().any(|f| f == EXCLUDED));
}
