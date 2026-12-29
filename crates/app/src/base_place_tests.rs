//! Tests of the place of a base scan in its repository (issue #2512; tests only).

use std::fs;
use std::path::Path;

use codeskimr_domain::{BranchName, FolderPath, GitUrl, Placement, ProjectSource, RelativePath};

use super::base_place;

fn folder_source(path: &Path) -> ProjectSource {
    ProjectSource::Folder(FolderPath::new(path.to_string_lossy().into_owned()).unwrap())
}

fn placed(path: &str) -> Placement {
    Placement {
        parent: None,
        path: RelativePath::new(path).unwrap(),
    }
}

#[test]
fn a_sub_folder_finds_the_repository_above_and_names_itself_once() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join(".git")).unwrap();
    let web = root.path().join("src").join("web");
    fs::create_dir_all(&web).unwrap();
    let place = base_place(&folder_source(&web), web.clone(), Some(&placed("src/web"))).unwrap();
    assert_eq!(place.clone, root.path());
    assert_eq!(place.sub.unwrap().as_str(), "src/web");
}

#[test]
fn a_sub_folder_with_a_history_of_its_own_is_the_whole_tree() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join(".git")).unwrap();
    let web = root.path().join("web");
    fs::create_dir_all(web.join(".git")).unwrap();
    let place = base_place(&folder_source(&web), web.clone(), Some(&placed("web"))).unwrap();
    assert_eq!(place.clone, web);
    assert!(place.sub.is_none());
}

#[test]
fn a_folder_without_a_repository_stays_where_it_is() {
    let root = tempfile::tempdir().unwrap();
    let web = root.path().join("web");
    fs::create_dir_all(&web).unwrap();
    let place = base_place(&folder_source(&web), web.clone(), Some(&placed("web"))).unwrap();
    assert_eq!(place.clone, web);
    assert!(place.sub.is_none());
}

#[test]
fn a_git_sub_project_keeps_the_sub_path_of_its_placement() {
    let source = ProjectSource::Git {
        url: GitUrl::new("https://example.com/team/shop.git").unwrap(),
        branch: BranchName::new("main").unwrap(),
        credential: None,
    };
    let clone = Path::new("clone");
    let place = base_place(&source, clone.to_path_buf(), Some(&placed("src/web"))).unwrap();
    assert_eq!(place.clone, clone);
    assert_eq!(place.sub.unwrap().as_str(), "src/web");
}

#[test]
fn a_repository_above_the_main_project_is_none_of_the_project() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join(".git")).unwrap();
    // The main project is `shop`, below the repository: the search ends there and finds nothing.
    let web = root.path().join("shop").join("web");
    fs::create_dir_all(&web).unwrap();
    let place = base_place(&folder_source(&web), web.clone(), Some(&placed("web"))).unwrap();
    assert_eq!(place.clone, web);
    assert!(place.sub.is_none());
}

#[test]
fn the_main_folder_itself_may_hold_the_repository() {
    let root = tempfile::tempdir().unwrap();
    let shop = root.path().join("shop");
    fs::create_dir_all(shop.join(".git")).unwrap();
    let web = shop.join("web");
    fs::create_dir_all(&web).unwrap();
    let place = base_place(&folder_source(&web), web.clone(), Some(&placed("web"))).unwrap();
    assert_eq!(place.clone, shop);
    assert_eq!(place.sub.unwrap().as_str(), "web");
}
