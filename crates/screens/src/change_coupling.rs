//! The command behind the change coupling tab of the statistics (ADR 0220): pairs of files that
//! had other content in the same scans. Git is not read; one scan can bundle several commits.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::change_coupling::{
    CoupledPair, CouplingAsk, CouplingReport, coupling_of,
};
use codeskimr_application::error::CodedError;
use codeskimr_application::language_input::language_of;
use codeskimr_application::ports::{CodeIndex, FileHistory, ProjectRepository, ReferencePlaces};
use codeskimr_application::registry::{Command, CommandDescriptor, Request};
use codeskimr_domain::{Permission, ProjectId};
use serde::{Deserialize, Serialize};

use crate::consts::{
    STATS_CHANGE_COUPLING, STATS_CHANGE_COUPLING_DESCRIPTION, STATS_CHANGE_COUPLING_TITLE,
};
use crate::diff_descriptor;

/// What the change coupling command reads.
pub struct CouplingPorts {
    /// The projects, to check that the one asked for exists.
    pub projects: Arc<dyn ProjectRepository>,
    /// The history of the files over the scans.
    pub history: Arc<dyn FileHistory>,
    /// The files and types of the newest snapshot.
    pub index: Arc<dyn CodeIndex>,
    /// The certain and probable references between files, to tell hidden pairs from linked ones.
    pub references: Arc<dyn ReferencePlaces>,
}

/// The input of `stats.change_coupling`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CouplingInput {
    /// Id of the project.
    pub project: u64,
    /// The number of last scans to read; the default if left out.
    #[serde(default)]
    pub window: Option<u32>,
    /// Shared scans a pair needs at least; the default if left out.
    #[serde(default)]
    pub min_shared: Option<u32>,
    /// Scans with more changed files are skipped; zero keeps all, the default if left out.
    #[serde(default)]
    pub max_files: Option<u32>,
    /// Skip scans made by another program version than the scan before (default: yes).
    #[serde(default)]
    pub skip_updates: Option<bool>,
    /// Only pairs without a dependency in the code.
    #[serde(default)]
    pub only_hidden: bool,
    /// Most pairs of the answer; the default if left out, never more than the maximum.
    #[serde(default)]
    pub limit: Option<u32>,
    /// Only files of this language (id of the language pack); all if left out.
    #[serde(default)]
    pub language: Option<String>,
}

/// One pair of the answer, with the type the explorer opens for each file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CoupledPairOut {
    /// The pair and its numbers.
    #[serde(flatten)]
    pub pair: CoupledPair,
    /// The first type of the first file, which the explorer opens; `None` without a type.
    pub type_a: Option<u64>,
    /// The first type of the second file.
    pub type_b: Option<u64>,
}

/// The output of `stats.change_coupling`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct CouplingOut {
    /// Scans that were counted.
    pub scans: u32,
    /// Scans that were skipped as mass edits or as made after an update.
    pub skipped: u32,
    /// Pairs that reach the minimum, before the filter for hidden pairs and the limit.
    pub total: u32,
    /// Of them the pairs without a dependency in the code.
    pub hidden: u32,
    /// The pairs, the most coupled first.
    pub pairs: Vec<CoupledPairOut>,
}

/// Lists the files that change in the same scans.
pub struct StatsChangeCoupling {
    pub(crate) ports: Arc<CouplingPorts>,
}

impl Command for StatsChangeCoupling {
    type Input = CouplingInput;
    type Output = CouplingOut;

    const DESCRIPTOR: CommandDescriptor = diff_descriptor(
        STATS_CHANGE_COUPLING,
        STATS_CHANGE_COUPLING_TITLE,
        STATS_CHANGE_COUPLING_DESCRIPTION,
    );

    fn execute(&self, request: Request<'_, Self>) -> Result<CouplingOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let ports = &self.ports;
        let input = request.input;
        let project = ProjectId::new(input.project);
        ports.projects.project(project)?;
        let ask = CouplingAsk {
            window: input.window,
            min_shared: input.min_shared,
            max_files: input.max_files,
            skip_updates: input.skip_updates,
            only_hidden: input.only_hidden,
            limit: input.limit,
            language: language_of(input.language.as_deref())?,
        };
        let report = coupling_of(
            (
                ports.history.as_ref(),
                ports.index.as_ref(),
                ports.references.as_ref(),
            ),
            project,
            &ask,
        )?;
        with_types(ports.history.as_ref(), project, report)
    }
}

pub(crate) fn with_types(
    history: &dyn FileHistory,
    project: ProjectId,
    report: CouplingReport,
) -> Result<CouplingOut, CodedError> {
    let paths: Vec<String> = report
        .pairs
        .iter()
        .flat_map(|pair| [pair.a.clone(), pair.b.clone()])
        .collect();
    let types = history.first_types(project, &paths)?;
    let type_of = |path: &str| {
        types
            .iter()
            .find(|(known, _)| known == path)
            .map(|(_, symbol)| *symbol)
    };
    Ok(CouplingOut {
        scans: report.scans,
        skipped: report.skipped,
        total: report.total,
        hidden: report.hidden,
        pairs: report
            .pairs
            .into_iter()
            .map(|pair| CoupledPairOut {
                type_a: type_of(&pair.a),
                type_b: type_of(&pair.b),
                pair,
            })
            .collect(),
    })
}
