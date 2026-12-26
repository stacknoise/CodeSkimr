//! The briefing of a project (ADR 0238): the resource `codeskimr://<project>/briefing`. It puts
//! what an agent should know at the start of a conversation into one document: the layers, the
//! approved instructions of the project, how fresh the scan is, how far level 2 reaches, the
//! hotspots and the open critical marks. Each part is the answer of a tool of its own, cut short;
//! a part that cannot be read says why and does not take the others down.

use codeskimr_domain::{AnnotationKind, Principal};
use serde::Serialize;
use serde_json::Value;

use super::{SnapshotInfo, Tools, to_json};
use crate::args::{AnnotationsArgs, HotspotsArgs, InstructionsArgs};
use crate::consts::{BRIEFING_CLIENT, BRIEFING_LISTED, BUDGET_SHORT};
use crate::error::{CodeReport, McpError};

/// One part of the briefing: its content, or the code that says why it is missing.
#[derive(Serialize)]
struct Part {
    #[serde(skip_serializing_if = "Option::is_none")]
    content: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    unavailable: Option<CodeReport>,
}

impl Part {
    fn of(read: Result<Value, McpError>) -> Self {
        match read {
            Ok(content) => Self {
                content: Some(content),
                unavailable: None,
            },
            Err(error) => Self {
                content: None,
                unavailable: Some(error.report()),
            },
        }
    }
}

/// The document of the resource `briefing`.
#[derive(Serialize)]
struct Answer {
    project: String,
    /// Which scan the parts rest on and whether the folder changed since.
    snapshot: SnapshotInfo,
    architecture: Part,
    instructions: Part,
    reliability: Part,
    hotspots: Part,
    critical_marks: Part,
}

impl Tools {
    /// The briefing of a project.
    ///
    /// # Errors
    /// `MCP-201` and `MCP-203` for the project. A part that fails is reported inside the
    /// document.
    pub(super) fn briefing(&self, principal: Principal, project: u64) -> Result<Value, McpError> {
        let scope = self.scope(Some(project))?;
        to_json(&Answer {
            project: scope.project.name.as_str().to_owned(),
            snapshot: scope.info.clone(),
            architecture: Part::of(
                self.architecture_brief(&scope)
                    .and_then(|brief| to_json(&brief)),
            ),
            instructions: self.instructions_part(principal, project),
            reliability: Part::of(
                self.reliability(scope.project.id, (false, None))
                    .and_then(|found| to_json(&found)),
            ),
            hotspots: Part::of(self.get_hotspots(
                &principal,
                &HotspotsArgs {
                    project: Some(project),
                    limit: Some(BRIEFING_LISTED),
                    ..HotspotsArgs::default()
                },
            )),
            critical_marks: self.critical_part(principal, project),
        })
    }

    /// The approved instructions that cover the whole project, in the short budget.
    fn instructions_part(&self, principal: Principal, project: u64) -> Part {
        Part::of(self.get_instructions(
            &principal,
            &InstructionsArgs {
                budget: Some(BUDGET_SHORT.to_owned()),
                project: Some(project),
                ..InstructionsArgs::default()
            },
            BRIEFING_CLIENT,
        ))
    }

    /// The first critical marks of the project.
    fn critical_part(&self, principal: Principal, project: u64) -> Part {
        Part::of(self.list_annotations(
            &principal,
            &AnnotationsArgs {
                project: Some(project),
                kind: Some(AnnotationKind::Critical.label().to_owned()),
                limit: Some(BRIEFING_LISTED),
                ..AnnotationsArgs::default()
            },
        ))
    }
}
