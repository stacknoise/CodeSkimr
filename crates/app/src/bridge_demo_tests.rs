//! The bridges of a main project over a demo repository with three sub projects, scanned for real
//! (ADR 0256): from the files on disk through the scan and the store to the report, the arrows of
//! the diagram and the usages of a symbol in another sub project.

use std::fs;
use std::path::Path;

use codeskimr_application::bridge_main_report::MainBridgeReport;
use codeskimr_application::bridges::BridgeLinks;
use codeskimr_application::config::Config;
use codeskimr_application::ports::{ProjectGroups, SubProjectRequest};
use codeskimr_domain::{
    Direction, FolderPath, Project, ProjectId, ProjectName, ProjectSource, RelativePath, SymbolId,
};

use crate::annotations_cli_tests::scan_folder;
use crate::bridge_links::StoredBridges;
use crate::mcp_http_tests::locations;
use crate::project_roots::ProjectRoots;

const BACKEND: &str = "namespace Api;\n\npublic class OrdersController\n{\n    public string Get()\n    {\n        return \"orders\";\n    }\n}\n";
const WEB: &str = "export function getOrder(): string {\n  return \"GET /api/orders\";\n}\n";
const MOBILE: &str = "package app\n\nclass Orders {\n    fun loadOrders(): String {\n        return \"GET /api/orders\"\n    }\n}\n";
const RULES: &str = r#"
[[bridges.rule]]
name = "orders"
kind = "route"
contract = "GET /api/orders"
[bridges.rule.provider]
project = "backend"
symbols = ["*OrdersController.Get"]
[bridges.rule.consumer]
project = "*"
symbols = ["*getOrder", "*loadOrders"]
"#;
const SUBS: [(&str, &str, &str); 3] = [
    ("backend", "Orders.cs", BACKEND),
    ("web", "orders.ts", WEB),
    ("mobile", "Orders.kt", MOBILE),
];

/// The demo repository: three folders, one language each, and the bridge rules of the main project.
fn write_demo(root: &Path) {
    fs::create_dir_all(root).unwrap();
    fs::write(root.join(".codeskimr.toml"), RULES).unwrap();
    for (name, file, text) in SUBS {
        fs::create_dir_all(root.join(name)).unwrap();
        fs::write(root.join(name).join(file), text).unwrap();
    }
}

fn folder(path: &Path) -> ProjectSource {
    ProjectSource::Folder(FolderPath::new(path.to_string_lossy().into_owned()).unwrap())
}

/// Registers the main project with its three sub projects, then scans each sub project.
fn registered_and_scanned(root: &Path, data: &crate::locations::Locations) -> Project {
    let config = Config::defaults().unwrap();
    let catalog = crate::wiring::open_store(data, &config).unwrap();
    let requests: Vec<SubProjectRequest> = SUBS
        .iter()
        .map(|(name, _, _)| SubProjectRequest {
            name: ProjectName::new(*name).unwrap(),
            path: RelativePath::new(*name).unwrap(),
            source: folder(&root.join(name)),
        })
        .collect();
    let group = catalog
        .add_group(ProjectName::new("shop").unwrap(), folder(root), &requests)
        .unwrap();
    drop(catalog);
    for (name, _, _) in SUBS {
        scan_folder(&root.join(name), data);
    }
    group.main
}

/// The main project over the scanned demo repository, with the bridges read from it.
fn demo_main() -> (StoredBridges, Project, tempfile::TempDir) {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("shop");
    write_demo(&root);
    let data = locations(temp.path());
    let main = registered_and_scanned(&root, &data);
    let config = Config::defaults().unwrap();
    let store = crate::wiring::open_store(&data, &config).unwrap();
    let links = StoredBridges::over_projects(&store, ProjectRoots::new(&data), &config);
    (links, main, temp)
}

/// The report of the main project over the scanned demo repository.
fn demo_report() -> (StoredBridges, MainBridgeReport, tempfile::TempDir) {
    let (links, main, temp) = demo_main();
    let report = links.main_report(&main).unwrap().unwrap();
    (links, report, temp)
}

#[test]
fn the_demo_repository_links_its_sub_projects_end_to_end() {
    let (_links, report, _temp) = demo_report();
    assert!(report.subs.iter().all(|sub| sub.snapshot.is_some()));
    assert_eq!(
        report.rules[0].links, 2,
        "web and mobile each use the route"
    );
    let by_name = |name: &str| {
        report
            .subs
            .iter()
            .find(|sub| sub.name == name)
            .unwrap()
            .project
    };
    let mut consumers: Vec<u64> = report.flows.iter().map(|flow| flow.consumer).collect();
    consumers.sort_unstable();
    let mut expected = vec![by_name("web"), by_name("mobile")];
    expected.sort_unstable();
    assert_eq!(consumers, expected);
    assert!(
        report
            .flows
            .iter()
            .all(|flow| flow.provider == by_name("backend"))
    );
}

#[test]
fn the_usages_of_the_provider_name_the_sub_projects_that_use_it() {
    let (links, report, _temp) = demo_report();
    let provider = &report.rules[0].sample[0].to;
    let used = links
        .sub_uses(
            ProjectId::new(provider.project_id),
            SymbolId::new(provider.symbol.id),
            Direction::Incoming,
        )
        .unwrap();
    let mut seen: Vec<&str> = used.iter().map(|one| one.project_name.as_str()).collect();
    seen.sort_unstable();
    assert_eq!(seen, ["mobile", "web"]);
}

#[test]
fn renaming_a_sub_project_keeps_the_links_of_its_folder() {
    let (links, main, temp) = demo_main();
    let before = links.main_report(&main).unwrap().unwrap();
    let backend = before
        .subs
        .iter()
        .find(|sub| sub.path == "backend")
        .unwrap();
    let config = Config::defaults().unwrap();
    let store = crate::wiring::open_store(&locations(temp.path()), &config).unwrap();
    store
        .rename_project(
            ProjectId::new(backend.project),
            ProjectName::new("Shop API").unwrap(),
        )
        .unwrap();
    let after = links.main_report(&main).unwrap().unwrap();
    assert_eq!(
        after.rules[0].links, 2,
        "the rule names the folder, not the name"
    );
    assert_eq!(after.flows.len(), before.flows.len());
}

#[test]
fn the_usages_show_the_new_name_of_a_renamed_sub_project_without_a_new_scan() {
    let (links, main, temp) = demo_main();
    let report = links.main_report(&main).unwrap().unwrap();
    let provider = &report.rules[0].sample[0].to;
    let used = |links: &StoredBridges| -> Vec<String> {
        let found = links
            .sub_uses(
                ProjectId::new(provider.project_id),
                SymbolId::new(provider.symbol.id),
                Direction::Incoming,
            )
            .unwrap();
        found.into_iter().map(|one| one.project_name).collect()
    };
    assert!(used(&links).contains(&"web".to_owned()));
    let web = report.subs.iter().find(|sub| sub.path == "web").unwrap();
    let config = Config::defaults().unwrap();
    let store = crate::wiring::open_store(&locations(temp.path()), &config).unwrap();
    store
        .rename_project(
            ProjectId::new(web.project),
            ProjectName::new("Web client").unwrap(),
        )
        .unwrap();
    assert!(used(&links).contains(&"Web client".to_owned()));
}
