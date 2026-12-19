//! The command behind the bars of the screen "Rules": how many references each rule is about
//! and how many of them are certain, so that "0 violations" says how much it stands on (ADR 0184).

use std::sync::Arc;

use codeskimr_application::error::CodedError;
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_application::rules::report_covered;
use codeskimr_domain::Permission;
use serde::Serialize;

use super::consts::{RULES_COVERAGE, RULES_COVERAGE_DESCRIPTION, RULES_COVERAGE_TITLE};
use super::explorer::ExplorerPorts;
use super::rules::ShowInput;
use crate::rules_check::project_files;

/// The references one rule is about.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RuleShareOut {
    /// The id of the rule, as in the answer of `rules.show`.
    pub id: String,
    /// References the rule is about that are certain: judged.
    pub checked: u64,
    /// References the rule is about that are only presumed: not judged.
    pub uncertain: u64,
}

/// The answer of `rules.coverage`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct CoverageOut {
    /// One entry per rule, in the order of `rules.show`; empty without a scan.
    pub rules: Vec<RuleShareOut>,
}

/// Counts what the rules of a project are about, certain and presumed.
pub struct RulesCoverage {
    pub(super) ports: Arc<ExplorerPorts>,
}

impl Command for RulesCoverage {
    type Input = ShowInput;
    type Output = CoverageOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(RULES_COVERAGE),
        title_key: RULES_COVERAGE_TITLE,
        description_key: RULES_COVERAGE_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    /// # Errors
    /// - `PRJ-201` for an unknown project.
    /// - `CFG-102` / `CFG-101` if the project file cannot be read, a coded failure of the `STO`
    ///   group.
    fn execute(&self, request: Request<'_, Self>) -> Result<CoverageOut, CodedError> {
        let (project, snapshot) = self.ports.project_and_newest(request.input.project)?;
        let Some(snapshot) = snapshot else {
            return Ok(CoverageOut::default());
        };
        let files = project_files(&self.ports.roots.file_dir(&project))?;
        let layers = files.layers.as_deref().unwrap_or(&project.layers);
        let answer = report_covered(
            &files.rules,
            layers,
            None,
            self.ports.references.as_ref(),
            snapshot.id,
        )?;
        Ok(CoverageOut {
            rules: answer
                .by_rule
                .into_iter()
                .map(|share| RuleShareOut {
                    id: share.id,
                    checked: share.checked,
                    uncertain: share.uncertain,
                })
                .collect(),
        })
    }
}
