//! The bridges of a project over its project file and the symbols of a snapshot (ADR 0126).

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use codeskimr_application::bridges::{BridgeLinks, RuleOutcome};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{BridgeSymbols, StoredSymbol};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{
    BranchName, FolderPath, GitUrl, Project, ProjectId, ProjectName, ProjectSource, SnapshotId,
    SymbolId,
};

use crate::bridge_links::StoredBridges;

const SNAPSHOT: SnapshotId = SnapshotId::new(1);
const RULES: &str = r#"
[[bridges.rule]]
name = "orders"
kind = "route"
contract = "GET /api/orders"
[bridges.rule.provider]
symbols = ["Api.Orders.Get"]
[bridges.rule.consumer]
symbols = ["web.getOrder"]
"#;

/// Two symbols, one of each side, and a count of how often they were read.
#[derive(Default)]
struct Symbols {
    reads: AtomicUsize,
}

impl BridgeSymbols for Symbols {
    fn bridge_symbols(&self, _: SnapshotId) -> Result<Vec<StoredSymbol>, CodedError> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        let symbol = |id: u64, language: &str, path: &str, name: &str| StoredSymbol {
            id: SymbolId::new(id),
            language: language.to_owned(),
            path: path.to_owned(),
            qualified_name: name.to_owned(),
        };
        Ok(vec![
            symbol(1, "csharp", "Api/Orders.cs", "Api.Orders.Get"),
            symbol(2, "typescript", "web/orders.ts", "web.getOrder"),
        ])
    }
}

fn project(source: ProjectSource) -> Project {
    Project {
        id: ProjectId::new(1),
        name: ProjectName::new("shop").unwrap(),
        source,
        layers: Vec::new(),
    }
}

fn folder_with(text: Option<&str>) -> (tempfile::TempDir, Project) {
    let root = tempfile::tempdir().unwrap();
    if let Some(text) = text {
        std::fs::write(root.path().join(".codeskimr.toml"), text).unwrap();
    }
    let path = FolderPath::new(root.path().to_str().unwrap()).unwrap();
    (root, project(ProjectSource::Folder(path)))
}

fn bridges() -> (Arc<Symbols>, StoredBridges) {
    let symbols = Arc::new(Symbols::default());
    (symbols.clone(), StoredBridges::new(symbols))
}

#[test]
fn a_project_without_rules_reads_no_symbols() {
    let (_root, project) = folder_with(None);
    let (symbols, bridges) = bridges();
    let view = bridges.view(&project, SNAPSHOT).unwrap();
    assert_eq!(view.outcomes.len(), 0);
    assert_eq!(symbols.reads.load(Ordering::SeqCst), 0);
}

#[test]
fn a_git_project_has_no_bridges() {
    let source = ProjectSource::Git {
        url: GitUrl::new("https://example.org/shop.git").unwrap(),
        branch: BranchName::new("main").unwrap(),
        credential: None,
    };
    let (symbols, bridges) = bridges();
    let view = bridges.view(&project(source), SNAPSHOT).unwrap();
    assert_eq!(view.bridges.rule.len(), 0);
    assert_eq!(symbols.reads.load(Ordering::SeqCst), 0);
}

#[test]
fn the_rules_of_the_project_file_link_the_symbols_of_the_snapshot() {
    let (_root, project) = folder_with(Some(RULES));
    let (symbols, bridges) = bridges();
    let view = bridges.view(&project, SNAPSHOT).unwrap();
    let RuleOutcome::Linked(links) = &view.outcomes[0] else {
        panic!("the rule links");
    };
    assert_eq!(
        (links[0].from, links[0].to),
        (SymbolId::new(2), SymbolId::new(1))
    );
    bridges.view(&project, SNAPSHOT).unwrap();
    assert_eq!(
        symbols.reads.load(Ordering::SeqCst),
        1,
        "the second question is answered from memory"
    );
}

#[test]
fn a_project_file_that_cannot_be_read_is_a_coded_error() {
    let (_root, project) = folder_with(Some("[bridges\nbroken"));
    let (_symbols, bridges) = bridges();
    let error = bridges.view(&project, SNAPSHOT).unwrap_err();
    assert!(matches!(
        error.code(),
        ErrorCode::ConfigParseFailed | ErrorCode::ConfigInvalidValue
    ));
}
