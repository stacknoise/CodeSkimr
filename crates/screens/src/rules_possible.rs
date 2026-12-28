//! The command `rules.possible`: what the rules would find if the resolver were sure about the
//! references it left out (ADR 0140), for the list under the rules of the screen. The same list as
//! `codeskimr rules` shows as "possible violations": it is never counted, never held and never
//! part of the exit code.

use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{CodeIndex, ProjectRepository};
use codeskimr_application::registry::{Command, CommandDescriptor, Request};
use codeskimr_application::rules::{Outcome, Place, RuleKind, RulesChecks};
use codeskimr_domain::{COLUMN_OFFSET, LINE_OFFSET, Permission, ProjectId};
use serde::{Deserialize, Serialize};

use crate::consts::{
    RULE_KIND_CYCLES, RULE_KIND_FORBID, RULE_KIND_LAYERS, RULE_KIND_PUBLIC_API, RULES_POSSIBLE,
    RULES_POSSIBLE_DESCRIPTION, RULES_POSSIBLE_TITLE,
};
use crate::diff_descriptor;

/// What `rules.possible` reads.
pub struct RulesPossiblePorts {
    /// The projects, to check that the one asked for exists.
    pub projects: Arc<dyn ProjectRepository>,
    /// The newest scan of the project.
    pub index: Arc<dyn CodeIndex>,
    /// The rules, judged over the certain and the uncertain references.
    pub checks: Arc<dyn RulesChecks>,
}

/// The input of `rules.possible`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct RulesPossibleInput {
    /// Id of the project.
    pub project: u64,
}

/// One place of a possible violation, as the editor counts: lines and columns start at 1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PossiblePlace {
    /// File, relative to the project.
    pub path: String,
    /// Line of the reference.
    pub line: u32,
    /// Column of the reference.
    pub column: u32,
}

/// A reference that would break a rule if the resolver were sure about it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PossibleViolation {
    /// The id of the rule it would break, as `rules.show` names it.
    pub rule: String,
    /// `layers`, `cycles`, `forbid` or `public_api`.
    pub kind: &'static str,
    /// The symbol that refers.
    pub from: String,
    /// The symbol it would reach.
    pub to: String,
    /// Every place of the reference.
    pub places: Vec<PossiblePlace>,
}

/// The answer of `rules.possible`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RulesPossibleOut {
    /// Whether the project has a scan; without one nothing can be judged.
    pub scanned: bool,
    /// The possible violations, rule by rule, in the order of the rules.
    pub violations: Vec<PossibleViolation>,
}

/// Shows the possible violations of the rules of a project.
pub struct RulesPossible {
    /// What the command reads.
    pub ports: Arc<RulesPossiblePorts>,
}

impl Command for RulesPossible {
    type Input = RulesPossibleInput;
    type Output = RulesPossibleOut;

    const DESCRIPTOR: CommandDescriptor = diff_descriptor(
        RULES_POSSIBLE,
        RULES_POSSIBLE_TITLE,
        RULES_POSSIBLE_DESCRIPTION,
    );

    /// # Errors
    /// `AUTH-401` without the right to read, `PRJ-201` for an unknown project, `CFG-101` or
    /// `CFG-102` if the project file or the held state cannot be read.
    fn execute(&self, request: Request<'_, Self>) -> Result<RulesPossibleOut, CodedError> {
        let ports = &self.ports;
        access::require(request.principal, Permission::Read)?;
        let project = ports
            .projects
            .project(ProjectId::new(request.input.project))?;
        let Some(snapshot) = ports.index.latest_snapshot(project.id)? else {
            return Ok(RulesPossibleOut {
                scanned: false,
                violations: Vec::new(),
            });
        };
        let report = ports.checks.check(&project, snapshot.id)?;
        Ok(RulesPossibleOut {
            scanned: true,
            violations: report.possible.iter().flat_map(violations_of).collect(),
        })
    }
}

fn kind_of(kind: RuleKind) -> &'static str {
    match kind {
        RuleKind::Layers => RULE_KIND_LAYERS,
        RuleKind::Cycles => RULE_KIND_CYCLES,
        RuleKind::Forbid => RULE_KIND_FORBID,
        RuleKind::PublicApi => RULE_KIND_PUBLIC_API,
    }
}

fn violations_of(outcome: &Outcome) -> Vec<PossibleViolation> {
    outcome
        .violations
        .iter()
        .map(|violation| PossibleViolation {
            rule: outcome.id.clone(),
            kind: kind_of(outcome.kind),
            from: violation.from.to_string(),
            to: violation.to.to_string(),
            places: violation.places.iter().map(editor_place).collect(),
        })
        .collect()
}

/// A place as an editor counts it, from the 0-based span of the index.
fn editor_place(place: &Place) -> PossiblePlace {
    let start = place.span.start();
    PossiblePlace {
        path: place.path.to_string(),
        line: start.line + LINE_OFFSET,
        column: start.column + COLUMN_OFFSET,
    }
}

#[cfg(test)]
#[path = "rules_possible_tests.rs"]
mod tests;
