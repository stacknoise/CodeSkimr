//! The baseline of known convention findings (ADR 0142): findings the project has agreed to live
//! with for now, so that the check reports what a change adds.

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{FolderPath, RelativePath};
use serde::{Deserialize, Serialize};

use super::model::{CheckReport, Finding};
use crate::consts::{BASELINE_FILE, BASELINE_LINE_BREAK, BASELINE_MAX_BYTES, BASELINE_MAX_LINES};
use crate::error::CodedError;
use crate::ports::SourceText;

/// One known finding: a rule that a symbol of a file breaks.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Known {
    /// Id of the rule, such as `CHK-104`.
    pub rule: String,
    /// Path of the file below the project folder.
    pub path: String,
    /// Qualified name of the function.
    pub symbol: String,
}

impl Known {
    /// The entry that stands for `finding`.
    #[must_use]
    pub fn of(finding: &Finding) -> Self {
        Self {
            rule: finding.code.id().to_owned(),
            path: finding.location.path.as_str().to_owned(),
            symbol: finding.location.symbol.as_str().to_owned(),
        }
    }
}

/// The text of the file: a list of `[[known]]` tables.
#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Text {
    #[serde(default)]
    known: Vec<Known>,
}

/// The known findings of a project.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Baseline {
    known: Vec<Known>,
}

impl Baseline {
    /// The baseline that holds exactly `findings`.
    #[must_use]
    pub fn of(findings: &[Finding]) -> Self {
        let mut known: Vec<Known> = findings.iter().map(Known::of).collect();
        known.sort();
        known.dedup();
        Self { known }
    }

    /// Reads the baseline of the project at `root`; a project without the file has none.
    ///
    /// # Errors
    /// - `CFG-102` if the file is not valid.
    /// - The coded failure of reading it, for example `SRC-501` for a file that is too large.
    pub fn load(text: &dyn SourceText, root: &FolderPath) -> Result<Self, CodedError> {
        let Ok(path) = RelativePath::new(BASELINE_FILE) else {
            return Ok(Self::default());
        };
        match text.excerpt(
            root,
            &path,
            (1, BASELINE_MAX_LINES),
            (BASELINE_MAX_LINES, BASELINE_MAX_BYTES),
        ) {
            Ok(excerpt) => Self::parse(&excerpt.lines.join(BASELINE_LINE_BREAK)),
            Err(error) if is_missing(&error) => Ok(Self::default()),
            Err(error) => Err(error),
        }
    }

    /// The baseline in `text`.
    ///
    /// # Errors
    /// `CFG-102` if it is not TOML of the expected shape.
    pub fn parse(text: &str) -> Result<Self, CodedError> {
        let parsed: Text =
            toml::from_str(text).map_err(|_| CodedError::new(ErrorCode::ConfigParseFailed))?;
        let mut known = parsed.known;
        known.sort();
        known.dedup();
        Ok(Self { known })
    }

    /// The text of the file, sorted, so that a rewrite changes only what changed.
    ///
    /// # Errors
    /// `CFG-102` if the entries cannot be written as TOML.
    pub fn render(&self) -> Result<String, CodedError> {
        toml::to_string(&Text {
            known: self.known.clone(),
        })
        .map_err(|_| CodedError::new(ErrorCode::ConfigParseFailed))
    }

    /// How many findings the baseline lists.
    #[must_use]
    pub fn len(&self) -> usize {
        self.known.len()
    }

    /// Whether the baseline lists nothing.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.known.is_empty()
    }

    /// Moves the known findings of `report` from `findings` to `known`.
    pub fn apply(&self, report: &mut CheckReport) {
        report.baseline_entries = self.known.len();
        if self.known.is_empty() {
            return;
        }
        let (known, new): (Vec<Finding>, Vec<Finding>) = std::mem::take(&mut report.findings)
            .into_iter()
            .partition(|finding| self.known.binary_search(&Known::of(finding)).is_ok());
        report.findings = new;
        report.known = known;
    }
}

/// Whether reading failed only because the file is not there.
fn is_missing(error: &CodedError) -> bool {
    use codeskimr_codes::Coded;
    error.code() == ErrorCode::SourcePathNotFound
}
