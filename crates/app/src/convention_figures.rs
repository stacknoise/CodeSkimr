//! The convention check as the source of the convention step after a scan (issue #1457): the
//! files of the project folder are analysed afresh with the configuration of that folder, and only
//! the counts of the findings leave this module.

use std::path::Path;
use std::sync::Arc;

use codeskimr_application::conventions::{
    CheckRequest, ConventionChecker, ConventionFigures, ConventionSource,
};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{FileAnalyzer, FileDiscovery};
use codeskimr_cli::GlobalOptions;
use codeskimr_domain::{Project, ProjectSource};
use codeskimr_source::FolderText;

use crate::config_files;
use crate::locations::Locations;
use crate::principal;

/// Checks a project folder over the language packs of a scanner.
pub(crate) struct ScanConventions {
    discovery: Arc<dyn FileDiscovery>,
    analyzer: Arc<dyn FileAnalyzer>,
    locations: Locations,
}

impl ScanConventions {
    /// Checks with `discovery` and `analyzer`, reading the configuration below `locations`.
    pub(crate) fn new(
        discovery: Arc<dyn FileDiscovery>,
        analyzer: Arc<dyn FileAnalyzer>,
        locations: Locations,
    ) -> Self {
        Self {
            discovery,
            analyzer,
            locations,
        }
    }
}

impl ConventionSource for ScanConventions {
    fn figures(&self, project: &Project) -> Result<Option<ConventionFigures>, CodedError> {
        let ProjectSource::Folder(root) = &project.source else {
            return Ok(None);
        };
        let config = config_files::load(
            &self.locations,
            &GlobalOptions::default(),
            Some(Path::new(root.as_str())),
        )?;
        let checker = ConventionChecker::new(
            Arc::clone(&self.discovery),
            Arc::clone(&self.analyzer),
            Arc::new(FolderText),
            config.conventions,
        );
        let report = checker.check(&CheckRequest {
            principal: &principal::resolve(),
            root,
            paths: &[],
            stored: None,
        })?;
        Ok(Some(ConventionFigures::of(&report)))
    }
}
