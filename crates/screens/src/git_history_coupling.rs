//! The command `git_history.coupling`: pairs of files that commits change together (ADR 0263,
//! package 4). It is the Git form of `stats.change_coupling`: the same counting and the same
//! column "hidden" (no reference in the code between the two files), with commits in place of
//! scans.
//!
//! The answer holds paths and numbers only, never an author or a subject, so it needs no proof of
//! the UI. Commits that changed more files than the import compares carry no files and do not
//! count (ADR 0221).

use std::sync::Arc;

use codeskimr_application::{
    change_coupling::{CouplingAsk, coupling_over},
    error::CodedError,
    language_input::language_of,
    ports::{Clock, CodeIndex, FileHistory, GitHistoryStore, ProjectRepository, ReferencePlaces},
    registry::{Command, CommandDescriptor, Request},
};
use serde::{Deserialize, Serialize};

use crate::change_coupling::{CoupledPairOut, with_types};
use crate::consts::{
    GIT_COUPLING_COMMITS_MAX, GIT_COUPLING_MONTHS, GIT_COUPLING_MONTHS_MAX, GIT_HISTORY_COUPLING,
    GIT_HISTORY_COUPLING_DESCRIPTION, GIT_HISTORY_COUPLING_TITLE, GIT_IMPORT_MONTH_SECONDS,
};
use crate::diff_descriptor;
use crate::git_history_file::readable_project;

/// What `git_history.coupling` reads.
pub struct GitCouplingPorts {
    /// The projects, to check that the one asked for exists.
    pub projects: Arc<dyn ProjectRepository>,
    /// The settings and the stored commits.
    pub store: Arc<dyn GitHistoryStore>,
    /// The files and types of the newest snapshot.
    pub index: Arc<dyn CodeIndex>,
    /// The types of the files, which the explorer opens.
    pub history: Arc<dyn FileHistory>,
    /// The certain and probable references between files, to tell hidden pairs from linked ones.
    pub references: Arc<dyn ReferencePlaces>,
    /// The time, to count the months back from now.
    pub clock: Arc<dyn Clock>,
}

/// The input of `git_history.coupling`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GitCouplingInput {
    /// Id of the project.
    pub project: u64,
    /// How many months of 30 days back the commits count; the default if left out.
    #[serde(default)]
    pub months: Option<u32>,
    /// Commits a pair needs together at least; the default if left out.
    #[serde(default)]
    pub min_shared: Option<u32>,
    /// Commits with more changed files are skipped; the default if left out.
    #[serde(default)]
    pub max_files: Option<u32>,
    /// Only pairs without a reference in the code.
    #[serde(default)]
    pub only_hidden: bool,
    /// Most pairs of the answer; the default if left out, never more than the maximum.
    #[serde(default)]
    pub limit: Option<u32>,
    /// Only files of this language (id of the language pack); all if left out.
    #[serde(default)]
    pub language: Option<String>,
}

/// The answer of `git_history.coupling`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct GitCouplingAnswer {
    /// Whether the project reads its Git history; `false` means that nothing was read.
    pub enabled: bool,
    /// The months of the period.
    pub months: u32,
    /// Commits that were counted.
    pub commits: u32,
    /// Commits that were skipped because they changed more files than allowed.
    pub skipped: u32,
    /// Older commits of the period were left out because there are more than the limit.
    pub truncated: bool,
    /// Pairs that reach the minimum, before the filter for hidden pairs and the limit.
    pub total: u32,
    /// Of them the pairs without a reference in the code.
    pub hidden: u32,
    /// The pairs, the most coupled first; `shared` counts commits.
    pub pairs: Vec<CoupledPairOut>,
}

/// Lists the files that commits change together.
pub struct GitHistoryCoupling {
    pub(super) ports: Arc<GitCouplingPorts>,
}

impl Command for GitHistoryCoupling {
    type Input = GitCouplingInput;
    type Output = GitCouplingAnswer;

    const DESCRIPTOR: CommandDescriptor = diff_descriptor(
        GIT_HISTORY_COUPLING,
        GIT_HISTORY_COUPLING_TITLE,
        GIT_HISTORY_COUPLING_DESCRIPTION,
    );

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project, `PRJ-107` for a
    /// language that is not one.
    fn execute(&self, request: Request<'_, Self>) -> Result<GitCouplingAnswer, CodedError> {
        let (ports, input) = (&self.ports, request.input);
        let project = readable_project(ports.projects.as_ref(), *request.principal, input.project)?;
        let language = language_of(input.language.as_deref())?;
        let months = input
            .months
            .unwrap_or(GIT_COUPLING_MONTHS)
            .clamp(1, GIT_COUPLING_MONTHS_MAX);
        let mut answer = GitCouplingAnswer {
            months,
            ..GitCouplingAnswer::default()
        };
        if !ports.store.git_settings(project)?.enabled {
            return Ok(answer);
        }
        let back = i64::from(months) * GIT_IMPORT_MONTH_SECONDS;
        let since = ports.clock.now().0.saturating_sub(back);
        let read = ports.store.git_commit_changes(
            project,
            since,
            language.as_ref(),
            GIT_COUPLING_COMMITS_MAX,
        )?;
        let report = coupling_over(
            &read.commits,
            (ports.index.as_ref(), ports.references.as_ref()),
            project,
            &ask_of(&input),
        )?;
        let (commits, skipped) = (report.scans, report.skipped);
        let found = with_types(ports.history.as_ref(), project, report)?;
        answer.enabled = true;
        answer.commits = commits;
        answer.skipped = skipped;
        answer.truncated = read.truncated;
        answer.total = found.total;
        answer.hidden = found.hidden;
        answer.pairs = found.pairs;
        Ok(answer)
    }
}

/// What the caller asked for, in the terms of the counting; every commit counts, there are no
/// updates of the program to skip.
fn ask_of(input: &GitCouplingInput) -> CouplingAsk {
    CouplingAsk {
        min_shared: input.min_shared,
        max_files: input.max_files,
        skip_updates: Some(false),
        only_hidden: input.only_hidden,
        limit: input.limit,
        ..CouplingAsk::default()
    }
}
