//! The findings of the convention check that a scan stored, for the level of attention of a
//! comparison (ADR 0291, reason `new_finding`; adapter: `codeskimr_storage`).

use std::collections::HashSet;

use codeskimr_domain::{QualifiedName, SnapshotId};

use crate::error::CodedError;

/// Where a finding sits: the file of the function and the last part of its name. Names are
/// compared by that last part because the check names a function by the pack of its language and
/// a scan by its own rules.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FindingPlace {
    /// File of the function, relative to the project, with forward slashes.
    pub path: String,
    /// The last segment of the qualified name of the function.
    pub name: String,
}

impl FindingPlace {
    /// The place of the function `name` in the file `path`.
    #[must_use]
    pub fn of(path: &str, name: &QualifiedName) -> Self {
        Self {
            path: path.to_owned(),
            name: name
                .split_last()
                .map_or(name.as_str(), |(_, _, last)| last)
                .to_owned(),
        }
    }
}

/// The findings that the baseline of the project did not hold, as the step after a scan stored them.
pub trait NewFindings: Send + Sync {
    /// The places of the findings of `snapshot` that the baseline did not hold. `None` if the
    /// snapshot was not checked (written before the findings were stored, a Git project, a failed
    /// check): that is not the same as a check that found nothing.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn places(&self, snapshot: SnapshotId) -> Result<Option<HashSet<FindingPlace>>, CodedError>;
}
