//! The baseline of known convention findings (ADR 0142): findings the project has agreed to live
//! with for now, so that the check reports what a change adds.

use std::collections::{HashMap, HashSet};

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
    /// Why the finding is known, in the words of the person who wrote it (ADR 0176).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// What names an entry: its rule, its path and its symbol; the note is no part of it.
pub type Identity = (String, String, String);

impl Known {
    /// The entry that stands for `finding`.
    #[must_use]
    pub fn of(finding: &Finding) -> Self {
        Self {
            rule: finding.code.id().to_owned(),
            path: finding.location.path.as_str().to_owned(),
            symbol: finding.location.symbol.as_str().to_owned(),
            note: None,
        }
    }

    /// What names this entry.
    #[must_use]
    pub fn identity(&self) -> Identity {
        (self.rule.clone(), self.path.clone(), self.symbol.clone())
    }

    fn key(&self) -> (&str, &str, &str) {
        (&self.rule, &self.path, &self.symbol)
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
        Self::sorted(findings.iter().map(Known::of).collect())
    }

    /// The entries sorted by identity, one per identity.
    fn sorted(mut known: Vec<Known>) -> Self {
        known.sort();
        known.dedup_by(|a, b| a.key() == b.key());
        Self { known }
    }

    /// This baseline with the notes of the entries of `old` that it still has (ADR 0176), so that
    /// writing it afresh keeps the reasons people gave.
    #[must_use]
    pub fn keeping_notes_of(self, old: &Self) -> Self {
        let known = self
            .known
            .into_iter()
            .map(|entry| Known {
                note: old.note_of(&entry.identity()),
                ..entry
            })
            .collect();
        Self { known }
    }

    /// The note of the entry `identity`, if it has one.
    fn note_of(&self, identity: &Identity) -> Option<String> {
        let (rule, path, symbol) = identity;
        self.known
            .iter()
            .find(|entry| entry.key() == (rule.as_str(), path.as_str(), symbol.as_str()))
            .and_then(|entry| entry.note.clone())
    }

    /// The entries in order.
    #[must_use]
    pub fn entries(&self) -> &[Known] {
        &self.known
    }

    /// This baseline without the entries named in `remove`, and with the notes of `notes` set
    /// (an empty note clears it). Entries are never added (ADR 0176).
    #[must_use]
    pub fn edited(self, remove: &[Identity], notes: &[(Identity, String)]) -> Self {
        let remove: HashSet<&Identity> = remove.iter().collect();
        let notes: HashMap<&Identity, &String> =
            notes.iter().map(|(id, note)| (id, note)).collect();
        let known = self
            .known
            .into_iter()
            .filter(|entry| !remove.contains(&entry.identity()))
            .map(|entry| match notes.get(&entry.identity()) {
                Some(note) => Known {
                    note: Some(note.trim().to_owned()).filter(|text| !text.is_empty()),
                    ..entry
                },
                None => entry,
            })
            .collect();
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
        Ok(Self::sorted(parsed.known))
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

    /// Whether the baseline lists `finding`, whatever its note says.
    fn knows(&self, finding: &Finding) -> bool {
        let entry = Known::of(finding);
        self.known
            .binary_search_by(|other| other.key().cmp(&entry.key()))
            .is_ok()
    }

    /// Moves the known findings of `report` from `findings` to `known`.
    pub fn apply(&self, report: &mut CheckReport) {
        report.baseline_entries = self.known.len();
        if self.known.is_empty() {
            return;
        }
        let (known, new): (Vec<Finding>, Vec<Finding>) = std::mem::take(&mut report.findings)
            .into_iter()
            .partition(|finding| self.knows(finding));
        report.findings = new;
        report.known = known;
    }
}

/// Whether reading failed only because the file is not there.
fn is_missing(error: &CodedError) -> bool {
    use codeskimr_codes::Coded;
    error.code() == ErrorCode::SourcePathNotFound
}
