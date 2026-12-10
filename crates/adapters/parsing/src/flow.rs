//! The statements of a callable and what kind each one is (ADR 0158).
//!
//! `flow.scm` of a language pack tags the nodes of the syntax tree: which node is a body, a
//! statement, a branch with its condition and ways, a loop, a `switch`, a `try`, an exit. This
//! module reads those tags into the tree of [`FlowItem`] that the domain turns into a graph. Like
//! the highlighter it needs only the grammar and its own query, never the symbol queries of the
//! pack, so asking for a diagram does not pay the load time that ADR 0063 budgets.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use codeskimr_application::ports::FlowReader;
use codeskimr_domain::{FlowCase, FlowItem, LanguageId, LineRange};
use tree_sitter::{Language, Node, Parser, Query, QueryCursor, StreamingIterator};

use crate::consts::{
    FLOW_ALONE_CAPTURE, FLOW_BODY_CAPTURE, FLOW_BRANCH_CAPTURE, FLOW_BREAK_CAPTURE,
    FLOW_CONDITION_CAPTURE, FLOW_CONTINUE_CAPTURE, FLOW_DEFAULT_CAPTURE, FLOW_FINALLY_CAPTURE,
    FLOW_HANDLER_CAPTURE, FLOW_LOOP_BODY_CAPTURE, FLOW_LOOP_CAPTURE, FLOW_MAX_DEPTH,
    FLOW_OTHERWISE_CAPTURE, FLOW_QUERY_FILE, FLOW_RETURN_CAPTURE, FLOW_SCOPE_BODY_CAPTURE,
    FLOW_SCOPE_CAPTURE, FLOW_SECTION_CAPTURE, FLOW_STATEMENT_CAPTURE, FLOW_SWITCH_CAPTURE,
    FLOW_THEN_CAPTURE, FLOW_THROW_CAPTURE, FLOW_TRANSPARENT_CAPTURE, FLOW_TRY_BODY_CAPTURE,
    FLOW_TRY_CAPTURE, FLOW_VALUE_CAPTURE,
};
use crate::grammar;
use crate::manifest::PackManifest;
use crate::packs::pack_dirs;

/// What a capture of `flow.scm` stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Role {
    Body,
    Statement,
    Transparent,
    Branch,
    Condition,
    Then,
    Otherwise,
    Loop,
    LoopBody,
    Switch,
    Value,
    Section,
    DefaultSection,
    Try,
    TryBody,
    Handler,
    Finally,
    Return,
    Throw,
    Break,
    Continue,
    Scope,
    ScopeBody,
    Alone,
}

impl Role {
    fn parse(name: &str) -> Option<Self> {
        Some(match name {
            FLOW_BODY_CAPTURE => Self::Body,
            FLOW_STATEMENT_CAPTURE => Self::Statement,
            FLOW_TRANSPARENT_CAPTURE => Self::Transparent,
            FLOW_BRANCH_CAPTURE => Self::Branch,
            FLOW_CONDITION_CAPTURE => Self::Condition,
            FLOW_THEN_CAPTURE => Self::Then,
            FLOW_OTHERWISE_CAPTURE => Self::Otherwise,
            FLOW_LOOP_CAPTURE => Self::Loop,
            FLOW_LOOP_BODY_CAPTURE => Self::LoopBody,
            FLOW_SWITCH_CAPTURE => Self::Switch,
            FLOW_VALUE_CAPTURE => Self::Value,
            FLOW_SECTION_CAPTURE => Self::Section,
            FLOW_DEFAULT_CAPTURE => Self::DefaultSection,
            FLOW_TRY_CAPTURE => Self::Try,
            FLOW_TRY_BODY_CAPTURE => Self::TryBody,
            FLOW_HANDLER_CAPTURE => Self::Handler,
            FLOW_FINALLY_CAPTURE => Self::Finally,
            FLOW_RETURN_CAPTURE => Self::Return,
            FLOW_THROW_CAPTURE => Self::Throw,
            FLOW_BREAK_CAPTURE => Self::Break,
            FLOW_CONTINUE_CAPTURE => Self::Continue,
            FLOW_ALONE_CAPTURE => Self::Alone,
            FLOW_SCOPE_CAPTURE => Self::Scope,
            FLOW_SCOPE_BODY_CAPTURE => Self::ScopeBody,
            _ => return None,
        })
    }

    /// Whether a node with this role is a statement of its own kind, with the parts of the same
    /// match belonging to it.
    const fn is_construct(self) -> bool {
        matches!(
            self,
            Self::Branch
                | Self::Loop
                | Self::Switch
                | Self::Try
                | Self::Return
                | Self::Throw
                | Self::Break
                | Self::Continue
                | Self::Scope
                | Self::Alone
        )
    }
}

/// The grammar and the compiled `flow.scm` of one language.
struct FlowQuery {
    language: Language,
    query: Query,
    roles: Vec<Role>,
}

impl FlowQuery {
    fn load(grammar_name: &str, dir: &Path) -> Option<Self> {
        let language = grammar::builtin(grammar_name)?;
        let source = fs::read_to_string(dir.join(FLOW_QUERY_FILE)).ok()?;
        let query = Query::new(&language, &source).ok()?;
        let roles = query
            .capture_names()
            .iter()
            .map(|name| Role::parse(name))
            .collect::<Option<Vec<_>>>()?;
        Some(Self {
            language,
            query,
            roles,
        })
    }

    /// The statements of the body that lies inside `lines` of `text`.
    fn read(&self, text: &str, lines: &RangeInclusive<u32>) -> Option<Vec<FlowItem>> {
        let mut parser = Parser::new();
        parser.set_language(&self.language).ok()?;
        let tree = parser.parse(text, None)?;
        let found = self.collect(tree.root_node(), text);
        let body = found.body_within(lines)?;
        Some(Walk { found: &found }.items(body, 0))
    }

    /// Runs the query once and sorts what it captured.
    fn collect<'t>(&self, root: Node<'t>, text: &str) -> Found<'t> {
        let mut found = Found::default();
        let mut cursor = QueryCursor::new();
        let mut matches = cursor.matches(&self.query, root, text.as_bytes());
        while let Some(matched) = matches.next() {
            let tagged: Vec<(Role, Node<'t>)> = matched
                .captures()
                .iter()
                .filter_map(|capture| {
                    let role = *self.roles.get(usize::try_from(capture.index).ok()?)?;
                    Some((role, capture.node))
                })
                .collect();
            found.take(&tagged);
        }
        found
    }
}

/// A statement of a kind of its own and the nodes that the same match tagged as its parts.
struct Construct<'t> {
    head: Role,
    parts: HashMap<Role, Vec<Node<'t>>>,
}

/// What one run of the query found in a file.
#[derive(Default)]
struct Found<'t> {
    bodies: Vec<Node<'t>>,
    statements: HashSet<usize>,
    transparent: HashSet<usize>,
    defaults: HashSet<usize>,
    /// The constructs by the id of their node.
    constructs: HashMap<usize, Construct<'t>>,
}

impl<'t> Found<'t> {
    /// Files the captures of one match.
    fn take(&mut self, tagged: &[(Role, Node<'t>)]) {
        for &(role, node) in tagged {
            match role {
                Role::Body => self.bodies.push(node),
                Role::Statement => drop(self.statements.insert(node.id())),
                Role::Transparent => drop(self.transparent.insert(node.id())),
                Role::DefaultSection => drop(self.defaults.insert(node.id())),
                _ => {}
            }
        }
        let Some(&(head, node)) = tagged.iter().find(|(role, _)| role.is_construct()) else {
            return;
        };
        let construct = self
            .constructs
            .entry(node.id())
            .or_insert_with(|| Construct {
                head,
                parts: HashMap::new(),
            });
        for &(role, part) in tagged {
            let nodes = construct.parts.entry(role).or_default();
            if !role.is_construct() && !nodes.iter().any(|known| known.id() == part.id()) {
                nodes.push(part);
            }
        }
    }

    /// The outermost body that lies inside `lines`.
    fn body_within(&self, lines: &RangeInclusive<u32>) -> Option<Node<'t>> {
        self.bodies
            .iter()
            .filter(|body| {
                let range = lines_of(**body);
                range.first >= *lines.start() && range.last <= *lines.end()
            })
            .min_by_key(|body| body.start_byte())
            .copied()
    }
}

/// The lines of a node; a node that ends at the start of a line does not own that line.
fn lines_of(node: Node<'_>) -> LineRange {
    let first = node.start_position().row;
    let end = node.end_position();
    let last = if end.column == 0 && end.row > first {
        end.row - 1
    } else {
        end.row
    };
    LineRange::new(row(first), row(last))
}

fn row(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

/// Reads statements into [`FlowItem`]s.
struct Walk<'a, 't> {
    found: &'a Found<'t>,
}

impl<'t> Walk<'_, 't> {
    /// The items a statement stands for: its own construct, the items inside it if it only holds
    /// statements, or one step.
    fn items(&self, node: Node<'t>, depth: usize) -> Vec<FlowItem> {
        if depth > FLOW_MAX_DEPTH {
            return vec![FlowItem::Step(lines_of(node))];
        }
        if let Some(construct) = self.found.constructs.get(&node.id()) {
            return vec![self.construct(node, construct, depth)];
        }
        if self.found.transparent.contains(&node.id()) {
            return self.statements_in(node, depth);
        }
        vec![FlowItem::Step(lines_of(node))]
    }

    /// The items of the statements directly inside `node`.
    fn statements_in(&self, node: Node<'t>, depth: usize) -> Vec<FlowItem> {
        let mut cursor = node.walk();
        node.named_children(&mut cursor)
            .filter(|child| self.found.statements.contains(&child.id()))
            .flat_map(|child| self.items(child, depth + 1))
            .collect()
    }

    fn construct(&self, node: Node<'t>, construct: &Construct<'t>, depth: usize) -> FlowItem {
        match construct.head {
            Role::Branch => FlowItem::Branch {
                condition: first_lines(construct, Role::Condition).unwrap_or(lines_of(node)),
                span: lines_of(node),
                then: self.part(construct, Role::Then, depth),
                otherwise: self.part(construct, Role::Otherwise, depth),
            },
            Role::Loop => FlowItem::Loop {
                head: loop_head(node, construct),
                span: lines_of(node),
                body: self.part(construct, Role::LoopBody, depth),
            },
            Role::Switch => self.switching(node, construct, depth),
            Role::Try => FlowItem::Try {
                span: lines_of(node),
                body: self.part(construct, Role::TryBody, depth),
                handlers: nodes(construct, Role::Handler)
                    .map(|handler| self.items(handler, depth + 1))
                    .collect(),
                finally: self.part(construct, Role::Finally, depth),
            },
            Role::Scope => FlowItem::Scope {
                head: scope_head(node, construct),
                span: lines_of(node),
                body: self.part(construct, Role::ScopeBody, depth),
            },
            Role::Alone => FlowItem::Alone(lines_of(node)),
            Role::Return => FlowItem::Return(lines_of(node)),
            Role::Throw => FlowItem::Throw(lines_of(node)),
            Role::Break => FlowItem::Break,
            Role::Continue => FlowItem::Continue,
            _ => FlowItem::Step(lines_of(node)),
        }
    }

    /// The items of every node that `construct` has in `role`.
    fn part(&self, construct: &Construct<'t>, role: Role, depth: usize) -> Vec<FlowItem> {
        nodes(construct, role)
            .flat_map(|node| self.items(node, depth + 1))
            .collect()
    }

    fn switching(&self, node: Node<'t>, construct: &Construct<'t>, depth: usize) -> FlowItem {
        let sections: Vec<Node<'t>> = nodes(construct, Role::Section).collect();
        FlowItem::Switch {
            head: first_lines(construct, Role::Value).unwrap_or(lines_of(node)),
            span: lines_of(node),
            has_default: sections
                .iter()
                .any(|section| self.found.defaults.contains(&section.id())),
            cases: sections
                .iter()
                .map(|section| FlowCase {
                    items: self.statements_in(*section, depth + 1),
                })
                .collect(),
        }
    }
}

/// The nodes a construct has in `role`, in the order of the text.
fn nodes<'a, 't>(
    construct: &'a Construct<'t>,
    role: Role,
) -> impl Iterator<Item = Node<'t>> + use<'a, 't> {
    construct.parts.get(&role).into_iter().flatten().copied()
}

/// The lines of the first node a construct has in `role`.
fn first_lines(construct: &Construct<'_>, role: Role) -> Option<LineRange> {
    nodes(construct, role).next().map(lines_of)
}

/// The head of a scope statement: everything from its first line to the end of what stands in
/// front of the body.
fn scope_head(node: Node<'_>, construct: &Construct<'_>) -> LineRange {
    let first = lines_of(node).first;
    let before_body = nodes(construct, Role::ScopeBody)
        .next()
        .and_then(|body| body.prev_sibling())
        .map_or(first, |sibling| lines_of(sibling).last);
    LineRange::new(first, before_body.max(first))
}

/// The head of a loop: its condition if the pack tags one, otherwise everything from the first
/// line to the end of what stands in front of the body.
fn loop_head(node: Node<'_>, construct: &Construct<'_>) -> LineRange {
    if let Some(condition) = first_lines(construct, Role::Condition) {
        return condition;
    }
    let first = lines_of(node).first;
    let before_body = nodes(construct, Role::LoopBody)
        .next()
        .and_then(|body| body.prev_sibling())
        .map_or(first, |sibling| lines_of(sibling).last);
    LineRange::new(first, before_body)
}

/// One installed language: what the reader needs to find and prepare its query.
struct Installed {
    grammar: String,
    dir: PathBuf,
    query: OnceLock<Option<FlowQuery>>,
}

/// Reads the flow of callables with the `flow.scm` of the packs below one folder.
pub struct TreeSitterFlowReader {
    languages: HashMap<String, Installed>,
}

impl TreeSitterFlowReader {
    /// Reads the manifest of every pack below `root`. A pack whose manifest cannot be read, or
    /// that has no `flow.scm`, is left out: its callables get no diagram.
    #[must_use]
    pub fn new(root: &Path) -> Self {
        let manifests = pack_dirs(root)
            .unwrap_or_default()
            .into_iter()
            .filter(|dir| dir.join(FLOW_QUERY_FILE).is_file())
            .filter_map(|dir| {
                PackManifest::read(&dir)
                    .ok()
                    .map(|manifest| (dir, manifest))
            });
        let mut reader = Self {
            languages: HashMap::new(),
        };
        for (dir, manifest) in manifests {
            reader.languages.insert(
                manifest.id,
                Installed {
                    grammar: manifest.grammar,
                    dir,
                    query: OnceLock::new(),
                },
            );
        }
        reader
    }

    fn query_of(&self, language: &LanguageId) -> Option<&FlowQuery> {
        let installed = self.languages.get(language.as_str())?;
        installed
            .query
            .get_or_init(|| FlowQuery::load(&installed.grammar, &installed.dir))
            .as_ref()
    }
}

impl FlowReader for TreeSitterFlowReader {
    fn read(
        &self,
        language: &LanguageId,
        text: &str,
        lines: RangeInclusive<u32>,
    ) -> Option<Vec<FlowItem>> {
        self.query_of(language)?.read(text, &lines)
    }
}
