//! `get_architecture`.

use codeskimr_application::access;
use codeskimr_domain::{CrateUses, Layer, LayerEdge, Principal, Project};
use serde::Serialize;
use serde_json::Value;

use super::{SnapshotInfo, Tools, to_json};
use crate::args::ArchitectureArgs;
use crate::consts::READ_TOOL_PERMISSION;
use crate::error::McpError;

#[derive(Serialize)]
struct LayerInfo {
    name: String,
    namespaces: Vec<String>,
    /// The layers this one may depend on; `null` when it has no limit.
    may_use: Option<Vec<String>>,
}

/// The code rules the project is checked against (`check_conventions`).
#[derive(Serialize)]
struct ConventionInfo {
    max_function_lines: u32,
    duplicate_similarity_percent: u32,
    duplicate_min_lines: u32,
    test_folders: Vec<String>,
}

#[derive(Serialize)]
struct Dependency {
    from: String,
    to: String,
    count: u32,
    violates_layering: bool,
    in_cycle: bool,
}

/// Imports of a package of the workspace that name no symbol of it (ADR 0136). Layers count them as
/// dependencies on the package, but what is used of it stays unknown.
#[derive(Serialize)]
pub(super) struct UnresolvedUses {
    /// The package as code writes it.
    package: String,
    /// The layer that holds the package, if one does.
    layer: Option<String>,
    /// How many imports point to the package as a whole.
    places: u32,
}

/// The imports without a symbol per package, for the answers of `get_architecture` and
/// `check_rules`.
pub(super) fn unresolved(project: &Project, uses: Vec<CrateUses>) -> Vec<UnresolvedUses> {
    uses.into_iter()
        .map(|used| UnresolvedUses {
            layer: project.layer_name_of(&used.module),
            package: used.name,
            places: used.places,
        })
        .collect()
}

#[derive(Serialize)]
struct Answer {
    snapshot: SnapshotInfo,
    project: String,
    layers: Vec<LayerInfo>,
    dependencies: Vec<Dependency>,
    /// The packages of the workspace whose imports name no symbol; absent when there are none.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    unresolved_uses: Vec<UnresolvedUses>,
    conventions: ConventionInfo,
}

fn layer(layer: &Layer) -> LayerInfo {
    LayerInfo {
        name: layer.name.as_str().to_owned(),
        namespaces: layer
            .namespaces
            .iter()
            .map(|namespace| namespace.as_str().to_owned())
            .collect(),
        may_use: layer
            .may_use
            .as_ref()
            .map(|names| names.iter().map(|name| name.as_str().to_owned()).collect()),
    }
}

// codeskimr: allow CHK-102 maps a layer edge into the dependency of the answer
fn dependency(edge: &LayerEdge) -> Dependency {
    Dependency {
        from: edge.from.as_str().to_owned(),
        to: edge.to.as_str().to_owned(),
        count: edge.count,
        violates_layering: edge.violates_layering,
        in_cycle: edge.in_cycle,
    }
}

impl Tools {
    fn conventions(&self) -> ConventionInfo {
        let limits = self.checker().limits();
        ConventionInfo {
            max_function_lines: limits.max_function_lines,
            duplicate_similarity_percent: limits.duplicate_similarity_percent,
            duplicate_min_lines: limits.duplicate_min_lines,
            test_folders: limits.test_folders.clone(),
        }
    }

    /// The layers of a project with their namespaces and the dependencies between them.
    ///
    /// # Errors
    /// `AUTH-401` if the principal may not read, `MCP-201` and `MCP-203` for the project,
    /// or the code of a failing port.
    pub fn get_architecture(
        &self,
        principal: &Principal,
        args: &ArchitectureArgs,
    ) -> Result<Value, McpError> {
        access::require(principal, READ_TOOL_PERMISSION)?;
        let scope = self.scope(args.project)?;
        let edges = self.index().layer_edges(scope.snapshot.id)?;
        to_json(&Answer {
            snapshot: scope.info,
            project: scope.project.name.as_str().to_owned(),
            layers: scope.project.layers.iter().map(layer).collect(),
            dependencies: edges.iter().map(dependency).collect(),
            unresolved_uses: unresolved(
                &scope.project,
                self.index().crate_uses(scope.snapshot.id)?,
            ),
            conventions: self.conventions(),
        })
    }
}
