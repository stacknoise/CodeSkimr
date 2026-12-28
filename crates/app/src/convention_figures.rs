//! The convention check as the source of the convention step after a scan (issue #1457): the
//! files of the project folder are analysed afresh with the configuration of that folder, and only
//! the counts of the findings leave this module.

use std::path::Path;
use std::sync::Arc;

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::conventions::{
    CheckRequest, ConventionChecker, ConventionFigures, ConventionSource,
};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{FileAnalyzer, FileDiscovery, SourceRoots};
use codeskimr_cli::GlobalOptions;
use codeskimr_domain::Project;
use codeskimr_source::FolderText;

use crate::config_files;
use crate::locations::Locations;
use crate::principal;
use crate::project_roots::ProjectRoots;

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
    fn figures(
        &self,
        project: &Project,
        cancel: &CancelToken,
    ) -> Result<Option<ConventionFigures>, CodedError> {
        let Some(place) = ProjectRoots::new(&self.locations).root_of(project) else {
            return Ok(None);
        };
        let config = config_files::load(
            &self.locations,
            &GlobalOptions::default(),
            Some(Path::new(place.files.as_str())),
        )?;
        let checker = ConventionChecker::new(
            Arc::clone(&self.discovery),
            Arc::clone(&self.analyzer),
            Arc::new(FolderText),
            config.conventions,
        );
        let report = checker.check(&CheckRequest {
            principal: &principal::resolve(),
            root: &place.code,
            baseline_root: Some(&place.files),
            paths: &[],
            stored: None,
            cancel: Some(cancel),
        })?;
        Ok(Some(ConventionFigures::of(&report)))
    }
}
