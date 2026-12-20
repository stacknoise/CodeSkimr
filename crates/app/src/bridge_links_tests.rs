//! The bridges of a project over its project file and the symbols of a snapshot (ADR 0126).

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use codeskimr_application::bridges::{BridgeLinks, RuleOutcome};
use codeskimr_application::config::Config;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{BridgeSymbols, StoredSymbol};
use codeskimr_application::ports::{ProjectGroups, SubProjectRequest};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{
    BranchName, Direction, FolderPath, GitUrl, Project, ProjectId, ProjectName, ProjectSource,
    SnapshotId, SymbolId,
};

use codeskimr_domain::RelativePath;
use codeskimr_storage::SqliteStore;

use crate::bridge_links::StoredBridges;
use crate::consts::PROJECT_FILES_DIR;
use crate::project_roots::{ProjectRoots, tests::locations};

const SNAPSHOT: SnapshotId = SnapshotId::new(1);
const NO_DATA: &str = "no-such-data-folder";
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

/// Bridges whose local project files of Git projects lie below `data`.
fn bridges_in(data: &std::path::Path) -> (Arc<Symbols>, StoredBridges) {
    let symbols = Arc::new(Symbols::default());
    let roots = ProjectRoots::new(&locations(data));
    (symbols.clone(), StoredBridges::new(symbols, roots))
}

fn bridges() -> (Arc<Symbols>, StoredBridges) {
    bridges_in(std::path::Path::new(NO_DATA))
}

#[test]
fn a_project_without_rules_reads_no_symbols() {
    let (_root, project) = folder_with(None);
    let (symbols, bridges) = bridges();
    let view = bridges.view(&project, SNAPSHOT).unwrap();
    assert_eq!(view.outcomes.len(), 0);
    assert_eq!(symbols.reads.load(Ordering::SeqCst), 0);
}

fn git_project() -> Project {
    project(ProjectSource::Git {
        url: GitUrl::new("https://example.org/shop.git").unwrap(),
        branch: BranchName::new("main").unwrap(),
        credential: None,
    })
}

#[test]
fn a_git_project_without_a_local_file_has_no_bridges() {
    let (symbols, bridges) = bridges();
    let view = bridges.view(&git_project(), SNAPSHOT).unwrap();
    assert_eq!(view.bridges.rule.len(), 0);
    assert_eq!(symbols.reads.load(Ordering::SeqCst), 0);
}

#[test]
fn a_git_project_reads_the_rules_of_its_local_file() {
    let data = tempfile::tempdir().unwrap();
    let project = git_project();
    let dir = data
        .path()
        .join("data")
        .join(PROJECT_FILES_DIR)
        .join(project.id.get().to_string());
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(".codeskimr.toml"), RULES).unwrap();
    let (_, bridges) = bridges_in(data.path());
    let view = bridges.view(&project, SNAPSHOT).unwrap();
    assert!(matches!(view.outcomes[0], RuleOutcome::Linked(_)));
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

const MAIN_RULES: &str = r#"
[[bridges.rule]]
name = "orders"
kind = "route"
contract = "GET /api/orders"
[bridges.rule.provider]
project = "backend"
symbols = ["Api.Orders.Get"]
[bridges.rule.consumer]
project = "NAMES"
symbols = ["web.getOrder"]
"#;

/// A main project in a folder with the rules `rules` and two sub projects that were not scanned.
fn main_with(rules: &str) -> (tempfile::TempDir, StoredBridges, Project) {
    let (root, _store, links, main) = main_in_store(rules);
    (root, links, main)
}

/// Like `main_with`, with the store the projects are in.
fn main_in_store(rules: &str) -> (tempfile::TempDir, Arc<SqliteStore>, StoredBridges, Project) {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join(".codeskimr.toml"), rules).unwrap();
    let main = root.path().to_str().unwrap();
    let store = Arc::new(SqliteStore::open_in_memory(std::num::NonZeroU32::MIN).unwrap());
    let request = |name: &str| SubProjectRequest {
        name: ProjectName::new(name).unwrap(),
        path: RelativePath::new(name).unwrap(),
        source: ProjectSource::Folder(FolderPath::new(format!("{main}/{name}")).unwrap()),
    };
    let group = store
        .add_group(
            ProjectName::new("shop").unwrap(),
            ProjectSource::Folder(FolderPath::new(main).unwrap()),
            &[request("backend"), request("web")],
        )
        .unwrap();
    let config = Config::defaults().unwrap();
    let links =
        StoredBridges::over_projects(&store, ProjectRoots::new(&locations(root.path())), &config);
    (root, store, links, group.main)
}

#[test]
fn the_bridges_of_a_main_project_name_its_sub_projects_and_wait_for_their_scans() {
    let (_root, links, main) = main_with(&MAIN_RULES.replace("NAMES", "web"));
    let report = links.main_report(&main).unwrap().unwrap();
    let names: Vec<_> = report.subs.iter().map(|sub| sub.name.as_str()).collect();
    assert_eq!(names, ["backend", "web"]);
    assert!(report.subs.iter().all(|sub| sub.snapshot.is_none()));
    assert!(!report.stale);
    assert_eq!(report.rules[0].links, 0);
    assert_eq!(report.rules[0].waiting, ["backend", "web"]);
}

#[test]
fn a_rule_that_names_a_project_outside_the_main_project_is_refused() {
    let (_root, links, main) = main_with(&MAIN_RULES.replace("NAMES", "elsewhere"));
    let error = links.main_report(&main).unwrap_err();
    assert_eq!(error.code(), ErrorCode::BridgeProjectUnknown);
}

#[test]
fn the_answer_for_a_main_project_with_a_wrong_rule_lists_the_rules_and_names_the_code() {
    let (_root, store, links, main) = main_in_store(&MAIN_RULES.replace("NAMES", "elsewhere"));
    let shown =
        crate::bridges_main_out::bridges_answer((&*store, &*store, &links), main.id).unwrap();
    let crate::bridges_main_out::BridgesShown::Main(out) = shown else {
        panic!("the answer for a wrong rule is the one of a main project");
    };
    assert_eq!(out.invalid, Some("CFG-114"));
    let names: Vec<_> = out
        .report
        .subs
        .iter()
        .map(|sub| sub.name.as_str())
        .collect();
    assert_eq!(names, ["backend", "web"]);
    assert_eq!(out.report.rules.len(), 1);
    assert_eq!(out.report.rules[0].links, 0);
    assert_eq!(out.report.flows.len(), 0);
}

#[test]
fn a_sub_project_has_no_bridges_across_sub_projects() {
    let (_root, links, main) = main_with(&MAIN_RULES.replace("NAMES", "web"));
    let report = links.main_report(&main).unwrap().unwrap();
    let backend = Project {
        id: ProjectId::new(report.subs[0].project),
        ..main
    };
    assert!(links.main_report(&backend).unwrap().is_none());
}

#[test]
fn the_rules_a_main_project_may_be_saved_with_must_name_its_sub_projects() {
    let (_root, links, main) = main_with(&MAIN_RULES.replace("NAMES", "web"));
    let rules = |name: &str| {
        let text = MAIN_RULES.replace("NAMES", name);
        codeskimr_application::config::ConfigLayer::parse(
            codeskimr_application::config::LayerSource::Project,
            &text,
        )
        .and_then(|layer| Config::resolve(&[layer]))
        .unwrap()
        .bridges
    };
    assert!(links.check_main_rules(main.id, &rules("web").rule).is_ok());
    let error = links
        .check_main_rules(main.id, &rules("elsewhere").rule)
        .unwrap_err();
    assert_eq!(error.code(), ErrorCode::BridgeProjectUnknown);
}

#[test]
fn the_cross_links_of_a_sub_project_wait_for_the_scans() {
    let (_root, links, main) = main_with(&MAIN_RULES.replace("NAMES", "web"));
    let report = links.main_report(&main).unwrap().unwrap();
    let backend = ProjectId::new(report.subs[0].project);
    let symbol = SymbolId::new(1);
    assert_eq!(
        links
            .sub_uses(backend, symbol, Direction::Incoming)
            .unwrap(),
        []
    );
    // A project that is no sub project has none either.
    assert_eq!(
        links
            .sub_uses(main.id, symbol, Direction::Incoming)
            .unwrap(),
        []
    );
}
