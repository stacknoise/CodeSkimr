//! Tests of the lessons of the page "Design patterns" (ADR 0152): the checked-in lessons are
//! valid, and a broken lesson is refused with a message that names the fault.

use std::path::{Path, PathBuf};

use codeskimr_codegen::i18n::{self, Catalog};
use codeskimr_codegen::lessons;

type Outcome = Result<(), String>;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn catalog() -> Result<Catalog, String> {
    i18n::load(&repo_root()).map_err(|p| p.join("; "))
}

/// A folder with the one lesson file `text`, and the problems that loading it finds.
fn problems_of(name: &str, text: &str) -> Result<Vec<String>, String> {
    let root = std::env::temp_dir().join(format!("codeskimr-lessons-{name}"));
    let dir = root.join("patterns");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::fs::write(dir.join("x.toml"), text).map_err(|e| e.to_string())?;
    let result = lessons::load(&root, &catalog()?);
    std::fs::remove_dir_all(&root).ok();
    Ok(result.err().unwrap_or_default())
}

fn observer() -> Result<String, String> {
    std::fs::read_to_string(repo_root().join("patterns/observer.toml")).map_err(|e| e.to_string())
}

#[test]
fn the_checked_in_lessons_are_valid_and_rendered() -> Outcome {
    let loaded = lessons::load(&repo_root(), &catalog()?).map_err(|p| p.join("; "))?;
    let text = lessons::render_ts(&loaded);
    assert!(loaded.len() >= 2);
    assert!(text.contains("id: \"observer\""));
    assert!(text.contains("I18N_KEYS.PATTERNS_OBSERVER_STEP_1_TEXT"));
    Ok(())
}

#[test]
fn lines_outside_the_code_are_refused() -> Outcome {
    let broken = observer()?.replacen("rust = [1, 4]", "rust = [1, 40]", 1);
    let found = problems_of("lines", &broken)?;
    assert!(
        found
            .iter()
            .any(|p| p.contains("marks lines 1 to 40 in rust")),
        "{found:?}"
    );
    Ok(())
}

#[test]
fn a_missing_text_is_named() -> Outcome {
    let broken = observer()?.replace("id = \"observer\"", "id = \"observerx\"");
    let found = problems_of("key", &broken)?;
    assert!(
        found
            .iter()
            .any(|p| p.contains("patterns-observerx-title is missing")),
        "{found:?}"
    );
    Ok(())
}

#[test]
fn an_unknown_box_and_a_missing_language_are_refused() -> Outcome {
    let broken = observer()?.replacen("nodes = [\"iface\"]", "nodes = [\"nowhere\"]", 1);
    assert!(
        problems_of("node", &broken)?
            .iter()
            .any(|p| p.contains("unknown box nowhere"))
    );
    let no_python = observer()?.replace("[code.python]", "[code.cobol]");
    assert!(
        problems_of("lang", &no_python)?
            .iter()
            .any(|p| p.contains("no code in python"))
    );
    Ok(())
}
