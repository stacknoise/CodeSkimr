//! The command `git_history.hotspots`: the files that commits change often and that are complex
//! (ADR 0263, package 4). It is the Git form of `stats.hotspots`: the same ranking, with commits
//! of the last months in place of changes between scans.
//!
//! The answer holds paths and numbers only, never an author or a subject, so it needs no proof of
//! the UI. Commits that changed more files than the import compares carry no files and do not
//! count (ADR 0221).

use std::sync::Arc;

use codeskimr_application::{
    error::CodedError,
    hotspot_rank::{Ranked, limit_of, rank},
    language_input::language_of,
    registry::{Command, CommandDescriptor, Request},
};
use serde::{Deserialize, Serialize};

use crate::consts::{
    GIT_HISTORY_HOTSPOTS, GIT_HISTORY_HOTSPOTS_DESCRIPTION, GIT_HISTORY_HOTSPOTS_TITLE,
    GIT_HOTSPOT_COMMITS_MIN, GIT_HOTSPOT_MONTHS, GIT_HOTSPOT_MONTHS_MAX, GIT_IMPORT_MONTH_SECONDS,
};
use crate::diff_descriptor;
use crate::git_history_file::readable_project;
use crate::ports::GitHistoryPorts;

/// The input of `git_history.hotspots`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GitHotspotsInput {
    /// Id of the project.
    pub project: u64,
    /// How many months of 30 days back the commits count; the default if left out.
    #[serde(default)]
    pub months: Option<u32>,
    /// Most files of the answer; the default if left out, and never more than the maximum.
    #[serde(default)]
    pub limit: Option<u32>,
    /// Only files of this language (id of the language pack); all if left out.
    #[serde(default)]
    pub language: Option<String>,
}

/// One file of the Git hotspot view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GitHotspotOut {
    /// Path of the file.
    pub path: String,
    /// How many commits of the period changed the file.
    pub commits: u32,
    /// The highest cyclomatic complexity of its callables in the newest scan.
    pub complexity: u32,
    /// Lines of the file in the newest scan.
    pub loc: u32,
    /// The first type of the file, which the explorer opens; `null` for a file without a type.
    pub first_type: Option<u64>,
    /// Often changed and complex: in the red field of the picture.
    pub hot: bool,
    /// Position by commits times complexity, 1 for the file that heads the list.
    pub rank: u32,
}

/// The answer of `git_history.hotspots`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GitHotspotsAnswer {
    /// Whether the project reads its Git history; `false` means that `files` is empty because
    /// nothing is read.
    pub enabled: bool,
    /// The months of the period.
    pub months: u32,
    /// The number of commits from which a file counts as often changed.
    pub commit_limit: u32,
    /// The complexity above which a file counts as complex.
    pub complexity_limit: u32,
    /// The files, by commits times complexity, the largest first.
    pub files: Vec<GitHotspotOut>,
    /// How many files of the newest scan commits changed, also those beyond the limit.
    pub total: u32,
    /// How many of the files in the answer are hot.
    pub hot: u32,
}

/// Lists the files by how often commits change them and how complex they are.
pub struct GitHistoryHotspots {
    pub(super) ports: Arc<GitHistoryPorts>,
}

impl Command for GitHistoryHotspots {
    type Input = GitHotspotsInput;
    type Output = GitHotspotsAnswer;

    const DESCRIPTOR: CommandDescriptor = diff_descriptor(
        GIT_HISTORY_HOTSPOTS,
        GIT_HISTORY_HOTSPOTS_TITLE,
        GIT_HISTORY_HOTSPOTS_DESCRIPTION,
    );

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project, `PRJ-107` for a
    /// language that is not one.
    fn execute(&self, request: Request<'_, Self>) -> Result<GitHotspotsAnswer, CodedError> {
        let input = request.input;
        let project = readable_project(
            self.ports.projects.as_ref(),
            *request.principal,
            input.project,
        )?;
        let language = language_of(input.language.as_deref())?;
        let months = months_of(input.months);
        let complexity_limit = self.ports.thresholds.cyclomatic_medium_max;
        let commit_limit = months.max(GIT_HOTSPOT_COMMITS_MIN);
        let store = self.ports.store.as_ref();
        let mut answer = GitHotspotsAnswer {
            enabled: false,
            months,
            commit_limit,
            complexity_limit,
            files: Vec::new(),
            total: u32::default(),
            hot: u32::default(),
        };
        if !store.git_settings(project)?.enabled {
            return Ok(answer);
        }
        let back = i64::from(months) * GIT_IMPORT_MONTH_SECONDS;
        let since = self.ports.clock.now().0.saturating_sub(back);
        let found = store.git_hotspots(project, since, limit_of(input.limit), language.as_ref())?;
        answer.files = rank(found.files)
            .into_iter()
            .map(|ranked| out_of(ranked, commit_limit, complexity_limit))
            .collect();
        answer.hot =
            u32::try_from(answer.files.iter().filter(|file| file.hot).count()).unwrap_or(u32::MAX);
        answer.enabled = true;
        answer.total = found.total;
        Ok(answer)
    }
}

/// The months of a request: the default if absent, between one and the maximum.
fn months_of(months: Option<u32>) -> u32 {
    months
        .unwrap_or(GIT_HOTSPOT_MONTHS)
        .clamp(1, GIT_HOTSPOT_MONTHS_MAX)
}

/// One ranked file as the answer names it; `changes` of the ranking are the commits here.
fn out_of(ranked: Ranked, commit_limit: u32, complexity_limit: u32) -> GitHotspotOut {
    let file = ranked.file;
    GitHotspotOut {
        hot: file.changes >= commit_limit && file.complexity > complexity_limit,
        path: file.path,
        commits: file.changes,
        complexity: file.complexity,
        loc: file.loc,
        first_type: file.first_type,
        rank: ranked.rank,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use codeskimr_application::ports::HotspotFile;

    fn file(path: &str, commits: u32, complexity: u32) -> HotspotFile {
        HotspotFile {
            path: path.to_owned(),
            changes: commits,
            complexity,
            complexity_before: None,
            loc: 10,
            first_type: None,
        }
    }

    #[test]
    fn the_months_of_a_request_stay_within_the_limits() {
        assert_eq!(months_of(None), GIT_HOTSPOT_MONTHS);
        assert_eq!(months_of(Some(0)), 1);
        assert_eq!(months_of(Some(u32::MAX)), GIT_HOTSPOT_MONTHS_MAX);
    }

    #[test]
    fn a_file_is_hot_when_it_is_changed_often_and_complex() {
        let ranked = rank(vec![
            file("a.rs", 9, 20),
            file("b.rs", 2, 40),
            file("c.rs", 9, 3),
        ]);
        let out: Vec<_> = ranked
            .into_iter()
            .map(|ranked| out_of(ranked, 3, 10))
            .map(|file| (file.path, file.rank, file.hot))
            .collect();
        assert_eq!(
            out,
            vec![
                ("a.rs".to_owned(), 1, true),
                ("b.rs".to_owned(), 2, false),
                ("c.rs".to_owned(), 3, false),
            ]
        );
    }
}
