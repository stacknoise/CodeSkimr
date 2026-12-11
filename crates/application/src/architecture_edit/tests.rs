//! Tests of the edits of layers and rules by agents (ADR 0188).

use std::sync::Mutex;

use codeskimr_codes::{Coded, ErrorCode};

use super::*;
use crate::config::ForbidRule;
use crate::ports::FileText;

const PROJECT: ProjectId = ProjectId::new(1);
const START: &str = "# my notes\n[scan]\nheader_language = \"c\"\n\n[[layers]]\nname = \"ui\"\nnamespaces = [\"app.ui\"]\n\n[[layers]]\nname = \"core\"\nnamespaces = [\"app.core\"]\n\n[rules]\ncycles = \"deny\"\n";

struct Setting(Mutex<ArchitectureWrite>);

impl ArchitectureSettings for Setting {
    fn architecture_write(&self, _: ProjectId) -> Result<ArchitectureWrite, CodedError> {
        Ok(*self.0.lock().unwrap())
    }
    fn set_architecture_write(&self, _: ProjectId, v: ArchitectureWrite) -> Result<(), CodedError> {
        *self.0.lock().unwrap() = v;
        Ok(())
    }
}

struct File(Mutex<String>);

impl ProjectFileText for File {
    fn read(&self, _: ProjectId) -> Result<FileText, CodedError> {
        let text = self.0.lock().unwrap().clone();
        let version = text.len().to_string() + &text;
        Ok(FileText { text, version })
    }
    fn replace(&self, p: ProjectId, expected: &str, text: &str) -> Result<(), CodedError> {
        if self.read(p)?.version != expected {
            return Err(CodedError::new(ErrorCode::ProjectFileChanged));
        }
        *self.0.lock().unwrap() = text.to_owned();
        Ok(())
    }
}

fn service(mode: ArchitectureWrite) -> (ArchitectureEdits, Arc<File>) {
    let file = Arc::new(File(Mutex::new(START.to_owned())));
    let setting = Arc::new(Setting(Mutex::new(mode)));
    (ArchitectureEdits::new(setting, file.clone()), file)
}

fn code(error: &CodedError) -> ErrorCode {
    error.code()
}

fn forbid() -> Rules {
    Rules {
        cycles: crate::config::CycleRule::Deny,
        forbid: vec![ForbidRule {
            from: "app.core".to_owned(),
            to: "app.ui".to_owned(),
            reason: Some("core is below ui".to_owned()),
        }],
        public_api: Vec::new(),
    }
}

fn add_rules() -> ArchitectureEdit {
    ArchitectureEdit {
        layers: None,
        rules: Some(forbid()),
    }
}

fn drop_cycles() -> ArchitectureEdit {
    let mut rules = forbid();
    rules.cycles = crate::config::CycleRule::Off;
    ArchitectureEdit {
        layers: None,
        rules: Some(rules),
    }
}

#[test]
fn off_refuses_preview_and_apply() {
    let (edits, file) = service(ArchitectureWrite::Off);
    let seen = edits.preview(PROJECT, &add_rules()).unwrap_err();
    assert_eq!(code(&seen), ErrorCode::ArchitectureWriteNotAllowed);
    let seen = edits.apply(PROJECT, &add_rules(), "x").unwrap_err();
    assert_eq!(code(&seen), ErrorCode::ArchitectureWriteNotAllowed);
    assert_eq!(*file.0.lock().unwrap(), START);
}

#[test]
fn preview_writes_nothing_and_lists_changes() {
    let (edits, file) = service(ArchitectureWrite::Strengthen);
    let preview = edits.preview(PROJECT, &add_rules()).unwrap();
    assert_eq!(*file.0.lock().unwrap(), START);
    assert_eq!(preview.changes.len(), 1);
    assert!(!preview.weakens());
    assert!(preview.diff.unwrap().contains("+ [[rules.forbid]]"));
}

#[test]
fn apply_needs_the_digest_of_the_preview() {
    let (edits, file) = service(ArchitectureWrite::Strengthen);
    let wrong = edits.apply(PROJECT, &add_rules(), "nope").unwrap_err();
    assert_eq!(code(&wrong), ErrorCode::ArchitecturePreviewMismatch);
    assert_eq!(*file.0.lock().unwrap(), START);
    let digest = edits.preview(PROJECT, &add_rules()).unwrap().digest;
    edits.apply(PROJECT, &add_rules(), &digest).unwrap();
    assert!(file.0.lock().unwrap().contains("[[rules.forbid]]"));
}

#[test]
fn a_changed_file_voids_the_digest() {
    let (edits, file) = service(ArchitectureWrite::Full);
    let digest = edits.preview(PROJECT, &add_rules()).unwrap().digest;
    file.0.lock().unwrap().push_str("# edited meanwhile\n");
    let seen = edits.apply(PROJECT, &add_rules(), &digest).unwrap_err();
    assert_eq!(code(&seen), ErrorCode::ArchitecturePreviewMismatch);
}

#[test]
fn the_rest_of_the_file_stays() {
    let (edits, file) = service(ArchitectureWrite::Full);
    let digest = edits.preview(PROJECT, &add_rules()).unwrap().digest;
    edits.apply(PROJECT, &add_rules(), &digest).unwrap();
    let text = file.0.lock().unwrap().clone();
    assert!(text.starts_with("# my notes\n[scan]\nheader_language = \"c\"\n"));
    assert!(text.contains("name = \"ui\"") && text.contains("name = \"core\""));
}

#[test]
fn strengthen_refuses_loosening_and_full_allows_it() {
    let (edits, file) = service(ArchitectureWrite::Strengthen);
    let preview = edits.preview(PROJECT, &drop_cycles()).unwrap();
    assert!(preview.weakens());
    let seen = edits
        .apply(PROJECT, &drop_cycles(), &preview.digest)
        .unwrap_err();
    assert_eq!(code(&seen), ErrorCode::ArchitectureWeakeningNotAllowed);
    assert_eq!(*file.0.lock().unwrap(), START);
    edits.set_mode(PROJECT, ArchitectureWrite::Full).unwrap();
    let digest = edits.preview(PROJECT, &drop_cycles()).unwrap().digest;
    edits.apply(PROJECT, &drop_cycles(), &digest).unwrap();
    assert!(!file.0.lock().unwrap().contains("cycles"));
}

#[test]
fn removing_a_layer_or_widening_may_use_is_loosening() {
    let (edits, _) = service(ArchitectureWrite::Full);
    let one = LayerRule {
        name: "ui".to_owned(),
        namespaces: vec!["app.ui".to_owned()],
        may_use: None,
    };
    let edit = ArchitectureEdit {
        layers: Some(vec![one]),
        rules: None,
    };
    let preview = edits.preview(PROJECT, &edit).unwrap();
    assert!(
        preview
            .changes
            .iter()
            .any(|c| c.weakens && c.name == "core")
    );
}

#[test]
fn narrowing_may_use_strengthens() {
    let (edits, _) = service(ArchitectureWrite::Strengthen);
    let layer = |name: &str, space: &str, may: Option<Vec<String>>| LayerRule {
        name: name.to_owned(),
        namespaces: vec![space.to_owned()],
        may_use: may,
    };
    let edit = ArchitectureEdit {
        layers: Some(vec![
            layer("ui", "app.ui", Some(vec!["core".to_owned()])),
            layer("core", "app.core", Some(Vec::new())),
        ]),
        rules: None,
    };
    let preview = edits.preview(PROJECT, &edit).unwrap();
    assert!(!preview.changes.is_empty() && !preview.weakens());
}

#[test]
fn an_empty_or_hidden_text_is_refused() {
    let (edits, _) = service(ArchitectureWrite::Full);
    let empty = ArchitectureEdit {
        layers: None,
        rules: None,
    };
    assert_eq!(
        code(&edits.preview(PROJECT, &empty).unwrap_err()),
        ErrorCode::ConfigInvalidValue
    );
    let mut rules = forbid();
    rules.forbid[0].reason = Some("fine\u{202E}gnp".to_owned());
    let hidden = ArchitectureEdit {
        layers: None,
        rules: Some(rules),
    };
    assert_eq!(
        code(&edits.preview(PROJECT, &hidden).unwrap_err()),
        ErrorCode::ConfigInvalidValue
    );
}

#[test]
fn too_many_writes_are_stopped() {
    let (edits, _) = service(ArchitectureWrite::Full);
    let mut flip = false;
    for _ in 0..MAX_WRITES_PER_WINDOW {
        let edit = if flip { add_rules() } else { drop_cycles() };
        flip = !flip;
        let digest = edits.preview(PROJECT, &edit).unwrap().digest;
        edits.apply(PROJECT, &edit, &digest).unwrap();
    }
    let edit = if flip { add_rules() } else { drop_cycles() };
    let digest = edits.preview(PROJECT, &edit).unwrap().digest;
    let seen = edits.apply(PROJECT, &edit, &digest).unwrap_err();
    assert_eq!(code(&seen), ErrorCode::ArchitectureTooManyWrites);
}
