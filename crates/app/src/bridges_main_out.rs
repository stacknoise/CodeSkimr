//! The answers of `bridges.show`: for a project of its own the rules with their links (ADR 0126),
//! for a main project the links across its sub projects and the scans they come from (ADR 0256).

use codeskimr_application::bridge_main_report::MainBridgeReport;
use codeskimr_application::bridge_report::{BridgeReport, bridge_report, rules_report};
use codeskimr_application::bridges::BridgeLinks;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{CodeIndex, ProjectRepository};
use codeskimr_domain::{Project, ProjectId};
use serde::Serialize;

/// The bridges of a main project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MainBridgesOut {
    /// Always `true`: this is the answer for a main project, not for a project of its own.
    pub main: bool,
    /// The version of the project file as `bridges.show` read it, for `bridges.set` to refuse a
    /// file that changed meanwhile; empty in the answer of the console.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub file_version: String,
    /// The links across the sub projects and the scans they come from.
    #[serde(flatten)]
    pub report: MainBridgeReport,
}

/// The answer of `bridges.show`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BridgesOut {
    /// Whether the project has a scan; before the first one the rules are listed with no links.
    pub scanned: bool,
    /// The version of the project file as `bridges.show` read it, for `bridges.set` to refuse a
    /// file that changed meanwhile; empty for a Git project and in the answer of the console.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub file_version: String,
    /// The rules with their links.
    #[serde(flatten)]
    pub report: BridgeReport,
}

/// The answer of `bridges.show`: the bridges across the sub projects for a main project, the
/// bridges of the project itself for any other.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum BridgesShown {
    /// A main project (ADR 0256).
    Main(MainBridgesOut),
    /// A project of its own, or a sub project.
    Own(BridgesOut),
}

/// The answer of `bridges.show` for one project, also what `codeskimr bridges` prints.
///
/// # Errors
/// `PRJ-201` for an unknown project, `CFG-101` / `CFG-102` if the project file cannot be read or
/// holds an invalid value, `CFG-114` for a rule of a main project that names no sub project of it,
/// otherwise a coded failure of the `STO` group.
pub(crate) fn bridges_answer(
    ports: (&dyn ProjectRepository, &dyn CodeIndex, &dyn BridgeLinks),
    project: ProjectId,
) -> Result<BridgesShown, CodedError> {
    let found = ports.0.project(project)?;
    Ok(match ports.2.main_report(&found)? {
        Some(report) => BridgesShown::Main(MainBridgesOut {
            main: true,
            file_version: String::new(),
            report,
        }),
        None => BridgesShown::Own(own_answer(ports, &found)?),
    })
}

fn own_answer(
    (_, index, bridges): (&dyn ProjectRepository, &dyn CodeIndex, &dyn BridgeLinks),
    found: &Project,
) -> Result<BridgesOut, CodedError> {
    let project = found.id;
    let Some(snapshot) = index.latest_snapshot(project)? else {
        return Ok(BridgesOut {
            scanned: false,
            file_version: String::new(),
            report: rules_report(&bridges.rules(found)?),
        });
    };
    let view = bridges.view(found, snapshot.id)?;
    Ok(BridgesOut {
        scanned: true,
        file_version: String::new(),
        report: bridge_report(&view, index, snapshot.id)?,
    })
}
