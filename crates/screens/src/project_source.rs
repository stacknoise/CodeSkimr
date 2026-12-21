//! How a project's source is told on the wire: the one reading that `projects.list` and
//! `editor.projects` share.

use codeskimr_domain::{ProjectSource, normalised_remote};

use crate::consts::{SOURCE_KIND_FOLDER, SOURCE_KIND_GIT};

/// The source of a project as the answers name it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct SourceParts {
    /// `folder` or `git`.
    pub kind: &'static str,
    /// Folder path or Git address, never with credentials.
    pub location: String,
    /// Branch of a Git source.
    pub branch: Option<String>,
    /// The normalised remote address of a Git source (ADR 0261).
    pub remote: Option<String>,
    /// The name of the stored login of a Git source, never a secret.
    pub credential: Option<String>,
}

/// Reads `source` into the words of the answers.
#[must_use]
pub fn source_parts(source: &ProjectSource) -> SourceParts {
    match source {
        ProjectSource::Folder(folder) => SourceParts {
            kind: SOURCE_KIND_FOLDER,
            location: folder.to_string(),
            branch: None,
            remote: None,
            credential: None,
        },
        ProjectSource::Git {
            url,
            branch,
            credential,
        } => SourceParts {
            kind: SOURCE_KIND_GIT,
            location: url.to_string(),
            branch: Some(branch.to_string()),
            remote: Some(normalised_remote(url.as_str())),
            credential: credential.as_ref().map(ToString::to_string),
        },
    }
}
