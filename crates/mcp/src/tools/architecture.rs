//! `get_architecture`.

use codeskimr_application::access;
use std::collections::HashMap;

use codeskimr_domain::{
    CrateUses, Layer, LayerEdge, NamespaceFiles, NamespaceGraph, Principal, ProbableEdge, Project,
    only_probable,
};
use serde::Serialize;
use serde_json::Value;

use super::{PageWindow, Scope, SnapshotInfo, Tools, to_json};
use crate::args::ArchitectureArgs;
use crate::consts::{READ_TOOL_PERMISSION, WITHOUT_LAYER_FILES_LIMIT};
use crate::error::{CodeReport, McpError};

#[derive(Serialize)]
struct LayerInfo {
    name: String,
    namespaces: Vec<String>,
    /// The layers this one may depend on; `null` when it has no limit.
    may_use: Option<Vec<String>>,
}

/// The code rules the project is checked against (`check_conventions`).
#[derive(Serialize)]
pub(super) struct ConventionInfo {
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

/// A dependency between two layers that only probable references show (issue #1061): the resolver
/// found a name that fits several symbols, none of them in the layer of the caller. Never counted
/// in `dependencies`, never judged by a rule.
#[derive(Serialize)]
struct ProbableDependency {
    from: String,
    to: String,
    /// How many places refer into the layer.
    places: u32,
}

fn probable(edge: &ProbableEdge) -> ProbableDependency {
    ProbableDependency {
        from: edge.from.as_str().to_owned(),
        to: edge.to.as_str().to_owned(),
        places: edge.places,
    }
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

/// A namespace that no layer holds, with the files that hold its symbols.
#[derive(Serialize)]
struct UnlayeredNamespace {
    /// The qualified name.
    name: String,
    /// How many files hold symbols of it.
    files_total: usize,
    /// The first of them, by path, at most [`WITHOUT_LAYER_FILES_LIMIT`].
    files: Vec<String>,
}

/// The namespaces that no layer holds: the layer rules do not look at them, so a rule that finds
/// nothing says nothing about them.
#[derive(Serialize)]
struct WithoutLayer {
    /// How many namespaces no layer holds.
    total: usize,
    /// The page of them, by name, with their files.
    namespaces: Vec<UnlayeredNamespace>,
    /// The `offset` of the next page, absent on the last page.
    #[serde(skip_serializing_if = "Option::is_none")]
    next_offset: Option<usize>,
    /// That the list was cut, as in the other lists that are read in pages.
    #[serde(skip_serializing_if = "Option::is_none")]
    notice: Option<CodeReport>,
}

/// The namespaces of the snapshot that no layer holds, by name; none if the project has no layers.
fn unlayered(project: &Project, graph: &NamespaceGraph) -> Vec<String> {
    if project.layers.is_empty() {
        return Vec::new();
    }
    graph
        .namespaces
        .iter()
        .map(|node| node.name.as_str())
        .filter(|name| project.layer_name_of(name).is_none())
        .map(str::to_owned)
        .collect()
}

/// The page `window` of the namespaces `names` that no layer holds, with the `files` of the page;
/// `None` if there are none.
fn without_layer(
    names: &[String],
    files: &[NamespaceFiles],
    window: PageWindow,
) -> Option<WithoutLayer> {
    let paths: HashMap<&str, &[String]> = files
        .iter()
        .map(|found| (found.name.as_str(), found.paths.as_slice()))
        .collect();
    let namespaces = window
        .take(names)
        .map(|name| {
            let own = paths.get(name.as_str()).copied().unwrap_or_default();
            UnlayeredNamespace {
                name: name.clone(),
                files_total: own.len(),
                files: own
                    .iter()
                    .take(WITHOUT_LAYER_FILES_LIMIT)
                    .cloned()
                    .collect(),
            }
        })
        .collect();
    let next_offset = window.next_offset(names.len());
    (!names.is_empty()).then(|| WithoutLayer {
        total: names.len(),
        namespaces,
        next_offset,
        notice: window.notice(next_offset, Some(names.len())),
    })
}

#[derive(Serialize)]
struct Answer {
    snapshot: SnapshotInfo,
    project: String,
    layers: Vec<LayerInfo>,
    dependencies: Vec<Dependency>,
    /// The dependencies between layers that only probable references show; absent when there are
    /// none. An empty `dependencies` is "none" only if this is absent as well.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    probable_dependencies: Vec<ProbableDependency>,
    /// The packages of the workspace whose imports name no symbol; absent when there are none.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    unresolved_uses: Vec<UnresolvedUses>,
    /// The namespaces that no layer holds; absent when there are none or the project has no layers.
    #[serde(skip_serializing_if = "Option::is_none")]
    without_layer: Option<WithoutLayer>,
    conventions: ConventionInfo,
}

/// The layers and the dependencies between them: the short form of the architecture, for the
/// briefing.
#[derive(Serialize)]
pub(super) struct Brief {
    layers: Vec<LayerInfo>,
    dependencies: Vec<Dependency>,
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
    /// The layers of the project and the dependencies between them.
    ///
    /// # Errors
    /// The code of a failing port.
    pub(super) fn architecture_brief(&self, scope: &Scope) -> Result<Brief, McpError> {
        let edges = self.index().layer_edges(scope.snapshot.id)?;
        Ok(Brief {
            layers: scope.project.layers.iter().map(layer).collect(),
            dependencies: edges.iter().map(dependency).collect(),
        })
    }

    pub(super) fn conventions(&self) -> ConventionInfo {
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
        let window = self.list_window(args.offset, args.limit);
        let edges = self.index().layer_edges(scope.snapshot.id)?;
        let graph = self.index().namespace_graph(scope.snapshot.id)?;
        let unlayered_names = unlayered(&scope.project, &graph);
        let page: Vec<String> = window.take(&unlayered_names).cloned().collect();
        let files = if page.is_empty() {
            Vec::new()
        } else {
            self.index().namespace_files(scope.snapshot.id, &page)?
        };
        to_json(&Answer {
            snapshot: scope.info.clone(),
            project: scope.project.name.as_str().to_owned(),
            layers: scope.project.layers.iter().map(layer).collect(),
            dependencies: edges.iter().map(dependency).collect(),
            probable_dependencies: only_probable(
                &edges,
                self.index()
                    .probable_layer_edges(scope.snapshot.id, &scope.project.layers)?,
            )
            .iter()
            .map(probable)
            .collect(),
            unresolved_uses: unresolved(
                &scope.project,
                self.index().crate_uses(scope.snapshot.id)?,
            ),
            without_layer: without_layer(&unlayered_names, &files, window),
            conventions: self.conventions(),
        })
    }
}

#[cfg(test)]
mod tests {
    use codeskimr_domain::{
        FolderPath, LayerName, NamespaceNode, ProjectId, ProjectName, ProjectSource, QualifiedName,
    };

    use super::*;

    fn project(layers: Vec<Layer>) -> Project {
        Project {
            id: ProjectId::new(1),
            name: ProjectName::new("Demo").unwrap(),
            source: ProjectSource::Folder(FolderPath::new("/work/demo").unwrap()),
            layers,
        }
    }

    fn core_layer() -> Layer {
        Layer {
            may_use: None,
            name: LayerName::new("Core").unwrap(),
            namespaces: vec![QualifiedName::new("app.core").unwrap()],
            level: None,
        }
    }

    fn graph(names: &[&str]) -> NamespaceGraph {
        NamespaceGraph {
            namespaces: names
                .iter()
                .map(|name| NamespaceNode::counted(QualifiedName::new(*name).unwrap(), 1, 1))
                .collect(),
            edges: Vec::new(),
        }
    }

    fn window(offset: usize, limit: usize) -> PageWindow {
        PageWindow {
            offset,
            limit,
            clamped: false,
        }
    }

    fn files(name: &str, count: usize) -> NamespaceFiles {
        NamespaceFiles {
            name: name.to_owned(),
            paths: (0..count).map(|at| format!("{name}/{at}.rs")).collect(),
        }
    }

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn namespaces_below_no_layer_are_listed_by_name() {
        let all = ["app.core", "app.core.io", "app.coreish", "tests"];
        let found = unlayered(&project(vec![core_layer()]), &graph(&all));
        assert_eq!(found, ["app.coreish", "tests"]);
        assert_eq!(unlayered(&project(Vec::new()), &graph(&all)).len(), 0);
    }

    #[test]
    fn a_page_names_the_total_and_the_files_of_its_namespaces() {
        let listed = names(&["app.coreish", "tests"]);
        let every = [files("app.coreish", 2), files("tests", 1)];
        let found = without_layer(&listed, &every, window(0, 10)).unwrap();
        assert_eq!(found.total, 2);
        assert_eq!(found.next_offset, None);
        assert!(found.notice.is_none());
        let shown: Vec<(&str, usize)> = found
            .namespaces
            .iter()
            .map(|one| (one.name.as_str(), one.files_total))
            .collect();
        assert_eq!(shown, [("app.coreish", 2), ("tests", 1)]);
        assert_eq!(
            found.namespaces[0].files,
            ["app.coreish/0.rs", "app.coreish/1.rs"]
        );
    }

    #[test]
    fn the_namespaces_without_a_layer_are_read_in_pages() {
        let listed = names(&["a", "b", "c"]);
        let first = without_layer(&listed, &[], window(0, 2)).unwrap();
        assert_eq!(first.namespaces.len(), 2);
        assert_eq!(first.next_offset, Some(2));
        assert!(first.notice.is_some());
        let last = without_layer(&listed, &[], window(2, 2)).unwrap();
        assert_eq!(last.namespaces.len(), 1);
        assert_eq!(last.next_offset, None);
    }

    #[test]
    fn nothing_is_named_when_there_is_no_namespace_without_a_layer() {
        assert!(without_layer(&[], &[], window(0, 10)).is_none());
    }
}
