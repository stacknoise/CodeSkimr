//! The command of the code map (ADR 0195): the files of the newest snapshot with their lines and
//! their highest complexity, grouped by folder, for a treemap.

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::registry::{Command, CommandDescriptor, Request};
use serde::{Deserialize, Serialize};

use super::consts::{
    CODE_MAP_GROUP_DEPTH, CODE_MAP_LIMIT, CODE_MAP_PATH_SEPARATOR, CODE_MAP_ROOT_GROUP,
    STATS_CODE_MAP, STATS_CODE_MAP_DESCRIPTION, STATS_CODE_MAP_TITLE,
};
use super::hotspots::HotspotPorts;
use super::scans::diff_descriptor;

/// The input of `stats.code_map`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct CodeMapInput {
    /// Id of the project.
    pub project: u64,
    /// Most files of the answer; the default if left out, and never more than that.
    #[serde(default)]
    pub limit: Option<u32>,
}

/// One file of the code map.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MapFileOut {
    /// Path of the file.
    pub path: String,
    /// The folder group of the file.
    pub group: String,
    /// Id of the language pack of the file.
    pub language: String,
    /// Lines of the file.
    pub loc: u32,
    /// The highest cyclomatic complexity of its callables.
    pub complexity: u32,
    /// The first type of the file, which the explorer opens; `None` for a file without a type.
    pub first_type: Option<u64>,
}

/// The output of `stats.code_map`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct CodeMapOut {
    /// The id of the newest snapshot; `None` before the first scan.
    pub snapshot: Option<u64>,
    /// The files, the largest first.
    pub files: Vec<MapFileOut>,
    /// How many files the snapshot holds.
    pub total: u32,
    /// The lines of the files beyond the limit.
    pub others_loc: u64,
    /// The complexity above which a file counts as complex: the limit of the metric thresholds.
    pub complexity_limit: u32,
}

/// The group of a file: its folder cut after the first folders, `.` for a file in no folder.
fn group_of(path: &str) -> String {
    let folders: Vec<&str> = path.split(CODE_MAP_PATH_SEPARATOR).collect();
    let (_, up) = folders.split_last().unwrap_or((&path, &[]));
    if up.is_empty() {
        return CODE_MAP_ROOT_GROUP.to_owned();
    }
    up.iter()
        .take(CODE_MAP_GROUP_DEPTH)
        .copied()
        .collect::<Vec<_>>()
        .join(&CODE_MAP_PATH_SEPARATOR.to_string())
}

/// Gives the files of the newest snapshot for the code map.
pub struct StatsCodeMap {
    pub(super) ports: Arc<HotspotPorts>,
}

impl Command for StatsCodeMap {
    type Input = CodeMapInput;
    type Output = CodeMapOut;

    const DESCRIPTOR: CommandDescriptor = diff_descriptor(
        STATS_CODE_MAP,
        STATS_CODE_MAP_TITLE,
        STATS_CODE_MAP_DESCRIPTION,
    );

    fn execute(&self, request: Request<'_, Self>) -> Result<CodeMapOut, CodedError> {
        let input = request.input;
        let project = self.ports.readable(*request.principal, input.project)?;
        let limit = input.limit.unwrap_or(CODE_MAP_LIMIT).min(CODE_MAP_LIMIT);
        let rows = self.ports.code_map.code_map(project, limit)?;
        Ok(CodeMapOut {
            snapshot: rows.snapshot,
            files: rows
                .files
                .into_iter()
                .map(|file| MapFileOut {
                    group: group_of(&file.path),
                    path: file.path,
                    language: file.language,
                    loc: file.loc,
                    complexity: file.complexity,
                    first_type: file.first_type,
                })
                .collect(),
            total: rows.total,
            others_loc: rows.others_loc,
            complexity_limit: self.ports.thresholds.cyclomatic_medium_max,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::group_of;

    #[test]
    fn a_file_stands_in_its_first_two_folders() {
        assert_eq!(group_of("src/vs/editor/x.ts"), "src/vs");
        assert_eq!(group_of("src/main.rs"), "src");
        assert_eq!(group_of("README.md"), ".");
    }
}
