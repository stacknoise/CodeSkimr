//! ADR 0219: a scan stores the figures of the drift next to its key figures, and a scan that found
//! nothing changed counts again only when the rules changed.

use std::fs;
use std::path::Path;

use codeskimr_application::drift::DriftStore;
use codeskimr_application::ports::CodeIndex;
use codeskimr_cli::GlobalOptions;
use codeskimr_domain::{ProjectId, ScanMode, SnapshotId};

use crate::alert_tests::session;
use crate::config_files;
use crate::mcp_http_tests::locations;
use crate::wiring::open_store;

const PROJECT: ProjectId = ProjectId::new(1);

const ALPHA: &str = "namespace Demo.Alpha;\n\npublic class Left\n{\n    public void Run() { Demo.Beta.Right.Go(); }\n    public static void Go() { }\n}\n";
const BETA: &str = "namespace Demo.Beta;\n\npublic class Right\n{\n    public void Run() { Demo.Alpha.Left.Go(); }\n    public static void Go() { }\n}\n";
const RULES: &str = "[rules]\ncycles = \"deny\"\n";

fn write(folder: &Path, name: &str, text: &str) {
    fs::create_dir_all(folder).unwrap();
    fs::write(folder.join(name), text).unwrap();
}

fn digest_of_newest(data: &crate::locations::Locations) -> Option<String> {
    let config = config_files::load(data, &GlobalOptions::default(), None).unwrap();
    let store = open_store(data, &config).unwrap();
    let snapshot: SnapshotId = store.latest_snapshot(PROJECT).unwrap().unwrap().id;
    store.stored_digest(snapshot).unwrap()
}

#[test]
fn a_scan_stores_the_digest_of_its_rules_and_a_change_of_the_rules_counts_again() {
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("project");
    write(&folder, "Alpha.cs", ALPHA);
    write(&folder, "Beta.cs", BETA);
    let data = locations(&root.path().join("data"));
    let scan = session(&folder, &data);

    scan.scan_quick(ScanMode::Full).unwrap();
    let before = digest_of_newest(&data);
    assert!(before.is_some(), "the step ran after the scan");

    scan.scan_quick(ScanMode::Incremental).unwrap();
    assert_eq!(
        digest_of_newest(&data),
        before,
        "nothing changed and the rules stand: the copied figures stand"
    );

    write(&folder, ".codeskimr.toml", RULES);
    scan.scan_quick(ScanMode::Incremental).unwrap();
    let after = digest_of_newest(&data);
    assert!(after.is_some());
    assert_ne!(
        after, before,
        "the rules changed, so the figures were counted again"
    );
}
