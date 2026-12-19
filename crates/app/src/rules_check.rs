//! The architecture rules of a project, judged for the doors that are not the screen: the tool
//! `check_rules` and `codeskimr rules` (ADR 0104).

use std::path::Path;
use std::sync::Arc;

use codeskimr_application::config::{Config, ConfigLayer, LayerSource, PROJECT_CONFIG_FILE, Rules};
use codeskimr_application::drift::{DriftFigures, DriftSource};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{ContentDigest, ReferencePlaces};
use codeskimr_application::rules::{
    BASELINE_FILE, Baseline, RulesChecks, RulesReport, report_covered,
};
use codeskimr_domain::{Layer, Project, SnapshotId};

use crate::project_file::{read_project_file, version_of};
use crate::project_roots::ProjectRoots;

/// The configuration that the text of a project file makes.
pub(crate) fn config_of(text: &str) -> Result<Config, CodedError> {
    let layer = ConfigLayer::parse(LayerSource::Project, text).map_err(CodedError::caused_by)?;
    Config::resolve(&[layer]).map_err(CodedError::caused_by)
}

/// The rules of the project file and the held state in `dir`.
pub(crate) fn files_of(dir: &Path) -> Result<(Rules, Option<Baseline>), CodedError> {
    let files = project_files(dir)?;
    Ok((files.rules, files.baseline))
}

/// What the files of a project say, all taken from one read of the project file.
pub(crate) struct ProjectFiles {
    /// The rules of the project file.
    pub(crate) rules: Rules,
    /// The layers of the project file.
    pub(crate) layers: Option<Vec<Layer>>,
    /// The held state, if there is one.
    pub(crate) baseline: Option<Baseline>,
    /// The version of the project file (empty if there is none).
    pub(crate) version: String,
}

/// The rules, the layers and the version of the project file in `dir` (the project folder, or for
/// a Git project its folder in the data folder), without the held state (a state that is about to
/// be replaced must not be read). The version and the layers come from the very text the rules
/// were read from, so a client that sends the version back with a change has seen exactly the
/// state the version stands for.
pub(crate) fn project_file_state(dir: &Path) -> Result<ProjectFiles, CodedError> {
    let text = read_project_file(&dir.join(PROJECT_CONFIG_FILE))?;
    let config = config_of(&text)?;
    Ok(ProjectFiles {
        layers: Some(config.project_layers()),
        rules: config.rules,
        baseline: None,
        version: version_of(&text),
    })
}

/// [`project_file_state`] and the held state.
pub(crate) fn project_files(dir: &Path) -> Result<ProjectFiles, CodedError> {
    let files = project_file_state(dir)?;
    let held = read_project_file(&dir.join(BASELINE_FILE))?;
    let baseline = if held.trim().is_empty() {
        None
    } else {
        Some(Baseline::parse(&held)?)
    };
    Ok(ProjectFiles { baseline, ..files })
}

/// Judges over the references of the store, with the project file and the held state next to the
/// code.
pub(crate) struct StoredRules {
    references: Arc<dyn ReferencePlaces>,
    roots: ProjectRoots,
}

impl StoredRules {
    /// Judges over `references`, with the project files found by `roots`.
    pub(crate) fn new(references: Arc<dyn ReferencePlaces>, roots: ProjectRoots) -> Self {
        Self { references, roots }
    }
}

impl RulesChecks for StoredRules {
    fn check(&self, project: &Project, snapshot: SnapshotId) -> Result<RulesReport, CodedError> {
        let (rules, baseline) = files_of(&self.roots.file_dir(project))?;
        report_covered(
            &rules,
            &project.layers,
            baseline.as_ref(),
            self.references.as_ref(),
            snapshot,
        )
    }
}

/// Judges the rules for the drift step after a scan (ADR 0219): the figures of the newest
/// snapshot and the digest of what they were judged by.
pub(crate) struct DriftRules {
    rules: StoredRules,
    digest: Arc<dyn ContentDigest>,
}

impl DriftRules {
    /// Judges over `references` and hashes with `digest`.
    pub(crate) fn new(
        references: Arc<dyn ReferencePlaces>,
        digest: Arc<dyn ContentDigest>,
        roots: ProjectRoots,
    ) -> Self {
        Self {
            rules: StoredRules::new(references, roots),
            digest,
        }
    }
}

impl DriftSource for DriftRules {
    fn digest(&self, project: &Project) -> Result<String, CodedError> {
        let (rules, baseline) = files_of(&self.rules.roots.file_dir(project))?;
        let (rules, layers, baseline) = (
            format!("{rules:?}"),
            format!("{:?}", project.layers),
            format!("{baseline:?}"),
        );
        Ok(self
            .digest
            .digest(&[&rules, &layers, &baseline])?
            .as_str()
            .to_owned())
    }

    fn figures(&self, project: &Project, snapshot: SnapshotId) -> Result<DriftFigures, CodedError> {
        let digest = self.digest(project)?;
        let report = self.rules.check(project, snapshot)?;
        Ok(DriftFigures::of(&report, digest))
    }
}
