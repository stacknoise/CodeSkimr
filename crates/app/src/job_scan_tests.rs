//! A scan of the command line is a job in the register (ADR 0120): another process that opens the
//! same data folder sees it, finished, with the snapshot it wrote.

use std::fs;

use codeskimr_application::ports::{JobLimits, JobRegister};
use codeskimr_cli::GlobalOptions;
use codeskimr_domain::{JobStatus, ScanMode, ScanOrigin};

use crate::alert_tests::session;
use crate::config_files;
use crate::job_mirror::{now_ms, process_owner};
use crate::mcp_http_tests::locations;
use crate::wiring::open_store;

const SOURCE: &str = "namespace Demo;\n\npublic class Thing\n{\n    public void Run() { }\n}\n";

#[test]
fn a_scan_of_the_console_leaves_a_finished_job_that_another_process_can_read() {
    let data = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    fs::write(project.path().join("Thing.cs"), SOURCE).unwrap();
    let places = locations(data.path());
    let scanned = session(project.path(), &places);
    scanned.scan(ScanMode::Full).unwrap();
    let project_id = scanned.project().id;
    let config = config_files::load(&places, &GlobalOptions::default(), None).unwrap();
    // A second store over the same catalog file stands for the server process.
    let reader = open_store(&places, &config).unwrap();
    let rows = reader.list(now_ms(), &JobLimits::STANDARD).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].status, JobStatus::Finished);
    assert_eq!(rows[0].origin, ScanOrigin::Terminal);
    assert_eq!(rows[0].mode, ScanMode::Full);
    assert_eq!(rows[0].project, project_id);
    assert!(rows[0].snapshot.is_some());
    assert_eq!(rows[0].owner, process_owner());
}
