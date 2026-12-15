//! Whether the files of a project changed since its newest scan (ADR 0230; adapter: `codeskimr_app`).

use codeskimr_domain::ProjectId;

/// What the project folder says about the newest snapshot.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Freshness {
    /// `true` if a file of the folder changed, was added or went away since the scan, `false` if
    /// none did, `None` if that cannot be told (a Git source, a folder that cannot be read, the
    /// check switched off). `None` never means "current".
    pub stale: Option<bool>,
    /// The paths that differ from the snapshot, sorted, at most as many as were asked for.
    pub changed: Vec<String>,
    /// How many more paths differ than `changed` names.
    pub changed_more: u64,
}

impl Freshness {
    /// The answer for a project whose state cannot be told.
    #[must_use]
    pub fn unknown() -> Self {
        Self::default()
    }
}

/// Compares the project folder with the newest snapshot, without scanning.
pub trait ProjectFreshness: Send + Sync {
    /// The freshness of `project`, naming at most `listed` changed paths. With `reuse` an answer
    /// that was read moments ago may be handed out again; without it the folder is read afresh.
    /// A failure of any kind is `Freshness::unknown()`: the check never fails a tool.
    fn freshness(&self, project: ProjectId, listed: usize, reuse: bool) -> Freshness;
}
