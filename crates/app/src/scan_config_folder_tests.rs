//! Which folder a scan reads its `.codeskimr.toml` from: the project folder, or for a Git source
//! the clone of an earlier scan (blueprint section 14).

use std::path::Path;

use codeskimr_cli::GlobalOptions;
use codeskimr_domain::{BranchName, FolderPath, GitUrl, ProjectSource};
use codeskimr_source::GitCache;

use super::config_folder;
use crate::config_files;
use crate::locations::Locations;

const REPOSITORY: &str = "https://example.org/shop.git";
const BRANCH: &str = "main";
const PROJECT_FILE: &str = ".codeskimr.toml";
const EXCLUDING: &str = "[scan]\nexcluded_folders = [\"vendor\"]\n";
const EXCLUDED: &str = "vendor";

fn locations(root: &Path) -> Locations {
    Locations {
        bases: Vec::new(),
        program_dir: None,
        user_config: None,
        languages_dir: root.join("languages"),
        data_dir: root.join("data"),
    }
}

fn git() -> (GitUrl, BranchName) {
    (
        GitUrl::new(REPOSITORY).unwrap(),
        BranchName::new(BRANCH).unwrap(),
    )
}

fn git_source() -> ProjectSource {
    let (url, branch) = git();
    ProjectSource::Git {
        url,
        branch,
        credential: None,
    }
}

#[test]
fn a_folder_project_reads_the_file_of_its_folder() {
    let root = tempfile::tempdir().unwrap();
    let folder = FolderPath::new(root.path().to_str().unwrap()).unwrap();
    let source = ProjectSource::Folder(folder);
    assert_eq!(
        config_folder(&source, &locations(root.path())),
        Some(root.path().to_path_buf())
    );
}

#[test]
fn a_git_project_has_no_file_before_its_first_clone() {
    let root = tempfile::tempdir().unwrap();
    assert_eq!(config_folder(&git_source(), &locations(root.path())), None);
}

#[test]
fn a_git_project_reads_the_file_of_its_clone() {
    let root = tempfile::tempdir().unwrap();
    let locations = locations(root.path());
    let (url, branch) = git();
    let clone = GitCache::new(locations.git_cache()).checkout_dir(&url, &branch);
    std::fs::create_dir_all(&clone).unwrap();
    std::fs::write(clone.join(PROJECT_FILE), EXCLUDING).unwrap();
    let folder = config_folder(&git_source(), &locations);
    assert_eq!(folder.as_deref(), Some(clone.as_path()));
    let config =
        config_files::load(&locations, &GlobalOptions::default(), folder.as_deref()).unwrap();
    assert_eq!(config.scan.excluded_folders, [EXCLUDED]);
}
