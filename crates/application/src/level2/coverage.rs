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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::{LastScan, ReportWrite, ScanReport};
    use codeskimr_domain::{
        LanguageId, ScanLevel, ScanOrigin, Timestamp, ToolFinding, ToolReport, ToolRole, ToolState,
    };

    const PROJECT: ProjectId = ProjectId::new(1);

    struct Scans(bool);

    impl ScanReportStore for Scans {
        fn store_report(&self, _write: &ReportWrite) -> Result<(), CodedError> {
            Ok(())
        }

        fn report(&self, _project: ProjectId) -> Result<Option<ScanReport>, CodedError> {
            Ok(self.0.then_some(ScanReport {
                last: LastScan {
                    at: Timestamp(0),
                    changed_at: Timestamp(0),
                    level: ScanLevel::One,
                    origin: ScanOrigin::Terminal,
                },
                level2: None,
            }))
        }
    }

    struct Tools(Option<Vec<&'static str>>);

    impl ToolReportStore for Tools {
        fn replace(&self, _project: ProjectId, _report: &ToolReport) -> Result<(), CodedError> {
            Ok(())
        }

        fn load(&self, _project: ProjectId) -> Result<Option<ToolReport>, CodedError> {
            Ok(self.0.as_ref().map(|languages| ToolReport {
                checked_at: Timestamp(0),
                findings: languages
                    .iter()
                    .map(|name| ToolFinding {
                        language: LanguageId::new(*name).unwrap(),
                        tool: "indexer".to_owned(),
                        role: ToolRole::Indexer,
                        state: ToolState::Missing,
                        found: None,
                        required: None,
                        purpose_key: String::new(),
                        install_key: String::new(),
                    })
                    .collect(),
            }))
        }
    }

    fn covered(scanned: bool, tools: Option<Vec<&'static str>>) -> bool {
        StoredCoverage::new(Arc::new(Tools(tools)), Arc::new(Scans(scanned)))
            .has_language(PROJECT)
            .unwrap()
    }

    #[test]
    fn a_project_that_was_never_scanned_is_not_locked() {
        assert!(covered(false, Some(Vec::new())));
    }

    #[test]
    fn a_scanned_project_without_a_tool_check_is_not_locked() {
        assert!(covered(true, None));
    }

    #[test]
    fn a_language_with_tools_counts_even_if_the_tool_is_missing() {
        assert!(covered(true, Some(vec!["javascript"])));
    }

    #[test]
    fn a_scanned_project_whose_check_lists_no_language_is_locked() {
        assert!(!covered(true, Some(Vec::new())));
    }
}
