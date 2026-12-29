//! Extraction of symbols from a syntax tree with the declaration query of a language pack.

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::path::Path;

use codeskimr_application::ids::IdSequence;
use codeskimr_domain::{
    CallForm, FileId, GENERATED_FIELD_SIGNATURE, QualifiedName, RelativePath, Span, Symbol,
    SymbolId, SymbolKind, SymbolName, SymbolOrigin, Visibility,
};
use tree_sitter::{Node, QueryCapture, QueryCursor, StreamingIterator};

use crate::captures::Capture;
use crate::consts::{
    BODY_FIELD, CALLABLE_KINDS, COMMENT_KIND, HEADER_SEPARATOR, IDENTIFIER_JOINER, LIFETIME_MARK,
    LIFT_MIN_FRAMES, LINE_SEPARATOR, MUT_WORD, NO_EXTENSION, PATH_SEPARATOR, RESULT_KINDS,
    RESULT_MARKS, SIGNATURE_CUT, TYPE_ARGUMENTS_CLOSE, TYPE_ARGUMENTS_OPEN, VALUE_FIELD,
    WORD_SEPARATOR,
};
use crate::error::ParsingError;
use crate::fast_hash::FastSet;
use crate::location::{name_text, span_between, span_of, text_of};
use crate::manifest::{DocBlock, DocSummary};
use crate::markup::{named_elements, page_class};
use crate::modules::ModuleResolver;
use crate::pack::LanguagePack;
use crate::package::in_package;
use crate::test_code::decoration_text;
use codeskimr_application::ports::WorkspaceCrate;

/// What the extraction needs to know about the file.
pub struct SymbolContext<'a> {
    /// Language pack of the file.
    pub pack: &'a LanguagePack,
    /// The text of the file as the grammar parses it (ADR 0094, ADR 0137: blanked in places).
    pub source: &'a str,
    /// The decoded text of the file as it is on disk. It has the same byte offsets as `source`;
    /// signatures, doc comments and text of literals are cut from it, so a blanked annotation
    /// stays in what is stored.
    pub original: &'a str,
    /// Id of the file.
    pub file: FileId,
    /// Path of the file inside the project.
    pub path: &'a RelativePath,
    /// Source of ids.
    pub ids: &'a IdSequence,
    /// Most characters a signature keeps; a longer one is cut and ends with a mark.
    pub signature_limit: usize,
    /// The package of the file, if the pack names symbols after folders and the file is in a
    /// package (ADR 0119): every name inside the file starts with it.
    pub package: Option<&'a str>,
    /// The package of the file whose name starts the names inside it, if the pack names symbols
    /// after packages and the file is in one (ADR 0287).
    pub named_by: Option<&'a WorkspaceCrate>,
    /// The package the check names the file after (the project folder as starting folder, no
    /// workspace packages). The names of the check are made beside the others when they differ.
    pub check_package: Option<&'a str>,
    /// The project folder, where the files that imports name are looked up (ADR 0146).
    pub root: &'a Path,
    /// Finds the file that the module of an import names.
    pub modules: &'a ModuleResolver,
}

/// The symbols of a file and where they sit, so occurrences can be assigned to a symbol.
pub struct SymbolTable {
    /// Symbols in source order; the first one is the module of the file.
    pub symbols: Vec<Symbol>,
    ranges: Vec<Range<usize>>,
    /// Byte offset of the name of every symbol, parallel to `symbols`.
    name_starts: Vec<usize>,
    parents: Vec<Option<usize>>,
    with_body: HashSet<SymbolId>,
    /// Blocks without a symbol whose members belong to a type: byte range and index of the owner.
    containers: Vec<(Range<usize>, usize)>,
    /// The qualified names that the convention check gives the symbols, parallel to `symbols`;
    /// empty if they are the names of `symbols`.
    pub check_names: Vec<QualifiedName>,
}

impl SymbolTable {
    /// Whether the declaration has a body (the grammar's `body` field); abstract and interface
    /// members have none and are not measured.
    #[must_use]
    pub fn has_body(&self, symbol: SymbolId) -> bool {
        self.with_body.contains(&symbol)
    }

    /// The innermost symbol that contains the byte offset; the module if no other does.
    ///
    /// Symbols are sorted by start, so the last one that starts at or before the offset is the
    /// candidate; its enclosing chain is as deep as the nesting, not as long as the file.
    ///
    /// A block without a symbol (a Rust `impl`) stands for the type it belongs to: an offset in
    /// its head, outside any member, is assigned to that type.
    #[must_use]
    pub fn innermost(&self, offset: usize) -> Option<&Symbol> {
        let found = self.enclosing(offset);
        let found_start = found
            .and_then(|index| self.ranges.get(index))
            .map_or(0, |range| range.start);
        let owner = self
            .containers
            .iter()
            .filter(|(range, _)| range.contains(&offset) && range.start > found_start)
            .min_by_key(|(range, _)| range.len())
            .map(|(_, owner)| *owner);
        owner
            .or(found)
            .and_then(|index| self.symbols.get(index))
            .or(self.symbols.first())
    }

    /// Index of the innermost symbol whose own range contains the offset.
    fn enclosing(&self, offset: usize) -> Option<usize> {
        let started = self.ranges.partition_point(|range| range.start <= offset);
        let mut index = started.checked_sub(1);
        while let Some(current) = index {
            if self
                .ranges
                .get(current)
                .is_some_and(|range| range.contains(&offset))
            {
                return Some(current);
            }
            index = self.parents.get(current).copied().flatten();
        }
        None
    }

    /// Every symbol with the byte range of its declaration, in source order.
    pub fn spans(&self) -> impl Iterator<Item = (&Symbol, &Range<usize>)> {
        self.symbols.iter().zip(&self.ranges)
    }

    /// Whether the name at byte offset `at` is the name of a function, method or constructor
    /// symbol: a local function such as `const inner = () => ...` is a symbol, so its uses are
    /// references, unlike those of a local variable or a parameter, which have no symbol.
    #[must_use]
    pub fn declares_callable(&self, at: usize) -> bool {
        self.symbols
            .iter()
            .zip(&self.name_starts)
            .any(|(symbol, start)| *start == at && CALLABLE_KINDS.contains(&symbol.kind))
    }

    /// The callable symbols (functions, methods, constructors) with the byte range of their
    /// declaration.
    pub fn callables(&self) -> impl Iterator<Item = (&Symbol, &Range<usize>)> {
        self.symbols
            .iter()
            .zip(&self.ranges)
            .filter(|(symbol, _)| CALLABLE_KINDS.contains(&symbol.kind))
    }
}

/// The result type of a method that is declared in one place and implemented in another, as the
/// pack gives it (`@owner`, `@name`, `@return_type` without `@symbol`, ADR 0206).
struct DeclaredResult<'t> {
    /// The name of the type the method belongs to.
    owner: Node<'t>,
    /// The name of the method.
    name: Node<'t>,
    /// The node that names the result type.
    result: Node<'t>,
}

struct Declaration<'t> {
    node: Node<'t>,
    kind: SymbolKind,
    name: Node<'t>,
    modifiers: Vec<Node<'t>>,
    is_static: bool,
    docs: Vec<Node<'t>>,
    signature: Option<Node<'t>>,
    /// The node that names the result type of a callable (`@return_type`, ADR 0231).
    return_type: Option<Node<'t>>,
    scope_end: Option<Node<'t>>,
    /// A block without a symbol whose members belong to the type `name` (`@container`).
    container: bool,
    /// The type the declaration belongs to although it is written outside it (`@owner`).
    owner: Option<Node<'t>>,
    /// The declaration is written inside a symbol but belongs to the parent of that symbol
    /// (`@lift`).
    lift: bool,
    /// Whether the declaration opens or closes a group (`@group.open`, `@group.close`).
    group: Group,
    /// Qualified name of the group the declaration is written in, with the names of the groups
    /// around that (ADR 0129).
    group_name: Option<String>,
}

/// The part a declaration plays in a group of declarations, such as an ABAP structure.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Group {
    #[default]
    None,
    Open,
    Close,
}

#[derive(Default)]
struct Parts<'t> {
    declaration: Option<(Node<'t>, SymbolKind)>,
    name: Option<Node<'t>>,
    modifiers: Vec<Node<'t>>,
    is_static: bool,
    docs: Vec<Node<'t>>,
    signature: Option<Node<'t>>,
    return_type: Option<Node<'t>>,
    scope_end: Option<Node<'t>>,
    container: Option<Node<'t>>,
    owner: Option<Node<'t>>,
    lift: bool,
    group: Group,
}

impl<'t> Parts<'t> {
    fn add(&mut self, capture: Capture, node: Node<'t>) {
        match capture {
            Capture::Symbol(kind) => self.declaration = Some((node, kind)),
            Capture::Name => self.name = Some(node),
            Capture::Visibility | Capture::Modifier => self.modifiers.push(node),
            Capture::Static => self.is_static = true,
            Capture::Doc => self.docs.push(node),
            Capture::Signature => self.signature = Some(node),
            Capture::ReturnType => self.return_type = Some(node),
            Capture::ScopeEnd => self.scope_end = Some(node),
            Capture::Container => self.container = Some(node),
            Capture::Owner => self.owner = Some(node),
            Capture::Lift => self.lift = true,
            Capture::GroupOpen => self.group = Group::Open,
            Capture::GroupClose => self.group = Group::Close,
            Capture::Reference(_)
            | Capture::Receiver(_)
            | Capture::Local
            | Capture::Field
            | Capture::DeclaredType
            | Capture::DeclaredElement
            | Capture::ElementOf
            | Capture::DeclaredCall
            | Capture::TypeParam
            | Capture::TypeBound
            | Capture::Scope
            | Capture::FileBound
            | Capture::NotReference
            | Capture::Implied
            | Capture::LastName
            | Capture::Attribute
            | Capture::Module
            | Capture::Binding
            | Capture::OfModule
            | Capture::Arguments
            | Capture::Spread
            | Capture::Helper => {}
        }
    }

    /// The result type that a method of `owner` declares away from its implementation (ADR 0206):
    /// a match with `@owner`, `@name` and `@return_type` and no `@symbol`.
    fn declared_result(&self) -> Option<DeclaredResult<'t>> {
        let free = self.declaration.is_none() && self.container.is_none();
        match (free, self.owner, self.name, self.return_type) {
            (true, Some(owner), Some(name), Some(result)) => Some(DeclaredResult {
                owner,
                name,
                result,
            }),
            _ => None,
        }
    }

    fn finish(self) -> Option<Declaration<'t>> {
        let container = self.declaration.is_none() && self.container.is_some();
        let (node, kind) = self
            .declaration
            .or_else(|| self.container.map(|node| (node, SymbolKind::Namespace)))?;
        Some(Declaration {
            container,
            owner: self.owner,
            lift: self.lift,
            group: self.group,
            group_name: None,
            node,
            kind,
            name: self.name?,
            modifiers: self.modifiers,
            is_static: self.is_static,
            docs: self.docs,
            signature: self.signature,
            return_type: self.return_type,
            scope_end: self.scope_end,
        })
    }
}

fn collect<'t>(
    ctx: &SymbolContext<'_>,
    root: Node<'t>,
) -> (Vec<Declaration<'t>>, Vec<DeclaredResult<'t>>) {
    let vocabulary = &ctx.pack.queries.symbols;
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(&vocabulary.query, root, ctx.source.as_bytes());
    let mut found = Vec::new();
    let mut results = Vec::new();
    while let Some(found_match) = matches.next() {
        let mut parts = Parts::default();
        for QueryCapture { node, index } in found_match.captures() {
            if let Some(capture) = vocabulary.role(*index) {
                parts.add(capture, *node);
            }
        }
        results.extend(parts.declared_result());
        found.extend(parts.finish());
    }
    found.sort_by_key(|d| (d.node.start_byte(), Reverse(d.node.end_byte()), d.node.id()));
    // Several matches may describe the same declaration, for example one per subset of a
    // repeated capture; they are merged into the first one.
    found.dedup_by(|later, first| {
        let same = (later.node.id(), later.kind, later.container)
            == (first.node.id(), first.kind, first.container);
        if same {
            first.absorb(later);
        }
        same
    });
    leave_out_inner_declarations(ctx, &mut found);
    keep_first_of_names(ctx, &mut found);
    end_stretched_scopes(&mut found);
    name_groups(ctx, &mut found);
    if let Some(skipped) = &ctx.pack.doc_before_declaration {
        for declaration in &mut found {
            declaration.docs = comments_before(ctx.pack, declaration.node, skipped);
        }
    }
    (found, results)
}

/// Whether the declaration at `from` lies inside `node` after a named child with one of the texts
/// that the rule of the node kind names (`:global(.a)`, not the `.b` of `.b:global(.a)`); a rule
/// without texts holds for the whole node.
fn is_outside(
    rules: &HashMap<String, Vec<String>>,
    node: Node<'_>,
    from: usize,
    source: &str,
) -> bool {
    let Some(texts) = rules.get(node.kind()) else {
        return false;
    };
    texts.is_empty()
        || (0..u32::try_from(node.named_child_count()).unwrap_or_default())
            .filter_map(|i| node.named_child(i))
            .any(|child| {
                child.end_byte() <= from && texts.iter().any(|t| t == &source[child.byte_range()])
            })
}

/// Drops the declarations inside a node kind that the pack lists in `symbols_not_inside`.
fn leave_out_inner_declarations(ctx: &SymbolContext<'_>, found: &mut Vec<Declaration<'_>>) {
    let outside = &ctx.pack.kind_rules.no_symbols_inside;
    if outside.is_empty() {
        return;
    }
    found.retain(|declaration| {
        let mut up = declaration.node.parent();
        while let Some(node) = up {
            if is_outside(outside, node, declaration.node.start_byte(), ctx.source) {
                return false;
            }
            up = node.parent();
        }
        true
    });
}

/// Drops the later declarations of a name whose kind the pack lists in `unique_kinds`: one symbol
/// for the name, at its first place (the class `.ask` that a style sheet writes in many rules).
fn keep_first_of_names(ctx: &SymbolContext<'_>, found: &mut Vec<Declaration<'_>>) {
    let unique = &ctx.pack.kind_rules.unique;
    if unique.is_empty() {
        return;
    }
    let mut seen = HashSet::new();
    found.retain(|declaration| {
        let name = &ctx.source[declaration.name.byte_range()];
        !unique.contains(&declaration.kind) || seen.insert((declaration.kind, name))
    });
}

/// A group that a declaration opened and nothing has closed yet.
struct OpenGroup {
    name: String,
    kind: SymbolKind,
    /// Where the block that holds the opening declaration (the class, the section) ends.
    end: usize,
}

impl OpenGroup {
    /// Whether a declaration at `offset` lies behind the block of the opening declaration.
    const fn ends_before(&self, offset: usize) -> bool {
        self.end <= offset
    }
}

/// The end of the block around the statement that holds `node`: the part of the file in which a
/// group opened by `node` can still be open.
fn enclosing_end(node: Node<'_>) -> usize {
    node.parent()
        .and_then(|statement| statement.parent())
        .map_or(usize::MAX, |block| block.end_byte())
}

/// Names the members of groups (ADR 0129): in source order, a declaration that opens a group is
/// named after the groups around it and starts one; the declarations until the closing one carry
/// the group's name in front of theirs (`c_style-width`), and the declaration that closes the group
/// is no symbol. A group ends early where a declaration of another kind follows or the block that holds
/// the opening declaration ends, so a missing closing declaration (a syntax error) cannot name the
/// rest of the file.
fn name_groups(ctx: &SymbolContext<'_>, found: &mut Vec<Declaration<'_>>) {
    let Some(separator) = ctx.pack.group_separator.as_deref() else {
        return;
    };
    let mut open: Vec<OpenGroup> = Vec::new();
    found.retain_mut(|declaration| {
        let start = declaration.node.start_byte();
        if open
            .last()
            .is_some_and(|group| group.kind != declaration.kind || group.ends_before(start))
        {
            open.clear();
        }
        if declaration.group == Group::Close {
            open.pop();
            return false;
        }
        declaration.group_name = open.last().map(|group| group.name.clone());
        if declaration.group == Group::Open {
            let own = ctx.pack.fold_name(name_text(declaration.name, ctx.source));
            let full = declaration.group_name.as_deref().map_or_else(
                || own.to_string(),
                |outer| [outer, separator, own.as_ref()].concat(),
            );
            open.push(OpenGroup {
                name: full,
                kind: declaration.kind,
                end: enclosing_end(declaration.node),
            });
        }
        true
    });
}

/// A declaration whose scope was stretched (`@scope_end`, a namespace without braces that holds the
/// rest of the file) ends where the next one of the same kind under the same parent begins, so
/// `namespace A; ... namespace B; ...` gives two siblings and not a namespace inside a namespace.
fn end_stretched_scopes(found: &mut [Declaration<'_>]) {
    let mut open: HashMap<(usize, SymbolKind), usize> = HashMap::new();
    for index in 0..found.len() {
        let Some(declaration) = found.get(index) else {
            continue;
        };
        let (Some(_), Some(parent)) = (declaration.scope_end, declaration.node.parent()) else {
            continue;
        };
        let key = (parent.id(), declaration.kind);
        let before = declaration.node.prev_sibling();
        if let Some(earlier) = open.insert(key, index).and_then(|at| found.get_mut(at)) {
            earlier.scope_end = before;
        }
    }
}

/// The run of comments directly before `node`, in source order; nodes of the `skipped` kinds
/// (attributes) between the comments and the declaration do not break the run. A declaration that
/// is the only one inside a wrapper node (`doc_wrappers`) and has no comments of its own takes the
/// comments before the wrapper.
fn comments_before<'t>(
    pack: &LanguagePack,
    node: Node<'t>,
    skipped: &FastSet<String>,
) -> Vec<Node<'t>> {
    let own = comment_run(pack, node, skipped);
    if !own.is_empty() {
        return own;
    }
    match node.parent() {
        Some(wrapper)
            if pack.doc_wrappers.contains(wrapper.kind()) && wrapper.named_child_count() == 1 =>
        {
            comment_run(pack, wrapper, skipped)
        }
        _ => own,
    }
}

fn comment_run<'t>(
    pack: &LanguagePack,
    node: Node<'t>,
    skipped: &FastSet<String>,
) -> Vec<Node<'t>> {
    let mut comments = Vec::new();
    let mut previous = node.prev_sibling();
    while let Some(sibling) = previous {
        let kind = sibling.kind();
        if pack.comment_nodes.contains(kind) {
            if trails_a_node(pack, sibling) {
                break;
            }
            comments.push(sibling);
        } else if !skipped.contains(kind) {
            break;
        }
        previous = sibling.prev_sibling();
    }
    comments.reverse();
    comments
}

/// Whether a comment stands on the line where the node before it ends (`Name string // the name`):
/// it belongs to that node, not to the declaration after it.
fn trails_a_node(pack: &LanguagePack, comment: Node<'_>) -> bool {
    comment.prev_sibling().is_some_and(|before| {
        !pack.comment_nodes.contains(before.kind())
            && before.end_position().row == comment.start_position().row
    })
}

impl<'t> Declaration<'t> {
    /// Adds the repeated captures of another match of the same declaration.
    fn absorb(&mut self, other: &mut Declaration<'t>) {
        // A declaration with several names (`METHOD zif_a~name` in ABAP) is named after the last
        // one, which a pattern of its own captures (ADR 0113).
        if other.name.start_byte() > self.name.start_byte() {
            self.name = other.name;
        }
        self.is_static |= other.is_static;
        self.scope_end = self.scope_end.or(other.scope_end);
        self.owner = self.owner.or(other.owner);
        self.lift |= other.lift;
        self.signature = self.signature.or(other.signature);
        self.return_type = self.return_type.or(other.return_type);
        merge_nodes(&mut self.modifiers, &mut other.modifiers);
        merge_nodes(&mut self.docs, &mut other.docs);
    }
}

/// Appends the nodes of `more` that `nodes` lacks and restores source order.
fn merge_nodes<'t>(nodes: &mut Vec<Node<'t>>, more: &mut Vec<Node<'t>>) {
    nodes.append(more);
    nodes.sort_by_key(Node::id);
    nodes.dedup_by_key(|node| node.id());
    nodes.sort_by_key(Node::start_byte);
}

struct Frame {
    /// The name of the symbol or, for a block without a symbol, of the type it belongs to.
    name: String,
    kind: SymbolKind,
    is_test: bool,
    end: usize,
    index: usize,
    id: SymbolId,
    qualified: String,
    /// The same prefix in the names of the check.
    check_qualified: String,
}

/// Everything a new symbol needs except its place in the hierarchy.
struct NewSymbol {
    kind: SymbolKind,
    name: String,
    span: Span,
    range: Range<usize>,
    /// Byte offset of the name; a module has none and gets 0.
    name_start: usize,
    visibility: Option<Visibility>,
    is_static: bool,
    signature: Option<String>,
    /// The simple name of the result type of a callable (ADR 0231).
    return_type: Option<String>,
    /// The number of type parameters of a type, if the pack counts them (ADR 0274).
    type_parameters: Option<u16>,
    doc: Option<String>,
    has_body: bool,
    /// What is written at the declaration: test code, entry point.
    written: Written,
}

/// What the text of a declaration says about it.
#[derive(Clone, Copy, Default)]
struct Written {
    /// It marks the declaration as test code (ADR 0141).
    is_test: bool,
    /// A modifier keyword of the pack makes it an entry point (ADR 0226).
    is_entry: bool,
}

struct Builder<'a, 'c> {
    ctx: &'c SymbolContext<'a>,
    symbols: Vec<Symbol>,
    ranges: Vec<Range<usize>>,
    name_starts: Vec<usize>,
    parents: Vec<Option<usize>>,
    with_body: HashSet<SymbolId>,
    containers: Vec<(Range<usize>, usize)>,
    stack: Vec<Frame>,
    /// Result types that a type declares for its methods, by type and method name (ADR 0206).
    results: HashMap<(String, String), String>,
    /// The names of the check, parallel to `symbols`, made in step with them.
    check_names: Vec<String>,
}

/// The name of a symbol and the prefix of the names of its children, in the names of the scan and
/// in those of the check.
struct Naming {
    qualified: (String, String),
    check: (String, String),
}

impl Naming {
    /// A name that does not depend on the package.
    fn same(qualified: String, prefix: String) -> Self {
        Self {
            check: (qualified.clone(), prefix.clone()),
            qualified: (qualified, prefix),
        }
    }
}

/// The names of the check as model names; empty when they are those of the scan.
fn check_names_of(
    ctx: &SymbolContext<'_>,
    names: Vec<String>,
) -> Result<Vec<QualifiedName>, ParsingError> {
    if ctx.named_by.is_none() && ctx.check_package == ctx.package {
        return Ok(Vec::new());
    }
    Ok(names
        .into_iter()
        .map(QualifiedName::new)
        .collect::<Result<Vec<_>, _>>()?)
}

/// Extracts the symbols of the file: one module symbol and every declaration the pack finds.
///
/// # Errors
/// A model error if a name or span violates the domain rules, which is a bug of the pack or adapter.
pub fn extract(ctx: &SymbolContext<'_>, root: Node<'_>) -> Result<SymbolTable, ParsingError> {
    let mut builder = Builder {
        ctx,
        symbols: Vec::new(),
        ranges: Vec::new(),
        name_starts: Vec::new(),
        parents: Vec::new(),
        with_body: HashSet::new(),
        containers: Vec::new(),
        stack: Vec::new(),
        results: HashMap::new(),
        check_names: Vec::new(),
    };
    builder.add_module(root)?;
    builder.add_file_symbol(root)?;
    builder.add_markup_fields(root)?;
    let (declarations, results) = collect(ctx, root);
    builder.results = declared_results(ctx, &results);
    for declaration in declarations {
        builder.add_declaration(&declaration)?;
    }
    let check_names = check_names_of(ctx, std::mem::take(&mut builder.check_names))?;
    Ok(SymbolTable {
        check_names,
        symbols: builder.symbols,
        ranges: builder.ranges,
        name_starts: builder.name_starts,
        parents: builder.parents,
        with_body: builder.with_body,
        containers: builder.containers,
    })
}

impl Builder<'_, '_> {
    fn add_module(&mut self, root: Node<'_>) -> Result<(), ParsingError> {
        let path = Path::new(self.ctx.path.as_str());
        let naming = Naming {
            qualified: module_names(self.ctx, (self.ctx.package, self.ctx.named_by)),
            check: module_names(self.ctx, (self.ctx.check_package, None)),
        };
        let name = path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default();
        self.push(
            naming,
            NewSymbol {
                kind: SymbolKind::Module,
                name,
                span: span_of(root)?,
                range: 0..root.end_byte(),
                name_start: 0,
                visibility: None,
                is_static: false,
                signature: None,
                return_type: None,
                type_parameters: None,
                doc: None,
                has_body: false,
                written: Written::default(),
            },
        )
    }

    /// The fields that the elements named in markup get in the class of the page (ADR 0294): one
    /// field symbol per `x:Name`, named `<Class>.<name>` like a member that is written apart from
    /// its type, a child of the module of the file.
    fn add_markup_fields(&mut self, root: Node<'_>) -> Result<(), ParsingError> {
        let ctx = self.ctx;
        let separator = ctx.pack.separator.as_str();
        let Some(rules) = ctx.pack.value_names.as_ref() else {
            return Ok(());
        };
        let Some(class) = page_class(root, ctx.source, rules, separator) else {
            return Ok(());
        };
        for element in named_elements(root, ctx.source, rules) {
            self.stack.truncate(1);
            let qualified = [class.as_str(), separator, element.name.as_str()].concat();
            self.push(
                Naming::same(qualified, String::new()),
                NewSymbol {
                    kind: SymbolKind::Field,
                    name: element.name,
                    span: span_of(element.tag)?,
                    range: element.tag.byte_range(),
                    name_start: element.value.start_byte(),
                    visibility: Some(Visibility::Internal),
                    is_static: false,
                    signature: Some(GENERATED_FIELD_SIGNATURE.to_owned()),
                    return_type: Some(element.element),
                    type_parameters: None,
                    doc: None,
                    has_body: false,
                    // The framework sets it: it is never unused.
                    written: Written {
                        is_entry: true,
                        ..Written::default()
                    },
                },
            )?;
        }
        self.stack.truncate(1);
        Ok(())
    }

    /// The symbol that the file itself is, if its name ends with a suffix of the pack (ADR 0206): a
    /// child of the module that no declaration of the file nests in.
    fn add_file_symbol(&mut self, root: Node<'_>) -> Result<(), ParsingError> {
        let ctx = self.ctx;
        let Some((stem, kind)) = file_symbol_of(ctx) else {
            return Ok(());
        };
        let in_package_of = |package: Option<&str>| {
            package.map_or_else(|| stem.clone(), |package| in_package(package, &stem))
        };
        let naming = Naming {
            qualified: (in_package_of(ctx.package), String::new()),
            check: (in_package_of(ctx.check_package), String::new()),
        };
        self.push(
            naming,
            NewSymbol {
                kind,
                name: stem,
                span: span_of(root)?,
                range: 0..root.end_byte(),
                name_start: 0,
                visibility: None,
                is_static: false,
                signature: None,
                return_type: None,
                type_parameters: None,
                doc: None,
                has_body: false,
                // A file that is a symbol (a report) is started, not called: an entry point.
                written: Written {
                    is_test: false,
                    is_entry: true,
                },
            },
        )?;
        self.stack.pop();
        Ok(())
    }

    fn add_declaration(&mut self, declaration: &Declaration<'_>) -> Result<(), ParsingError> {
        let ctx = self.ctx;
        let start = declaration.node.start_byte();
        // The module frame at the bottom is never popped.
        while self.stack.len() > 1 && self.stack.last().is_some_and(|top| top.end <= start) {
            self.stack.pop();
        }
        if declaration.container {
            self.add_container(declaration);
            return Ok(());
        }
        if let Some(owner) = declaration.owner {
            let owner = ctx.pack.fold_name(text_of(owner, ctx.source));
            self.enter_owner(&owner, declaration.node.end_byte(), true);
        }
        if declaration.lift && self.stack.len() >= LIFT_MIN_FRAMES {
            return self.add_lifted(declaration);
        }
        self.add_member(declaration)
    }

    /// A lifted declaration (`@lift`) is a child of the parent of the symbol it is written in. That
    /// symbol stays its lexical parent, so references around it are still assigned to that symbol.
    fn add_lifted(&mut self, declaration: &Declaration<'_>) -> Result<(), ParsingError> {
        let Some(held) = self.stack.pop() else {
            return self.add_member(declaration);
        };
        let added = self.add_member(declaration);
        if added.is_ok() {
            // The lifted symbol has no children: its own frame gives way to the held one.
            self.stack.pop();
            if let Some(last) = self.parents.last_mut() {
                *last = Some(held.index);
            }
        }
        self.stack.push(held);
        added
    }

    /// Adds the symbol of `declaration` as a child of the innermost open frame.
    fn add_member(&mut self, declaration: &Declaration<'_>) -> Result<(), ParsingError> {
        let ctx = self.ctx;
        let own = ctx.pack.fold_name(name_text(declaration.name, ctx.source));
        let name = match (&declaration.group_name, ctx.pack.group_separator.as_deref()) {
            (Some(group), Some(separator)) => [group, separator, own.as_ref()].concat(),
            _ => own.into_owned(),
        };
        let (prefix, check_prefix) = self
            .stack
            .last()
            .map_or_else(<(&str, &str)>::default, |frame| {
                (frame.qualified.as_str(), frame.check_qualified.as_str())
            });
        let member = |prefix: &str, package: Option<&str>| {
            if prefix.is_empty() {
                package.map_or_else(|| name.clone(), |package| in_package(package, &name))
            } else {
                [prefix, ctx.pack.separator.as_str(), name.as_str()].concat()
            }
        };
        let qualified = member(prefix, ctx.package);
        let check = member(check_prefix, ctx.check_package);
        let parent = self.stack.last().map(|frame| frame.kind);
        let mut new = new_symbol(ctx, declaration, name, parent)?;
        if new.return_type.is_none() && CALLABLE_KINDS.contains(&new.kind) {
            new.return_type = self.declared_result_of(&new.name);
        }
        self.push(
            Naming {
                qualified: (qualified.clone(), qualified),
                check: (check.clone(), check),
            },
            new,
        )
    }

    /// The result type that the type around the method declares for it, if the pack says so away
    /// from the implementation (ADR 0206).
    fn declared_result_of(&self, method: &str) -> Option<String> {
        let owner = self.stack.last()?.name.clone();
        self.results.get(&(owner, method.to_owned())).cloned()
    }

    /// A block without a symbol (`@container`): its members belong to the type it names. A type
    /// of that name declared in the same scope becomes their parent; otherwise the enclosing symbol
    /// stays the parent and only the qualified names carry the type, so the names are the same
    /// wherever the block stands.
    fn add_container(&mut self, declaration: &Declaration<'_>) {
        let name = self
            .ctx
            .pack
            .fold_name(name_text(declaration.name, self.ctx.source));
        let range = declaration.node.byte_range();
        if let Some(owner) = self.enter_owner(&name, range.end, false) {
            self.containers.push((range, owner));
        }
    }

    /// Opens a frame without a symbol until byte `end`, so that the declarations inside it belong
    /// to the type `name`: they are named `<scope>::<name>::<member>`. The type becomes their
    /// parent if one of that name is declared in the same scope or, with `anywhere`, if exactly
    /// one is declared earlier in the file (its own name is then the prefix). Returns the index of
    /// that type.
    fn enter_owner(&mut self, name: &str, end: usize, anywhere: bool) -> Option<usize> {
        let top = self.stack.last()?;
        let is_owner = |symbol: &Symbol| {
            (symbol.kind.is_type() || symbol.kind == SymbolKind::TypeAlias)
                && symbol.name.as_str() == name
        };
        let same_scope = self
            .symbols
            .iter()
            .position(|symbol| is_owner(symbol) && symbol.parent == Some(top.id));
        let found = same_scope.or_else(|| {
            let mut all = (0..self.symbols.len())
                .filter(|index| self.symbols.get(*index).is_some_and(is_owner));
            let only = all.next().filter(|_| all.next().is_none());
            only.filter(|_| anywhere)
        });
        let known = found.and_then(|index| Some((index, self.symbols.get(index)?)));
        let (qualified, check_qualified) = self.owner_qualified(top, name, known);
        let (index, id) = known.map_or((top.index, top.id), |(index, symbol)| (index, symbol.id));
        let is_test = known.map_or(top.is_test, |(index, _)| {
            self.symbols.get(index).is_some_and(|symbol| symbol.is_test)
        });
        self.stack.push(Frame {
            name: name.to_owned(),
            kind: SymbolKind::Namespace,
            is_test,
            end,
            index,
            id,
            qualified,
            check_qualified,
        });
        found
    }

    /// Opens the frame of a new symbol and records where it sits in the file.
    fn open(&mut self, frame: Frame, (has_body, range, name_start): (bool, Range<usize>, usize)) {
        if has_body {
            self.with_body.insert(frame.id);
        }
        self.ranges.push(range);
        self.name_starts.push(name_start);
        self.stack.push(frame);
    }

    /// The prefix of the members of the type `name`: its own qualified name if a symbol of the
    /// file is that type, else the name below the frame `top`.
    fn owner_qualified(
        &self,
        top: &Frame,
        name: &str,
        known: Option<(usize, &Symbol)>,
    ) -> (String, String) {
        // Outside any namespace the frame has no prefix: the name stands alone.
        let below = |prefix: &str| {
            if prefix.is_empty() {
                name.to_owned()
            } else {
                [prefix, self.ctx.pack.separator.as_str(), name].concat()
            }
        };
        known.map_or_else(
            || (below(&top.qualified), below(&top.check_qualified)),
            |(index, symbol)| {
                let check = self.check_names.get(index).cloned();
                (
                    symbol.qualified_name.to_string(),
                    check.unwrap_or_else(|| symbol.qualified_name.to_string()),
                )
            },
        )
    }

    /// Whether the new symbol is test code and whether it is an entry point of its pack.
    fn marks_of(&self, new: &NewSymbol) -> (bool, bool) {
        let is_test = new.written.is_test || self.stack.last().is_some_and(|frame| frame.is_test);
        let is_entry = new.written.is_entry
            || (self.ctx.pack.entry_points.as_ref()).is_some_and(|r| {
                let in_test_file = self.ctx.pack.is_test_file(self.ctx.path.as_str());
                r.marks(new.kind, &new.name, in_test_file)
            });
        (is_test, is_entry)
    }

    /// Adds a symbol with its qualified name and the prefix the names of its children start with.
    fn push(&mut self, naming: Naming, new: NewSymbol) -> Result<(), ParsingError> {
        let (qualified, prefix) = naming.qualified;
        let (check, check_prefix) = naming.check;
        let id = self.ctx.ids.symbol();
        let index = self.symbols.len();
        let marks = self.marks_of(&new);
        let frame = Frame {
            name: new.name.clone(),
            kind: new.kind,
            is_test: marks.0,
            end: new.range.end,
            index,
            id,
            qualified: prefix,
            check_qualified: check_prefix,
        };
        self.check_names.push(check);
        let (has_body, range, name_start) = (new.has_body, new.range.clone(), new.name_start);
        self.add_row((id, qualified), marks, new)?;
        self.open(frame, (has_body, range, name_start));
        Ok(())
    }

    /// Adds the row of a symbol as a child of the innermost open frame.
    fn add_row(
        &mut self,
        (id, qualified): (SymbolId, String),
        (is_test, is_entry): (bool, bool),
        new: NewSymbol,
    ) -> Result<(), ParsingError> {
        let (min_arguments, max_arguments, form) = callable_facts(self.ctx, &new);
        self.parents
            .push(self.stack.last().map(|frame| frame.index));
        self.symbols.push(Symbol {
            is_test,
            is_entry,
            min_arguments,
            max_arguments,
            form,
            id,
            file: self.ctx.file,
            kind: new.kind,
            name: SymbolName::new(new.name)?,
            qualified_name: QualifiedName::new(qualified)?,
            parent: self.stack.last().map(|frame| frame.id),
            visibility: new.visibility,
            is_static: new.is_static,
            span: new.span,
            signature: new.signature,
            return_type: new.return_type,
            type_parameters: new.type_parameters,
            doc: new.doc,
            origin: SymbolOrigin::Syntax,
        });
        Ok(())
    }
}

/// The range of arguments of a callable, if the pack reads one (ADR 0191).
fn argument_range_of(ctx: &SymbolContext<'_>, new: &NewSymbol) -> (Option<u16>, Option<u16>) {
    let rules = ctx.pack.arguments.as_ref();
    match (rules, new.signature.as_deref()) {
        (Some(rules), Some(signature)) if new.kind.is_callable() => {
            rules.range(&new.name, signature)
        }
        _ => (None, None),
    }
}

/// The range of arguments and the form of a callable, as its pack reads them (ADR 0191).
fn callable_facts(
    ctx: &SymbolContext<'_>,
    new: &NewSymbol,
) -> (Option<u16>, Option<u16>, CallForm) {
    let (fewest, most) = argument_range_of(ctx, new);
    (fewest, most, form_of(ctx, new))
}

/// How a call reaches the callable: an extension method by the receiver marker of the pack
/// (ADR 0191), else as a member.
fn form_of(ctx: &SymbolContext<'_>, new: &NewSymbol) -> CallForm {
    match (ctx.pack.arguments.as_ref(), new.signature.as_deref()) {
        (Some(rules), Some(signature))
            if new.kind.is_callable() && rules.is_extension(&new.name, signature) =>
        {
            CallForm::Extension
        }
        _ => CallForm::Member,
    }
}

/// Whether what is written at the declaration, or its name, makes it test code (ADR 0141).
fn is_test_declaration(
    ctx: &SymbolContext<'_>,
    declaration: &Declaration<'_>,
    kind: SymbolKind,
    name: &str,
) -> bool {
    ctx.pack.test_code.as_ref().is_some_and(|rules| {
        let decoration = decoration_text(ctx.pack, declaration.node, ctx.source);
        rules.marks(&decoration, kind, name)
    })
}

/// The symbol for `declaration`; a scope end node stretches span and range beyond the declaration.
fn new_symbol(
    ctx: &SymbolContext<'_>,
    declaration: &Declaration<'_>,
    name: String,
    parent: Option<SymbolKind>,
) -> Result<NewSymbol, ParsingError> {
    let node = declaration.node;
    let (span, end) = match declaration.scope_end {
        Some(last) => (span_between(node, last)?, last.end_byte()),
        None => (span_of(node)?, node.end_byte()),
    };
    let pack = ctx.pack;
    // The access section comes last: a keyword written at the declaration wins over it.
    let words: Vec<&str> = declaration
        .modifiers
        .iter()
        .map(|modifier| text_of(*modifier, ctx.source).trim())
        .chain(pack.visibility.section_word(node, ctx.source))
        .collect();
    let kind = kind_of(pack, declaration, &words, parent);
    let visibility = pack.visibility.of(kind, &name, &words, parent);
    let written = written_of(ctx, declaration, (kind, &name, &words));
    Ok(NewSymbol {
        kind,
        name,
        span,
        range: node.start_byte()..end,
        name_start: declaration.name.start_byte(),
        visibility,
        is_static: declaration.is_static
            || words
                .iter()
                .any(|word| pack.words.static_keywords.contains(*word)),
        signature: signature_of(kind, declaration, ctx),
        return_type: return_type_of(kind, declaration, ctx),
        type_parameters: type_parameters_of(kind, declaration, ctx),
        doc: doc(ctx, &declaration.docs),
        has_body: has_body(pack, declaration.node),
        written,
    })
}

/// The number of type parameters a type declares, if the pack lists the nodes that hold them
/// (ADR 0274); any other symbol has none counted.
fn type_parameters_of(
    kind: SymbolKind,
    declaration: &Declaration<'_>,
    ctx: &SymbolContext<'_>,
) -> Option<u16> {
    let rules = ctx.pack.generics.as_ref()?;
    kind.is_type().then(|| rules.declared(declaration.node))?
}

/// The name of the module of the file and the prefix that the names inside it start with, for a file
/// in `package` (ADR 0119) or named after `named_by` (ADR 0287).
fn module_names(
    ctx: &SymbolContext<'_>,
    (package, named_by): (Option<&str>, Option<&WorkspaceCrate>),
) -> (String, String) {
    let path = Path::new(ctx.path.as_str());
    if let Some(package) = package {
        // All files of a package give their module the name of the package (ADR 0119).
        (package.to_owned(), String::new())
    } else if ctx.pack.path_names.file_in_names {
        let module = path
            .with_extension(NO_EXTENSION)
            .to_string_lossy()
            .replace(PATH_SEPARATOR, &ctx.pack.separator);
        // The module keeps the whole path; what stands inside it starts with the shortened
        // path (ADR 0052).
        let prefix = match named_by {
            Some(package) => package_path(ctx.pack, package, &module),
            None => shortened_path(ctx.pack, &module),
        };
        (module, prefix)
    } else {
        // The name of the file is no part of the names inside it (ADR 0036): the module keeps
        // the path with its extension, which no type can be called.
        (path.to_string_lossy().into_owned(), String::new())
    }
}

/// The path of a file as the names inside it start: the folders that the pack leaves out are gone
/// and a root file stands for its folder (ADR 0052). The path is given with the separator of the
/// pack and without the extension.
fn shortened_path(pack: &LanguagePack, module: &str) -> String {
    let separator = pack.separator.as_str();
    let mut parts: Vec<&str> = module
        .split(separator)
        .filter(|part| !pack.path_names.skipped.iter().any(|skip| skip == part))
        .collect();
    if parts
        .last()
        .is_some_and(|last| pack.path_names.roots.iter().any(|root| root == last))
    {
        parts.pop();
    }
    parts.join(separator)
}

/// The path of a file as the names inside it start when the name of its package stands for the
/// folders above the source folder (ADR 0287): `crates::domain::src::access` in the package
/// `codeskimr_domain` of the folder `crates/domain` gives `codeskimr_domain::access`.
fn package_path(pack: &LanguagePack, package: &WorkspaceCrate, module: &str) -> String {
    let separator = pack.separator.as_str();
    let folder = package.folder.replace(PATH_SEPARATOR, separator);
    let below = module
        .strip_prefix(folder.as_str())
        .and_then(|rest| rest.strip_prefix(separator))
        .unwrap_or(module);
    let rest = shortened_path(pack, below);
    if rest.is_empty() {
        package.name.clone()
    } else {
        [package.name.as_str(), rest.as_str()].join(separator)
    }
}

/// The name and kind of the symbol that the file itself is, if its name ends with a suffix of the
/// pack (ADR 0206).
fn file_symbol_of(ctx: &SymbolContext<'_>) -> Option<(String, SymbolKind)> {
    let file = (ctx.path.as_str().rsplit(PATH_SEPARATOR).next()).unwrap_or_default();
    let folded = ctx.pack.fold_name(file);
    ctx.pack.kind_rules.files.iter().find_map(|(suffix, kind)| {
        folded
            .strip_suffix(suffix.as_str())
            .filter(|stem| !stem.is_empty())
            .map(|stem| (stem.to_owned(), *kind))
    })
}

/// What the text of the declaration says: test code (ADR 0141), an entry point by a modifier
/// keyword (ADR 0226).
fn written_of(
    ctx: &SymbolContext<'_>,
    declaration: &Declaration<'_>,
    (kind, name, words): (SymbolKind, &str, &[&str]),
) -> Written {
    let by_modifier =
        (ctx.pack.entry_points.as_ref()).is_some_and(|r| r.marks_by_modifier(kind, words));
    Written {
        is_test: is_test_declaration(ctx, declaration, kind, name),
        is_entry: by_modifier,
    }
}

/// The result types that declarations away from their methods give, by type and method name
/// (folded as the names of the symbols are). The first declaration of a method wins.
fn declared_results(
    ctx: &SymbolContext<'_>,
    results: &[DeclaredResult<'_>],
) -> HashMap<(String, String), String> {
    let mut named = HashMap::new();
    for found in results {
        let key = (
            ctx.pack
                .fold_name(name_text(found.owner, ctx.source))
                .into_owned(),
            ctx.pack
                .fold_name(name_text(found.name, ctx.source))
                .into_owned(),
        );
        if let Some(simple) = simple_type_name(ctx, text_of(found.result, ctx.original)) {
            named.entry(key).or_insert(simple);
        }
    }
    named
}

/// The simple name of the type a callable returns: the text of the `@return_type` capture without
/// the marks of a pointer or a reference, and without the package in front of it. A result that
/// is no single type name (a slice, a generic, a tuple, a function type) gives none (ADR 0231).
fn return_type_of(
    kind: SymbolKind,
    declaration: &Declaration<'_>,
    ctx: &SymbolContext<'_>,
) -> Option<String> {
    let node = declaration
        .return_type
        .filter(|_| RESULT_KINDS.contains(&kind))?;
    let name = simple_type_name(ctx, text_of(node, ctx.original))?;
    (!is_type_parameter(&name, declaration.node, ctx)).then_some(name)
}

/// Whether `name` is a type parameter of the declaration or of a declaration around it (ADR 0308):
/// the first named child without children of every item of a list of the pack's
/// `type_parameter_lists` (an annotation in front of the name has children, the name has none).
fn is_type_parameter(name: &str, declaration: Node<'_>, ctx: &SymbolContext<'_>) -> bool {
    if ctx.pack.words.type_parameter_lists.is_empty() {
        return false;
    }
    let mut scope = Some(declaration);
    while let Some(node) = scope {
        let mut cursor = node.walk();
        let found = node
            .children(&mut cursor)
            .filter(|child| ctx.pack.words.type_parameter_lists.contains(child.kind()))
            .flat_map(|list| {
                let mut inner = list.walk();
                list.named_children(&mut inner).collect::<Vec<_>>()
            })
            .filter_map(|item| {
                let mut parts = item.walk();
                item.named_children(&mut parts)
                    .find(|part| part.child_count() == 0)
            })
            .any(|parameter| text_of(parameter, ctx.original) == name);
        if found {
            return true;
        }
        scope = node.parent();
    }
    false
}

/// The last segment of a plain type name; `None` if the text is anything else.
fn simple_type_name(ctx: &SymbolContext<'_>, text: &str) -> Option<String> {
    let mut bare = text.trim().trim_start_matches(RESULT_MARKS);
    if !ctx.pack.implied.transparent_types.is_empty() {
        bare = without_reference_words(bare);
        if let Some(inner) = transparent_inner(ctx, bare) {
            return simple_type_name(ctx, inner);
        }
    }
    let last = bare
        .rsplit(ctx.pack.separator.as_str())
        .next()
        .filter(|name| !name.is_empty())?;
    let plain = last
        .chars()
        .all(|c| c.is_alphanumeric() || c == IDENTIFIER_JOINER);
    plain.then(|| ctx.pack.fold_name(last).into_owned())
}

/// The type without a lifetime and `mut` in front of it (`'a mut Inner` is `Inner`).
fn without_reference_words(text: &str) -> &str {
    let mut rest = text.trim_start();
    loop {
        let word_end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        let (word, after) = rest.split_at(word_end);
        if word.starts_with(LIFETIME_MARK) || word == MUT_WORD {
            rest = after.trim_start();
        } else {
            return rest;
        }
    }
}

/// The type argument of a wrapper type that the pack looks through (`Box<Inner>` gives `Inner`).
fn transparent_inner<'t>(ctx: &SymbolContext<'_>, text: &'t str) -> Option<&'t str> {
    let (head, arguments) = text.split_once(TYPE_ARGUMENTS_OPEN)?;
    let inner = arguments.strip_suffix(TYPE_ARGUMENTS_CLOSE)?;
    let wrapper = head.rsplit(ctx.pack.separator.as_str()).next()?.trim();
    ctx.pack
        .implied
        .transparent_types
        .iter()
        .any(|name| name == wrapper)
        .then_some(inner)
}

/// The signature text: the `@signature` capture of the pack. A constant without one gets its whole
/// declaration, so that its value is visible (`find_constants`); a function, method or constructor
/// without one gets its header, the declaration up to its body, on one line (so that overloads
/// can be told apart, ADR 0068).
fn signature_of(
    kind: SymbolKind,
    declaration: &Declaration<'_>,
    ctx: &SymbolContext<'_>,
) -> Option<String> {
    let text = match (declaration.signature, kind) {
        (Some(node), _) => text_of(node, ctx.original).trim().to_owned(),
        (None, SymbolKind::Constant) => text_of(declaration.node, ctx.original).trim().to_owned(),
        (None, kind) if CALLABLE_KINDS.contains(&kind) => header_of(declaration.node, ctx)?,
        (None, _) => return None,
    };
    if text.chars().count() <= ctx.signature_limit {
        return Some(text);
    }
    let room = ctx
        .signature_limit
        .saturating_sub(SIGNATURE_CUT.chars().count());
    let kept: String = text.chars().take(room).collect();
    Some([kept.trim_end(), SIGNATURE_CUT].concat())
}

/// The declaration of a callable up to its body without comments, whitespace runs folded into one
/// space; `None` if that leaves nothing.
fn header_of(node: Node<'_>, ctx: &SymbolContext<'_>) -> Option<String> {
    let end = body_start(ctx.pack, node).unwrap_or_else(|| node.end_byte());
    let mut comments = Vec::new();
    collect_comments(node, end, &mut comments);
    let mut text = String::new();
    let mut at = node.start_byte();
    for comment in comments {
        text.push_str(ctx.original.get(at..comment.start)?);
        text.push_str(HEADER_SEPARATOR);
        at = comment.end;
    }
    text.push_str(ctx.original.get(at..end)?);
    let header = text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(HEADER_SEPARATOR);
    (!header.is_empty()).then_some(header)
}

/// The byte ranges of the comments in `node` that start before `end`, in source order.
fn collect_comments(node: Node<'_>, end: usize, found: &mut Vec<Range<usize>>) {
    for index in 0..node.child_count() {
        let Some(child) = node.child(index) else {
            continue;
        };
        if child.start_byte() >= end {
            break;
        }
        if child.kind().contains(COMMENT_KIND) {
            found.push(child.start_byte()..child.end_byte().min(end));
        } else {
            collect_comments(child, end, found);
        }
    }
}

/// Where the body of a declaration starts. A declaration that holds its function in a value
/// (`const f = () => {}`) has the body of that function.
fn body_start(pack: &LanguagePack, node: Node<'_>) -> Option<usize> {
    let own = node
        .child_by_field_name(BODY_FIELD)
        .or_else(|| {
            (0..node.child_count())
                .filter_map(|index| node.child(index))
                .find(|child| pack.body_nodes.contains(child.kind()))
        })
        .map(|body| body.start_byte());
    own.or_else(|| {
        node.child_by_field_name(VALUE_FIELD)
            .and_then(|value| body_start(pack, value))
    })
}

/// The kind of the declaration: a modifier can change it, and the parent can give it another one.
fn kind_of(
    pack: &LanguagePack,
    declaration: &Declaration<'_>,
    words: &[&str],
    parent: Option<SymbolKind>,
) -> SymbolKind {
    let kind = words
        .iter()
        .find_map(|word| pack.kind_rules.modifiers.get(*word))
        .copied()
        .unwrap_or(declaration.kind);
    pack.kind_in(parent, kind)
}

/// Whether the declaration has a body: the grammar's `body` field or a child the pack calls a body.
fn has_body(pack: &LanguagePack, node: Node<'_>) -> bool {
    node.child_by_field_name(BODY_FIELD).is_some()
        || (0..node.child_count())
            .filter_map(|index| node.child(index))
            .any(|child| pack.body_nodes.contains(child.kind()))
}

fn doc(ctx: &SymbolContext<'_>, nodes: &[Node<'_>]) -> Option<String> {
    let lines: Vec<String> = nodes
        .iter()
        .filter_map(|node| doc_text(ctx.pack, text_of(*node, ctx.original)))
        .flat_map(|text| {
            text.lines()
                .map(|line| line.trim().to_owned())
                .collect::<Vec<_>>()
        })
        .collect();
    if lines.is_empty() {
        return None;
    }
    let text = lines.join(LINE_SEPARATOR).trim().to_owned();
    let text = summary(ctx.pack.doc_summary.as_ref(), &text).unwrap_or(text);
    (!text.is_empty()).then_some(text)
}

/// The documentation in one comment: the description of a block comment (`JSDoc`), or the text of a
/// line comment after its doc prefix. A pack with blocks and without prefixes ignores line comments.
fn doc_text(pack: &LanguagePack, comment: &str) -> Option<String> {
    let text = comment.trim_start();
    match &pack.doc_block {
        Some(block) if is_block(block, text) => Some(block_text(block, text)),
        Some(_) if pack.doc_prefixes.is_empty() => None,
        _ => strip_line_prefixes(&pack.doc_prefixes, text),
    }
}

/// The text of a line comment after its doc prefix. A grammar can hand over a whole run of doc
/// lines as one node (C#: `documentation_comment`): every line of it loses its prefix, and a
/// line without the prefix is dropped.
fn strip_line_prefixes(prefixes: &[String], text: &str) -> Option<String> {
    if !text.trim_end().contains(LINE_SEPARATOR) {
        return strip_prefix(prefixes, text).map(str::to_owned);
    }
    // A comment whose first line has no prefix is no run of doc lines (a block comment that is not
    // a doc block may carry the prefix inside).
    strip_prefix(prefixes, text)?;
    let lines: Vec<&str> = text
        .lines()
        .filter_map(|line| strip_prefix(prefixes, line))
        .collect();
    (!lines.is_empty()).then(|| lines.join(LINE_SEPARATOR))
}

/// Whether `text` is a complete block comment; `/**/` is an empty comment, not a block.
fn is_block(block: &DocBlock, text: &str) -> bool {
    text.starts_with(block.open.as_str())
        && text.ends_with(block.close.as_str())
        && text.len() >= block.open.len() + block.close.len()
}

/// The line without its marker; a marker that is part of the text (`**bold**`) stays.
fn without_marker<'t>(line: &'t str, marker: &str) -> &'t str {
    match line.strip_prefix(marker) {
        Some(rest) if rest.is_empty() || rest.starts_with(char::is_whitespace) => rest.trim(),
        _ => line,
    }
}

/// The description inside a block comment: delimiters and line markers removed, ending at the
/// first line that starts with `stop_at`.
fn block_text(block: &DocBlock, text: &str) -> String {
    let inner = text.strip_prefix(block.open.as_str()).unwrap_or(text);
    let inner = inner.strip_suffix(block.close.as_str()).unwrap_or(inner);
    let lines = inner
        .lines()
        .map(|line| without_marker(line.trim(), block.line_prefix.as_str()));
    let kept: Vec<&str> = match block.stop_at.as_deref() {
        Some(stop) => lines.take_while(|line| !line.starts_with(stop)).collect(),
        None => lines.collect(),
    };
    kept.join(LINE_SEPARATOR).trim().to_owned()
}

/// The text between the summary tags with its whitespace collapsed (empty for an empty summary);
/// `None` if the pack has no tags or the comment lacks them.
fn summary(tags: Option<&DocSummary>, text: &str) -> Option<String> {
    let tags = tags?;
    let (_, rest) = text.split_once(tags.open.as_str())?;
    let (inner, _) = rest.split_once(tags.close.as_str())?;
    let words: Vec<&str> = inner.split_whitespace().collect();
    Some(words.join(WORD_SEPARATOR))
}

/// Removes the doc prefix; a comment without one is no documentation. A pack without prefixes
/// marks documentation through its query alone and keeps the text as written.
fn strip_prefix<'t>(prefixes: &[String], text: &'t str) -> Option<&'t str> {
    let text = text.trim_start();
    if prefixes.is_empty() {
        return Some(text);
    }
    prefixes
        .iter()
        .find_map(|prefix| text.strip_prefix(prefix.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tags() -> DocSummary {
        DocSummary {
            open: "<s>".to_owned(),
            close: "</s>".to_owned(),
        }
    }

    #[test]
    fn a_run_of_doc_lines_in_one_node_loses_the_prefix_on_every_line() {
        let prefixes = vec!["///".to_owned()];
        assert_eq!(
            strip_line_prefixes(&prefixes, "/// <s>\n/// a\n/// </s>\n").as_deref(),
            Some(" <s>\n a\n </s>")
        );
        // One line keeps its text as written, a line comment without the prefix is no doc.
        assert_eq!(
            strip_line_prefixes(&prefixes, "/// a\n").as_deref(),
            Some(" a\n")
        );
        assert_eq!(strip_line_prefixes(&prefixes, "// a\n"), None);
        assert_eq!(strip_line_prefixes(&prefixes, "/* a\n/// b\n*/"), None);
    }

    #[test]
    fn summary_collapses_whitespace_between_the_tags() {
        assert_eq!(
            summary(Some(&tags()), "<s> a\n  b </s><r>x</r>").as_deref(),
            Some("a b")
        );
    }

    fn jsdoc() -> DocBlock {
        DocBlock {
            open: "/**".to_owned(),
            close: "*/".to_owned(),
            line_prefix: "*".to_owned(),
            stop_at: Some("@".to_owned()),
        }
    }

    #[test]
    fn block_text_drops_delimiters_markers_and_tags() {
        let text = "/**\n * First line.\n *\n * Second line.\n * @param x the value\n */";
        assert_eq!(block_text(&jsdoc(), text), "First line.\n\nSecond line.");
        assert_eq!(block_text(&jsdoc(), "/** One line. */"), "One line.");
        assert_eq!(block_text(&jsdoc(), "/** @internal */"), "");
        assert_eq!(
            block_text(&jsdoc(), "/**\n * **bold** text\n */"),
            "**bold** text"
        );
    }

    #[test]
    fn an_empty_block_comment_is_no_documentation() {
        assert!(!is_block(&jsdoc(), "/**/"));
        assert!(is_block(&jsdoc(), "/** */"));
    }

    #[test]
    fn empty_summary_is_empty_and_missing_tags_fall_back() {
        assert_eq!(summary(Some(&tags()), "<s> </s>").as_deref(), Some(""));
        assert_eq!(summary(Some(&tags()), "plain"), None);
        assert_eq!(summary(None, "<s>x</s>"), None);
    }
}
