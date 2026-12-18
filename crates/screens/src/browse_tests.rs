use codeskimr_application::cancel::CancelToken;
use codeskimr_application::registry::CommandExt;
use codeskimr_domain::{LanguageId, Principal};
use serde_json::json;

use super::*;
use codeskimr_application::ports::BrowsedLanguage;

/// Answers with the folders it was given and never touches the disk.
struct Told(Vec<BrowsedFolder>);

impl FolderBrowser for Told {
    fn browse(&self, _: &FolderPath, _: &CancelToken) -> Result<Vec<BrowsedFolder>, CodedError> {
        Ok(self.0.clone())
    }
}

/// Takes a text starting with `http` for a Git address and every other text for a folder.
struct Typed;

impl BrowseSource for Typed {
    fn folder(&self, text: &str) -> Result<Option<FolderPath>, CodedError> {
        if text.starts_with("http") {
            return Ok(None);
        }
        Ok(FolderPath::new(text.to_owned()).ok())
    }
}

fn folder(path: &str, markers: &[&str]) -> BrowsedFolder {
    BrowsedFolder {
        path: path.to_owned(),
        files: 2,
        lines: 30,
        languages: vec![BrowsedLanguage {
            language: LanguageId::new("rust").unwrap(),
            files: 2,
        }],
        markers: markers.iter().map(|name| (*name).to_owned()).collect(),
    }
}

fn command() -> BrowseProject {
    let found = vec![
        folder("", &[]),
        folder("src", &[]),
        folder("src/backend", &["Shop.csproj"]),
        folder("src/backend/api", &[]),
        folder("src/web", &[]),
    ];
    BrowseProject {
        browser: Arc::new(Told(found)),
        source: Arc::new(Typed),
        max_entries: 64,
    }
}

fn ask(input: serde_json::Value) -> Result<serde_json::Value, CodedError> {
    let input: BrowseInput = serde_json::from_value(input).unwrap();
    let out = command().run(&Principal::local_owner(), input)?;
    Ok(serde_json::to_value(out).unwrap())
}

fn blocked(answer: &serde_json::Value, path: &str) -> serde_json::Value {
    let list = answer["folders"].as_array().unwrap();
    list.iter().find(|f| f["path"] == path).unwrap()["blocked"].clone()
}

#[test]
fn each_folder_carries_its_counts_and_a_suggestion_when_it_has_a_marker() {
    let answer = ask(json!({ "source": "/work/shop" })).unwrap();
    assert_eq!(answer["supported"], true);
    assert_eq!(answer["root"], "/work/shop");
    let list = answer["folders"].as_array().unwrap();
    let backend = list.iter().find(|f| f["path"] == "src/backend").unwrap();
    assert_eq!(backend["files"], 2);
    assert_eq!(backend["lines"], 30);
    assert_eq!(backend["languages"][0]["language"], "rust");
    assert_eq!(backend["markers"], json!(["Shop.csproj"]));
    assert_eq!(backend["suggested"], true);
    assert_eq!(list[1]["suggested"], false);
}

#[test]
fn nothing_is_blocked_for_a_new_main_project() {
    let answer = ask(json!({ "source": "/work/shop" })).unwrap();
    assert!(
        answer["folders"]
            .as_array()
            .unwrap()
            .iter()
            .all(|f| f["blocked"].is_null())
    );
}

#[test]
fn a_taken_folder_blocks_the_folders_above_and_below_it() {
    let answer = ask(json!({ "source": "/work/shop", "taken": ["src/backend"] })).unwrap();
    assert_eq!(
        blocked(&answer, "src/backend"),
        json!({ "reason": "same", "by": "src/backend" })
    );
    assert_eq!(
        blocked(&answer, "src/backend/api"),
        json!({ "reason": "inside", "by": "src/backend" })
    );
    assert_eq!(
        blocked(&answer, "src"),
        json!({ "reason": "contains", "by": "src/backend" })
    );
    assert!(blocked(&answer, "src/web").is_null());
    assert!(blocked(&answer, "").is_null());
}

#[test]
fn a_taken_path_that_leaves_the_source_is_refused() {
    assert!(ask(json!({ "source": "/work/shop", "taken": ["../elsewhere"] })).is_err());
}

#[test]
fn a_git_address_cannot_be_browsed_yet() {
    let answer = ask(json!({ "source": "https://example.com/team/shop.git" })).unwrap();
    assert_eq!(answer["supported"], false);
    assert_eq!(answer["folders"], json!([]));
}

#[test]
fn a_caller_without_the_right_to_register_projects_is_refused() {
    let input = BrowseInput {
        source: "/work/shop".to_owned(),
        taken: Vec::new(),
    };
    let reader = Principal::limited(codeskimr_domain::PermissionSet::default());
    assert!(command().run(&reader, input).is_err());
}
