//! Tests of the scan of fetched tips (ADR 0315; tests only).

use std::sync::Arc;
use std::time::Instant;

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::compare::BaseRequest;
use codeskimr_application::config::Config;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::WorkScanner;
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{Principal, ProjectId};
use codeskimr_screens::ports::{BaseScanned, BaseScans};

use super::{BaseWorkScanner, MachineBudget, ScanBudget};
use crate::base_work_dir::tests::world;
use crate::consts::WORK_SCAN_WINDOW;

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct Scans;

impl BaseScans for Scans {
    fn scan(
        &self,
        _: Principal,
        project: ProjectId,
        _: &BaseRequest,
        _: &CancelToken,
    ) -> Result<BaseScanned, CodedError> {
        Ok(BaseScanned {
            project: project.get(),
            snapshot: 7,
            files: 1,
            symbols: 1,
            seconds: 0.0,
        })
    }

    fn delete(&self, _: ProjectId) -> Result<u32, CodedError> {
        Ok(u32::MIN)
    }
}

fn limits(
    per_project: u32,
    machine: u32,
) -> Result<codeskimr_application::config::Work, Box<dyn std::error::Error>> {
    let mut work = Config::defaults()?.work;
    work.scans_per_hour = per_project;
    work.machine_scans_per_hour = machine;
    Ok(work)
}

#[test]
fn the_budget_holds_per_project_and_runs_out_with_the_hour() -> TestResult {
    let budget = ScanBudget::new(&limits(2, 3)?);
    let (one, two, start) = (ProjectId::new(1), ProjectId::new(2), Instant::now());
    assert!(budget.admit(one, start));
    assert!(budget.admit(one, start));
    assert!(
        !budget.admit(one, start),
        "the third scan of one project is refused"
    );
    assert!(budget.admit(two, start), "another project has its own");
    assert!(
        budget.admit(one, start + WORK_SCAN_WINDOW),
        "an hour later there is room again"
    );
    Ok(())
}

#[test]
fn the_budget_of_the_machine_is_kept_in_a_file_and_survives_a_restart() -> TestResult {
    let (_root, locations) = world();
    let config = limits(9, 2)?;
    let first = MachineBudget::new(&locations, &config);
    first.admit(100)?;
    first.admit(200)?;
    let restarted = MachineBudget::new(&locations, &config);
    let refused = restarted.admit(300).unwrap_err();
    assert_eq!(refused.code(), ErrorCode::BaseScanRateLimited);
    restarted.admit(100 + 3_600 + 1)?;
    Ok(())
}

#[test]
fn a_commit_is_scanned_and_its_snapshot_returned_within_the_budget() -> TestResult {
    let (_root, locations) = world();
    let scanner = BaseWorkScanner::new(Arc::new(Scans), &limits(1, 5)?, &locations);
    let (project, cancel) = (ProjectId::new(1), CancelToken::new());
    let snapshot = scanner.scan_commit(project, "0123abc", &cancel)?;
    assert_eq!(snapshot.get(), 7);
    let refused = scanner
        .scan_commit(project, "0123abc", &cancel)
        .unwrap_err();
    assert_eq!(refused.code(), ErrorCode::BaseScanRateLimited);
    Ok(())
}

#[test]
fn a_text_that_is_no_commit_is_refused_before_anything_is_scanned() -> TestResult {
    let (_root, locations) = world();
    let scanner = BaseWorkScanner::new(Arc::new(Scans), &limits(5, 5)?, &locations);
    let refused = scanner.scan_commit(ProjectId::new(1), "--evil", &CancelToken::new());
    assert!(refused.is_err());
    Ok(())
}
