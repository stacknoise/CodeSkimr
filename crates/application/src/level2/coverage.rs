//! Whether level 2 has anything to do for a project (ADR 0128).

use std::sync::Arc;

use codeskimr_codes::ErrorCode;
use codeskimr_domain::ProjectId;

use crate::error::CodedError;
use crate::ports::{Level2Coverage, ScanReportStore, ToolReportStore};

/// The coverage as the stored reports tell it: the newest scan report says that the project was
/// scanned, the newest tool check says which of its languages have an indexer.
pub struct StoredCoverage {
    tools: Arc<dyn ToolReportStore>,
    scans: Arc<dyn ScanReportStore>,
}

impl StoredCoverage {
    /// The coverage over the two stores.
    #[must_use]
    pub fn new(tools: Arc<dyn ToolReportStore>, scans: Arc<dyn ScanReportStore>) -> Self {
        Self { tools, scans }
    }
}

impl Level2Coverage for StoredCoverage {
    fn has_language(&self, project: ProjectId) -> Result<bool, CodedError> {
        if self.scans.report(project)?.is_none() {
            return Ok(true);
        }
        Ok(self
            .tools
            .load(project)?
            .is_none_or(|report| !report.languages().is_empty()))
    }
}

/// Fails with `PRJ-504` if `project` has no language that level 2 can check.
///
/// # Errors
/// `PRJ-504`, or the failure of the store.
pub fn require_language(
    coverage: &dyn Level2Coverage,
    project: ProjectId,
) -> Result<(), CodedError> {
    if coverage.has_language(project)? {
        Ok(())
    } else {
        Err(CodedError::new(ErrorCode::Level2NoLanguage))
    }
}
