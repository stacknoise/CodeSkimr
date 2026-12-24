//! The commands of the explorer: the tree of layers, namespaces and types, and one symbol with
//! its members.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use codeskimr_application::abapgit::package_folder;
use codeskimr_application::access;
use codeskimr_application::config::MetricThresholds;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    CodeIndex, CodeOutline, OutlineNode, SourceText, SyntaxHighlighter,
};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    LanguageId, Layer, Permission, Project, ProjectId, ProjectSource, Snapshot, SymbolId,
    SymbolKind,
};
use codeskimr_screens::outline_names::{
    holder_name, holds_members, in_file_module, in_package, is_namespace_module, layer_index,
    namespace_of, own_members,
};
use serde::{Deserialize, Serialize};

use super::consts::{EXPLORER_OUTLINE, OUTLINE_DESCRIPTION, OUTLINE_TITLE, QUALIFIED_SEPARATOR};
use super::scope::read_package_description;
use crate::consts::ABAPGIT_PACKAGE_FILES_MAX;
use crate::project_roots::ProjectRoots;
use crate::starting_folders::starting_folder;

/// What the explorer reads: the project repository for the layers, the index for one symbol, the
/// outline for the tree and the project folder for the source of a declaration.
pub struct ExplorerPorts {
    pub(super) projects: Arc<dyn codeskimr_application::ports::ProjectRepository>,
    pub(super) index: Arc<dyn CodeIndex>,
    pub(super) outline: Arc<dyn CodeOutline>,
    pub(super) text: Arc<dyn SourceText>,
    pub(super) highlighter: Arc<dyn SyntaxHighlighter>,
    pub(super) thresholds: MetricThresholds,
    pub(super) references: Arc<dyn codeskimr_application::ports::ReferencePlaces>,
    /// The bridges of a project, for `bridges.show` (ADR 0126).
    pub(super) bridges: Arc<dyn codeskimr_application::bridges::BridgeLinks>,
    /// The languages whose namespaces are the folders of their files (`namespace = "folder"`
    /// of the pack, ADR 0113).
    pub(super) folder_languages: Vec<codeskimr_domain::LanguageId>,
    /// The folder names that a scan does not enter (`scan.excluded_folders`).
    pub(super) excluded_folders: Vec<String>,
    pub(super) roots: ProjectRoots,
}

impl ExplorerPorts {
    /// A registered project and its newest snapshot, `None` before the first scan.
    ///
    /// # Errors
    /// `PRJ-201` for an unknown project.
    pub(super) fn project_and_newest(
        &self,
        project: u64,
    ) -> Result<(Project, Option<Snapshot>), CodedError> {
        let found = self.projects.project(ProjectId::new(project))?;
        let snapshot = self.index.latest_snapshot(found.id)?;
        Ok((found, snapshot))
    }

    /// The newest snapshot of a registered project.
    ///
    /// # Errors
    /// `PRJ` code for an unknown project, `MCP-203` before the first scan.
    pub(super) fn newest(&self, project: u64) -> Result<Snapshot, CodedError> {
        let id = ProjectId::new(project);
        self.projects.project(id)?;
        self.index
            .latest_snapshot(id)?
            .ok_or_else(|| CodedError::new(ErrorCode::ProjectNotScanned))
    }
}

/// A type in the tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TypeNode {
    /// Id of the symbol.
    pub id: u64,
    /// Simple name.
    pub name: String,
    /// Qualified name: with `kind` it is the key of the annotations of the type (ADR 0068).
    /// Left out of the answer for a type in the list of its namespace whose name is the name of
    /// the namespace, a dot and the type name; the reader puts it together again (#651).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qualified_name: Option<String>,
    /// Kind label.
    pub kind: &'static str,
    /// Number of direct members.
    pub members: u32,
    /// Id of the language pack of the declaring file. Left out of the answer for a type in the
    /// list of its namespace that has the language of the namespace (#651).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// What the qualified names of the symbols inside a module start with, if that is not its own
    /// qualified name (ADR 0052): the tree counts the critical symbols below a closed row by it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_scope: Option<String>,
}

/// A namespace with its types.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NamespaceNode {
    /// Qualified name of the namespace, empty for types without one.
    pub name: String,
    /// Its types, ordered by name. Left out of the answer when there are none.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub types: Vec<TypeNode>,
    /// The language most of its types have, `None` without types.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// The file module that has this very name (Python, Rust, TypeScript, JavaScript: the file
    /// is the namespace), so the tree can show and open it. `None` if no file is the namespace.
    pub module: Option<TypeNode>,
    /// Other symbols that hold functions or constants of this namespace: a namespace symbol (a
    /// TypeScript `namespace`, a Kotlin package, declared in one or more files) or the module of
    /// a file without a namespace. `members` counts the members that are no rows of the tree.
    /// Left out of the answer when there are none.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub holders: Vec<TypeNode>,
    /// Whether the name is the path of a file (a file without a namespace in a language that has
    /// them, ADR 0036) and no namespace name: the tree shows it as one row, named by the file.
    /// Left out of the answer when it is false.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub file: bool,
    /// The description of the package (abapGit: `package.devc.xml`); left out of the answer when
    /// there is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// A layer with its namespaces; the name is empty for types that belong to no layer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LayerNode {
    /// Name of the layer.
    pub name: String,
    /// Its namespaces, ordered by name.
    pub namespaces: Vec<NamespaceNode>,
}

/// The limits behind the colours of the metrics, so the column tooltips can name them.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Thresholds {
    /// Complexity up to this value is good.
    pub complexity_good_max: u32,
    /// Complexity up to this value is medium.
    pub complexity_medium_max: u32,
    /// Maintainability from this value is good.
    pub maintainability_good_min: u32,
    /// Maintainability from this value is medium.
    pub maintainability_medium_min: u32,
    /// Instability up to this value is stable.
    pub instability_stable_max: f64,
    /// Instability up to this value is medium.
    pub instability_medium_max: f64,
}

impl From<&MetricThresholds> for Thresholds {
    fn from(config: &MetricThresholds) -> Self {
        Self {
            complexity_good_max: config.cyclomatic_good_max,
            complexity_medium_max: config.cyclomatic_medium_max,
            maintainability_good_min: config.maintainability_good_min,
            maintainability_medium_min: config.maintainability_medium_min,
            instability_stable_max: config.instability_stable_max,
            instability_medium_max: config.instability_medium_max,
        }
    }
}

/// The tree of the newest snapshot.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Outline {
    /// Id of the snapshot, `None` before the first scan.
    pub snapshot: Option<u64>,
    /// Layers in their declared order; types that belong to none come last, with an empty name.
    pub layers: Vec<LayerNode>,
    /// The limits behind the colours of the metrics.
    pub thresholds: Thresholds,
}

/// The input of both commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct OutlineInput {
    /// Id of the project.
    pub project: u64,
}

/// What one namespace holds while the tree is built.
#[derive(Debug, Clone, Default)]
struct Space {
    types: Vec<TypeNode>,
    module: Option<TypeNode>,
    holders: Vec<TypeNode>,
    file: bool,
}

type Grouped = BTreeMap<String, Space>;

fn type_node(node: &OutlineNode) -> TypeNode {
    TypeNode {
        id: node.id.get(),
        name: node.name.to_string(),
        qualified_name: Some(node.qualified_name.to_string()),
        kind: node.kind.label(),
        members: node.members,
        language: Some(node.language.to_string()),
        member_scope: node.member_scope.clone(),
    }
}

fn layer_nodes(layers: &[Layer], mut groups: Vec<Grouped>) -> Vec<LayerNode> {
    let loose = groups.pop().unwrap_or_default();
    let named = layers.iter().map(|layer| layer.name.to_string());
    let mut nodes: Vec<LayerNode> = named
        .zip(groups)
        .map(|(name, grouped)| LayerNode {
            name,
            namespaces: namespaces(grouped),
        })
        .collect();
    if !loose.is_empty() {
        nodes.push(LayerNode {
            name: String::new(),
            namespaces: namespaces(loose),
        });
    }
    nodes
}

/// The language that most of the types have; the first one of those that have the most.
fn common_language(types: &[TypeNode]) -> Option<String> {
    let mut counts: Vec<(&str, usize)> = Vec::new();
    for language in types.iter().filter_map(|node| node.language.as_deref()) {
        match counts.iter_mut().find(|(known, _)| *known == language) {
            Some((_, count)) => *count += 1,
            None => counts.push((language, 1)),
        }
    }
    let most = counts.iter().map(|(_, count)| *count).max()?;
    counts
        .into_iter()
        .find(|(_, count)| *count == most)
        .map(|(language, _)| language.to_owned())
}

/// Leaves out of the types of a namespace what the reader can put together again: the language of
/// the namespace and a qualified name made of the namespace, a dot and the name (#651).
fn compact(namespace: &str, language: Option<&str>, types: &mut [TypeNode]) {
    for node in types {
        if node.language.as_deref() == language {
            node.language = None;
        }
        let derived = if namespace.is_empty() {
            node.name.clone()
        } else {
            format!("{namespace}{QUALIFIED_SEPARATOR}{}", node.name)
        };
        if node.qualified_name.as_deref() == Some(derived.as_str()) {
            node.qualified_name = None;
        }
    }
}

/// Leaves out of the module of a namespace its qualified name, which is the name of the namespace,
/// and the language of the namespace.
fn compact_module(namespace: &str, language: Option<&str>, module: &mut TypeNode) {
    if module.language.as_deref() == language {
        module.language = None;
    }
    if module.qualified_name.as_deref() == Some(namespace) {
        module.qualified_name = None;
    }
}

fn namespaces(grouped: Grouped) -> Vec<NamespaceNode> {
    grouped
        .into_iter()
        .map(|(name, mut space)| {
            space.types.sort_by(|a, b| a.name.cmp(&b.name));
            let language = common_language(&space.types).or_else(|| {
                space
                    .module
                    .as_ref()
                    .and_then(|module| module.language.clone())
            });
            compact(&name, language.as_deref(), &mut space.types);
            if let Some(module) = space.module.as_mut() {
                compact_module(&name, language.as_deref(), module);
            }
            NamespaceNode {
                name,
                types: space.types,
                language,
                module: space.module,
                holders: space.holders,
                file: space.file,
                description: None,
            }
        })
        .collect()
}

/// The names the tree gives to the modules of files that keep part of their path out of what is
/// inside them (ADR 0052, a Rust file in `src`): the start of the names inside the module, so the
/// code of the file and the inline modules in it (`tests`) hang under one row. A name that two
/// modules would share (`lib.rs` and `main.rs` of one crate) is not used.
fn display_names(nodes: &[OutlineNode], folders: &[LanguageId]) -> HashMap<SymbolId, String> {
    let scoped: Vec<(SymbolId, &String)> = nodes
        .iter()
        .filter(|node| is_namespace_module(node) && !in_package(node, folders))
        .filter_map(|node| node.member_scope.as_ref().map(|scope| (node.id, scope)))
        .collect();
    let mut uses: HashMap<&String, usize> = HashMap::new();
    for (_, scope) in &scoped {
        *uses.entry(scope).or_default() += 1;
    }
    scoped
        .into_iter()
        .filter(|(_, scope)| uses.get(scope) == Some(&1))
        .map(|(id, scope)| (id, scope.clone()))
        .collect()
}

/// What `build` needs to put a node into its layer and namespace.
struct Placing<'a> {
    layers: &'a [Layer],
    by_id: HashMap<SymbolId, &'a OutlineNode>,
    folders: &'a [LanguageId],
    shown_as: HashMap<SymbolId, String>,
    own: HashMap<SymbolId, u32>,
}

impl Placing<'_> {
    fn in_root(&self, node: &OutlineNode) -> bool {
        namespace_of(node, &self.by_id, self.folders).is_some_and(|name| name.is_empty())
    }

    fn layer_of(&self, node: &OutlineNode) -> usize {
        layer_index(self.layers, node, self.in_root(node))
    }

    /// The namespace a type is listed in: the short name of its file module, if it has one.
    fn namespace_of_type(&self, node: &OutlineNode) -> Option<String> {
        let namespace = namespace_of(node, &self.by_id, self.folders)?;
        let parent = node.parent?;
        let module = self.by_id.get(&parent)?;
        match self.shown_as.get(&parent) {
            Some(shown) if module.qualified_name.as_str() == namespace => Some(shown.clone()),
            _ => Some(namespace),
        }
    }

    fn add_types(&self, groups: &mut [Grouped], nodes: &[OutlineNode]) {
        for node in nodes.iter().filter(|node| node.kind.is_type()) {
            let namespace = self
                .namespace_of_type(node)
                .or_else(|| namespace_of(node, &self.by_id, self.folders));
            if let Some(namespace) = namespace
                && let Some(group) = groups.get_mut(self.layer_of(node))
            {
                let space = group.entry(namespace).or_default();
                space.file |= !in_package(node, self.folders) && in_file_module(node, &self.by_id);
                space.types.push(type_node(node));
            }
        }
    }

    fn add_modules(&self, groups: &mut [Grouped], nodes: &[OutlineNode]) {
        for node in nodes
            .iter()
            .filter(|node| is_namespace_module(node) && !in_package(node, self.folders))
        {
            if let Some(group) = groups.get_mut(self.layer_of(node)) {
                let name = self
                    .shown_as
                    .get(&node.id)
                    .cloned()
                    .unwrap_or_else(|| node.qualified_name.to_string());
                let mut shown = type_node(node);
                shown.members = self.own.get(&node.id).copied().unwrap_or_default();
                group.entry(name).or_default().module.get_or_insert(shown);
            }
        }
    }

    fn add_holders(&self, groups: &mut [Grouped], nodes: &[OutlineNode]) {
        for node in nodes
            .iter()
            .filter(|node| holds_members(node, &self.own, self.folders))
        {
            if let Some(group) = groups.get_mut(self.layer_of(node)) {
                let mut shown = type_node(node);
                shown.members = self.own.get(&node.id).copied().unwrap_or_default();
                let space = group.entry(holder_name(node, self.folders)).or_default();
                space.file |= node.kind == SymbolKind::Module && !in_package(node, self.folders);
                space.holders.push(shown);
            }
        }
    }
}

/// Sorts the top-level types into layers and namespaces. `folders` are the languages whose
/// namespaces are packages (ADR 0119).
pub(super) fn build(
    layers: &[Layer],
    nodes: &[OutlineNode],
    folders: &[LanguageId],
) -> Vec<LayerNode> {
    let placing = Placing {
        layers,
        by_id: nodes.iter().map(|n| (n.id, n)).collect(),
        folders,
        shown_as: display_names(nodes, folders),
        own: own_members(nodes),
    };
    let mut groups: Vec<Grouped> = vec![Grouped::new(); layers.len() + 1];
    placing.add_types(&mut groups, nodes);
    placing.add_modules(&mut groups, nodes);
    placing.add_holders(&mut groups, nodes);
    layer_nodes(layers, groups)
}

/// The names of the packages that hold code of a folder language.
fn package_names(nodes: &[OutlineNode], folders: &[LanguageId]) -> BTreeSet<String> {
    let by_id: HashMap<SymbolId, &OutlineNode> = nodes.iter().map(|n| (n.id, n)).collect();
    nodes
        .iter()
        .filter(|node| in_package(node, folders))
        .filter_map(|node| {
            if node.kind.is_type() {
                namespace_of(node, &by_id, folders)
            } else {
                Some(holder_name(node, folders))
            }
        })
        .filter(|name| !name.is_empty())
        .collect()
}

/// The descriptions of the packages, by the name the explorer shows for them: read from the
/// `package.devc.xml` in the folder of each package (the starting folder and the parts of the
/// name), for a folder project only (a Git project does not hold the file). A package whose
/// folder is not spelled like its name (ADR 0119 replaces some characters) has none. At most
/// `ABAPGIT_PACKAGE_FILES_MAX` files are read.
fn package_descriptions(
    project: &Project,
    packages: &BTreeSet<String>,
    starting_folder: &str,
) -> HashMap<String, String> {
    let ProjectSource::Folder(root) = &project.source else {
        return HashMap::new();
    };
    packages
        .iter()
        .take(ABAPGIT_PACKAGE_FILES_MAX)
        .filter_map(|package| {
            let folder = package_folder(starting_folder, package);
            let text = read_package_description(std::path::Path::new(root.as_str()), &folder)?;
            Some((package.clone(), text))
        })
        .collect()
}

/// Puts the description on the namespaces that are packages with one. The unnamed root package
/// gets none: its row is named by the tree.
fn describe(layers: &mut [LayerNode], descriptions: &HashMap<String, String>) {
    for space in layers
        .iter_mut()
        .flat_map(|layer| layer.namespaces.iter_mut())
        .filter(|space| !space.name.is_empty())
    {
        space.description = descriptions.get(&space.name).cloned();
    }
}

/// The tree of layers, namespaces and types of the newest snapshot.
pub struct ExplorerOutline {
    pub(super) ports: Arc<ExplorerPorts>,
}

impl Command for ExplorerOutline {
    type Input = OutlineInput;
    type Output = Outline;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(EXPLORER_OUTLINE),
        title_key: OUTLINE_TITLE,
        description_key: OUTLINE_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<Outline, CodedError> {
        access::require(request.principal, Permission::Read)?;
        let ports = &self.ports;
        let (project, snapshot) = ports.project_and_newest(request.input.project)?;
        let Some(snapshot) = snapshot else {
            return Ok(Outline {
                snapshot: None,
                layers: Vec::new(),
                thresholds: Thresholds::from(&ports.thresholds),
            });
        };
        let nodes = ports.outline.outline(snapshot.id)?;
        let folders = &ports.folder_languages;
        let packages = package_names(&nodes, folders);
        let descriptions = if packages.is_empty() {
            HashMap::new()
        } else {
            package_descriptions(&project, &packages, &starting_folder(&project))
        };
        let mut layers = build(&project.layers, &nodes, folders);
        describe(&mut layers, &descriptions);
        Ok(Outline {
            snapshot: Some(snapshot.id.get()),
            layers,
            thresholds: Thresholds::from(&ports.thresholds),
        })
    }
}
