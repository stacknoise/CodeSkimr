//! The documents of the resources (blueprint 10.4).

use codeskimr_application::access;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::Principal;
use serde::Serialize;
use serde_json::Value;

use super::architecture::ConventionInfo;
use super::{Tools, to_json};
use crate::args::ArchitectureArgs;
use crate::consts::READ_TOOL_PERMISSION;
use crate::error::McpError;
use crate::resources::ResourceKind;

/// A registered project, as far as a resource list needs it.
pub struct ResourceProject {
    /// The id the URI carries.
    pub id: u64,
    /// The display name.
    pub name: String,
}

#[derive(Serialize)]
struct ConventionsAnswer {
    project: String,
    conventions: ConventionInfo,
}

/// One code of the catalogue.
#[derive(Serialize)]
struct CodeInfo {
    id: &'static str,
    group: &'static str,
    class: u8,
    severity: &'static str,
    retryable: bool,
    description: &'static str,
    since: &'static str,
}

#[derive(Serialize)]
struct ErrorsAnswer {
    project: String,
    codes: Vec<CodeInfo>,
}

/// The codes that are in use, in the order of the registry.
fn codes() -> Vec<CodeInfo> {
    ErrorCode::ALL
        .into_iter()
        .map(ErrorCode::entry)
        .filter(|entry| !entry.deprecated)
        .map(|entry| CodeInfo {
            id: entry.id,
            group: entry.group.prefix(),
            class: entry.class.digit(),
            severity: entry.severity.label(),
            retryable: entry.retryable,
            description: entry.description,
            since: entry.since,
        })
        .collect()
}

impl Tools {
    /// The registered projects whose resources the principal may list.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not read, or the code of a failing port.
    pub fn resource_projects(
        &self,
        principal: &Principal,
    ) -> Result<Vec<ResourceProject>, McpError> {
        access::require(principal, READ_TOOL_PERMISSION)?;
        Ok(self
            .catalog()
            .overviews()?
            .into_iter()
            .filter(|overview| !overview.removing)
            .map(|overview| ResourceProject {
                id: overview.project.id.get(),
                name: overview.project.name.as_str().to_owned(),
            })
            .collect())
    }

    /// The document of one resource. The architecture is the answer of `get_architecture`, so a
    /// project that was never scanned is `MCP-203` here as well; the other two need no scan.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not read, `MCP-201` and `MCP-203` for the project, or the
    /// code of a failing port.
    pub fn read_resource(
        &self,
        principal: &Principal,
        project: u64,
        kind: ResourceKind,
    ) -> Result<Value, McpError> {
        access::require(principal, READ_TOOL_PERMISSION)?;
        match kind {
            ResourceKind::Architecture => self.get_architecture(
                principal,
                &ArchitectureArgs {
                    project: Some(project),
                    limit: None,
                    offset: None,
                },
            ),
            ResourceKind::Conventions => {
                let project = self.project(Some(project))?;
                to_json(&ConventionsAnswer {
                    project: project.name.as_str().to_owned(),
                    conventions: self.conventions(),
                })
            }
            ResourceKind::Briefing => self.briefing(*principal, project),
            ResourceKind::Errors => {
                let project = self.project(Some(project))?;
                to_json(&ErrorsAnswer {
                    project: project.name.as_str().to_owned(),
                    codes: codes(),
                })
            }
        }
    }
}
