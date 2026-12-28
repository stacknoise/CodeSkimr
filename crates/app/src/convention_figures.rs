//! The convention check as the source of the convention step after a scan (issue #1457): the
//! files of the project folder are analysed afresh with the configuration of that folder, and only
//! the counts of the findings leave this module.

use std::path::Path;
use std::sync::Arc;

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::conventions::{
    CheckRequest, ConventionChecker, ConventionFigures, ConventionSource, StoredKnownFiles,
};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{FileAnalyzer, FileDiscovery, SourceRoots};
use codeskimr_cli::GlobalOptions;
use codeskimr_domain::Project;
use codeskimr_source::FolderText;
use codeskimr_storage::SqliteStore;

use crate::config_files;
use crate::locations::Locations;
use crate::principal;
use crate::project_roots::ProjectRoots;

/// Checks a project folder over the language packs of a scanner.
pub(crate) struct ScanConventions {
    discovery: Arc<dyn FileDiscovery>,
    analyzer: Arc<dyn FileAnalyzer>,
    locations: Locations,
    /// The store whose check data and fingerprints let the check leave a file unread (ADR 0303),
    /// and the key of the data it may use; `None` analyses every file.
    kept: Option<(Arc<SqliteStore>, String)>,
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
            kept: None,
        }
    }

    /// Takes what a scan kept of its files from `store` (rows of `key`) instead of analysing them
    /// again; a file without a row is still analysed.
    pub(crate) fn with_kept(mut self, store: Arc<SqliteStore>, key: String) -> Self {
        self.kept = Some((store, key));
        self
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
        let request = CheckRequest {
            principal: &principal::resolve(),
            root: &place.code,
            baseline_root: Some(&place.files),
            paths: &[],
            stored: None,
            cancel: Some(cancel),
        };
        let report = match &self.kept {
            Some((store, key)) => checker.check_known(
                &request,
                &StoredKnownFiles::new(
                    (store.clone(), store.clone(), store.clone()),
                    project.id,
                    key.clone(),
                ),
            )?,
            None => checker.check(&request)?,
        };
        Ok(Some(ConventionFigures::of(&report)))
    }
}
