//! The examples of the lessons of the page "Design patterns" (ADR 0152) parse without a syntax
//! error with the shipped language packs. That they also compile is checked by hand when a lesson
//! is written.

use std::path::{Path, PathBuf};
use std::time::Duration;

use codeskimr_application::ids::IdSequence;
use codeskimr_application::ports::{AnalyzeRequest, DiscoveredFile, FileAnalyzer};
use codeskimr_domain::{ContentHash, FolderPath, LanguageId, RelativePath, SnapshotId};
use codeskimr_parsing::{LanguagePacks, TreeSitterAnalyzer};

type Outcome = Result<(), String>;

/// The language of the lesson file, the language pack and the extension of the example.
const LANGUAGES: [(&str, &str, &str); 3] = [
    ("rust", "rust", "rs"),
    ("typescript", "typescript", "ts"),
    ("python", "python", "py"),
];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// Whether the code parses without a syntax error as a file of the given pack.
fn parses(code: &str, pack: &str, extension: &str) -> Result<bool, String> {
    let dir = std::env::temp_dir().join(format!("codeskimr-lesson-{pack}"));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let name = format!("lesson.{extension}");
    std::fs::write(dir.join(&name), code).map_err(|e| e.to_string())?;
    let packs = LanguagePacks::load(&repo_root().join("languages")).map_err(|e| e.to_string())?;
    let file = DiscoveredFile {
        path: RelativePath::new(&name).map_err(|e| e.to_string())?,
        language: LanguageId::new(pack).map_err(|e| e.to_string())?,
        content_hash: ContentHash::new("hash").map_err(|e| e.to_string())?,
        changed: true,
    };
    let root = FolderPath::new(dir.to_string_lossy()).map_err(|e| e.to_string())?;
    let ids = IdSequence::starting_at(1);
    let request = AnalyzeRequest {
        root: &root,
        snapshot: SnapshotId::new(1),
        file: &file,
        ids: &ids,
        packages: &[],
        starting_folder: None,
    };
    let facts = TreeSitterAnalyzer::new(packs, Duration::from_secs(5))
        .analyze(&request)
        .map_err(|e| format!("{e:?}"))?;
    std::fs::remove_dir_all(&dir).ok();
    Ok(!facts.file.has_syntax_errors())
}

#[test]
fn every_example_of_every_lesson_parses_without_a_syntax_error() -> Outcome {
    let dir = repo_root().join("patterns");
    let mut checked = 0;
    for entry in std::fs::read_dir(&dir)
        .map_err(|e| e.to_string())?
        .flatten()
    {
        let text = std::fs::read_to_string(entry.path()).map_err(|e| e.to_string())?;
        let lesson: toml::Table = text.parse().map_err(|e: toml::de::Error| e.to_string())?;
        let code = lesson
            .get("code")
            .and_then(toml::Value::as_table)
            .ok_or("no code table")?;
        for (key, pack, extension) in LANGUAGES {
            for side in ["before", "after"] {
                let source = code
                    .get(key)
                    .and_then(|c| c.get(side))
                    .and_then(toml::Value::as_str)
                    .ok_or_else(|| format!("{:?}: no {side} code in {key}", entry.file_name()))?;
                if !parses(source, pack, extension)? {
                    return Err(format!(
                        "{:?}: the {side} code in {key} has a syntax error",
                        entry.file_name()
                    ));
                }
                checked += 1;
            }
        }
    }
    assert!(checked >= 30, "only {checked} examples were checked");
    Ok(())
}
