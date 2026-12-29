//! Extraction of unresolved name occurrences with the reference query of a language pack.
//!
//! The query also reports what the resolver cannot see because it never gets a syntax tree
//! (ADR 0013): the receiver in front of a member name, and the names declared in the file with
//! their scopes. A name that a local variable or parameter hides is not a reference.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::ops::Range;

use codeskimr_application::ports::{PendingReference, Receiver};
use codeskimr_domain::{QualifiedName, ReferenceKind, SymbolKind};
use tree_sitter::{Node, QueryCursor, QueryMatch, StreamingIterator};

use crate::captures::{Capture, ReceiverRole, Vocabulary};
use crate::consts::{
    CLOSE_BRACKET, IDENTIFIER_KIND_PART, OPEN_BRACKET, QUOTE_MARKS, STRING_KIND_PART, VALUE_FIELD,
};
use crate::consts::{PATH_DOT, PATH_SEPARATOR_TEXT};
use crate::error::ParsingError;
use crate::location::{span_of, text_of};
use crate::manifest::ValueNames;
use crate::markup::{inside_template, namespaces, page_class};
use crate::modules::ModulePaths;
use crate::scopes::{Bounded, Declared, RawBound, RawDeclaration, Scopes};
use crate::symbols::{SymbolContext, SymbolTable};
use crate::value_names::{MarkupName, is_bound_path, prefixed_names_of};

/// What the syntax says about the receiver of a member name, before locals are looked at.
#[derive(Debug, Clone)]
enum Seen {
    /// A name at this byte offset: a variable, a field or a type.
    Name(String, usize),
    /// The type of a creation expression.
    Type(String),
    /// A field or property named behind `this.`, at this byte offset.
    Member(String, usize),
    /// The enclosing object itself.
    Own,
    /// The base of the enclosing object.
    Base,
    /// The first segment of the path of an import.
    Root(String),
    /// The result of a call of the callable of this name (ADR 0231).
    Call(String, Range<usize>),
    /// Anything else.
    Other,
}

/// An occurrence as the query found it.
struct Occurrence<'t> {
    kind: ReferenceKind,
    name: Node<'t>,
    /// Counts only where the name is declared in the same file (`@file_bound`, ADR 0129).
    bound: bool,
    /// The name as the occurrence means it, where it differs from the text of the node: the first
    /// parts of a qualified name in the code (`c_style-width`).
    text: Option<String>,
    /// For an import: the module it comes from, as written without the quotes (ADR 0146).
    module: Option<String>,
    /// For a call: the byte range of its argument list and the number of arguments in it (ADR 0191).
    arguments: Option<(Range<usize>, u16)>,
    /// The number of type arguments written at the name, if the pack counts them (ADR 0274).
    type_arguments: Option<u16>,
    /// For a name in a path that is read from the class of a markup file: that class and the
    /// names in front of this one (ADR 0284).
    page: Option<Vec<String>>,
    /// For a name in markup: the namespace that its prefix is bound to, or that the dotted name in
    /// front of it spells out (`Demo.Views` in `x:Class="Demo.Views.OrderPage"`, ADR 0306).
    namespace: Option<String>,
    /// The name of an import that stands for the whole module (`@binding`, ADR 0313).
    binding: bool,
    /// A member of a module: of its own `module`, else of the module that the name in front of it
    /// is bound to (`@of_module`, ADR 0313).
    of_module: bool,
}

/// Everything the query reports about a file, in the order it was found.
#[derive(Default)]
struct Facts<'t> {
    /// The class that the root element of a markup file names.
    page_class: Option<String>,
    /// The namespace that each prefix of a markup file is bound to (ADR 0306).
    namespaces: HashMap<String, String>,
    occurrences: Vec<Occurrence<'t>>,
    /// Receivers by the byte range of the member name behind them.
    receivers: HashMap<Range<usize>, Seen>,
    declarations: Vec<RawDeclaration>,
    /// The constraints of type parameters (ADR 0243).
    bounds: Vec<RawBound>,
    scopes: Vec<Range<usize>>,
    /// Byte ranges of names that are no occurrence (`@not_reference`).
    vetoed: HashSet<Range<usize>>,
    /// Byte ranges of argument lists that hold a spread: their number is not known (ADR 0191).
    spreads: HashSet<Range<usize>>,
}

/// The roles that the captures of one match play.
#[derive(Default)]
struct Roles<'t> {
    kind: Option<ReferenceKind>,
    occurrence: Option<Node<'t>>,
    name: Option<Node<'t>>,
    receiver: Option<(ReceiverRole, Node<'t>)>,
    local: Option<Node<'t>>,
    field: Option<Node<'t>>,
    declared_type: Option<Node<'t>>,
    declared_call: Option<Node<'t>>,
    declared_element: Option<Node<'t>>,
    element_of: Option<Node<'t>>,
    scope: Option<Node<'t>>,
    type_param: Option<Node<'t>>,
    type_bound: Option<Node<'t>>,
    file_bound: bool,
    implied: bool,
    attribute: Option<Node<'t>>,
    last_name: bool,
    not_reference: Option<Node<'t>>,
    module: Option<Node<'t>>,
    arguments: Option<Node<'t>>,
    spread: Option<Node<'t>>,
    binding: Option<Node<'t>>,
    of_module: Option<Node<'t>>,
}

impl<'t> Roles<'t> {
    fn of(vocabulary: &Vocabulary, found: &QueryMatch<'_, 't>) -> Self {
        let mut roles = Self::default();
        for capture in found.captures() {
            let node = capture.node;
            match vocabulary.role(capture.index) {
                Some(Capture::Reference(kind)) => {
                    roles.kind = Some(kind);
                    roles.occurrence = Some(node);
                }
                Some(Capture::Name) => roles.name = Some(node),
                Some(Capture::Receiver(role)) => {
                    roles.receiver = roles.receiver.or(Some((role, node)));
                }
                Some(Capture::Local) => roles.local = Some(node),
                Some(Capture::Field) => roles.field = Some(node),
                Some(Capture::DeclaredType) => roles.declared_type = Some(node),
                Some(Capture::DeclaredCall) => roles.declared_call = Some(node),
                Some(Capture::DeclaredElement) => roles.declared_element = Some(node),
                Some(Capture::ElementOf) => roles.element_of = Some(node),
                Some(Capture::TypeParam) => roles.type_param = Some(node),
                Some(Capture::TypeBound) => roles.type_bound = Some(node),
                Some(Capture::Scope) => roles.scope = Some(node),
                Some(Capture::FileBound) => roles.file_bound = true,
                Some(Capture::Implied) => roles.implied = true,
                Some(Capture::Attribute) => roles.attribute = Some(node),
                Some(Capture::LastName) => roles.last_name = true,
                Some(Capture::NotReference) => roles.not_reference = Some(node),
                Some(Capture::Module) => roles.module = Some(node),
                Some(Capture::Arguments) => roles.arguments = Some(node),
                Some(Capture::Spread) => roles.spread = Some(node),
                Some(Capture::Binding) => roles.binding = Some(node),
                Some(Capture::OfModule) => roles.of_module = Some(node),
                _ => {}
            }
        }
        roles
    }
}

impl<'t> Facts<'t> {
    fn collect(ctx: &SymbolContext<'_>, vocabulary: &Vocabulary, root: Node<'t>) -> Self {
        let page_class = ctx
            .pack
            .value_names
            .as_ref()
            .and_then(|rules| page_class(root, ctx.source, rules, ctx.pack.separator.as_str()));
        let namespaces = ctx
            .pack
            .value_names
            .as_ref()
            .map(|rules| namespaces(root, ctx.source, rules))
            .unwrap_or_default();
        let mut facts = Self {
            page_class,
            namespaces,
            ..Self::default()
        };
        let mut cursor = QueryCursor::new();
        let mut matches = cursor.matches(&vocabulary.query, root, ctx.source.as_bytes());
        while let Some(found) = matches.next() {
            facts.take(ctx, &Roles::of(vocabulary, found));
        }
        facts
    }

    fn take(&mut self, ctx: &SymbolContext<'_>, roles: &Roles<'t>) {
        if let Some(node) = roles.spread {
            self.spreads.insert(node.byte_range());
        }
        if let Some(node) = roles.not_reference {
            self.vetoed.insert(node.byte_range());
        }
        if let Some(scope) = roles.scope {
            self.scopes.push(scope.byte_range());
        }
        self.take_bound(ctx, roles);
        if let (Some(kind), Some(node)) = (roles.kind, roles.name.or(roles.occurrence)) {
            self.add_occurrences(ctx, roles, (kind, node));
        }
        if let (Some((role, receiver)), Some(name)) = (roles.receiver, roles.name) {
            self.see_receiver(ctx, name.byte_range(), role, receiver);
        }
        let declared = roles
            .local
            .map(|node| (node, true))
            .or(roles.field.map(|node| (node, false)));
        if let Some((node, local)) = declared {
            self.declarations
                .push(raw_declaration(ctx, roles, (node, local)));
        }
    }

    /// Keeps the constraint of a type parameter (ADR 0243). A union or an intersection names no
    /// one type: its constraint is no name.
    fn take_bound(&mut self, ctx: &SymbolContext<'_>, roles: &Roles<'t>) {
        let (Some(param), Some(bound)) = (roles.type_param, roles.type_bound) else {
            return;
        };
        let named = bound.kind().contains(IDENTIFIER_KIND_PART);
        self.bounds.push(RawBound {
            name: declared_name(ctx, text_of(param, ctx.source)),
            bound: if named {
                declared_name(ctx, text_of(bound, ctx.source))
            } else {
                String::new()
            },
            at: param.start_byte(),
        });
    }

    /// Adds the occurrence of a match; in a markup pack the value token holds the names itself
    /// (ADR 0156), so it gives one occurrence for each name inside it.
    fn add_occurrences(
        &mut self,
        ctx: &SymbolContext<'_>,
        roles: &Roles<'t>,
        (kind, node): (ReferenceKind, Node<'t>),
    ) {
        let module = roles
            .module
            .map(|node| text_of(node, ctx.source).to_owned());
        let Some(markup) = ctx.pack.value_names.as_ref() else {
            let implied = roles
                .implied
                .then(|| ctx.pack.implied.member.clone())
                .flatten();
            let texts = [implied]
                .into_iter()
                .chain(attribute_text(ctx, roles, node).map(Some));
            for text in texts {
                self.occurrences.push(Occurrence {
                    kind,
                    name: node,
                    bound: roles.file_bound,
                    text,
                    module: module.clone(),
                    arguments: argument_count(roles.arguments),
                    type_arguments: type_arguments_of(ctx, node),
                    page: None,
                    namespace: None,
                    binding: roles.binding.is_some(),
                    of_module: roles.of_module.is_some(),
                });
            }
            return;
        };
        self.add_markup_occurrences(ctx, markup, roles.last_name, (kind, node));
    }

    /// The occurrences of the names in the value of a markup attribute. A path that is read from
    /// the class of the file tells each name the class and the names in front of it (ADR 0284).
    fn add_markup_occurrences(
        &mut self,
        ctx: &SymbolContext<'_>,
        rules: &ValueNames,
        last_only: bool,
        (kind, node): (ReferenceKind, Node<'t>),
    ) {
        let text = text_of(node, ctx.source);
        let (names, spelled) = markup_names(text, rules, last_only);
        let spelled = (!spelled.is_empty()).then(|| spelled.join(ctx.pack.separator.as_str()));
        let class = self
            .page_class
            .as_ref()
            .filter(|_| is_bound_path(text, rules) && !inside_template(node, ctx.source, rules));
        for (index, found) in names.iter().enumerate() {
            let name = &found.name;
            let page = class.map(|class| {
                let before = names.iter().take(index).map(|before| before.name.clone());
                std::iter::once(class.clone()).chain(before).collect()
            });
            let namespace = spelled.clone().or_else(|| {
                let prefix = Self::prefix_of(&names, index)?;
                self.namespaces.get(prefix).cloned()
            });
            self.occurrences.push(Occurrence {
                kind,
                name: node,
                bound: false,
                text: Some(name.clone()),
                module: None,
                arguments: None,
                type_arguments: None,
                page,
                namespace,
                binding: false,
                of_module: false,
            });
        }
    }

    /// The prefix that tells the namespace of the name at `index`: its own, or for the member
    /// right behind a prefixed name (`local:Panel.Spacing`) the prefix of that name, whose type
    /// is declared in the namespace.
    fn prefix_of(names: &[MarkupName], index: usize) -> Option<&str> {
        let found = names.get(index)?;
        found.prefix.as_deref().or(found.member_of.as_deref())
    }

    /// Keeps the most specific thing the syntax says about the receiver of a name.
    fn see_receiver(
        &mut self,
        ctx: &SymbolContext<'_>,
        name: Range<usize>,
        role: ReceiverRole,
        node: Node<'_>,
    ) {
        let text = declared_name(ctx, text_of(node, ctx.source));
        let seen = match role {
            ReceiverRole::Name => Seen::Name(text, node.start_byte()),
            ReceiverRole::Type => Seen::Type(text),
            ReceiverRole::Member => Seen::Member(text, node.start_byte()),
            ReceiverRole::Own => Seen::Own,
            ReceiverRole::Base => Seen::Base,
            ReceiverRole::Root => Seen::Root(text),
            ReceiverRole::Call => Seen::Call(text, node.byte_range()),
            ReceiverRole::Other => Seen::Other,
        };
        let entry = self.receivers.entry(name).or_insert(Seen::Other);
        // The first segment of an import path counts more than the segment next to the name.
        if matches!(entry, Seen::Other) || matches!(seen, Seen::Root(_)) {
            *entry = seen;
        }
    }
}

/// A name as the file declares and uses it, so that a declaration and a use of the same name meet:
/// folded as the pack folds names (ABAP does not tell cases apart), without the escape mark that
/// ABAP puts before a parameter (`!io_row`) and without the brackets of `VALUE(result)`.
fn declared_name(ctx: &SymbolContext<'_>, text: &str) -> String {
    let trimmed = text.trim();
    let Some(escape) = ctx.pack.name_escape else {
        return ctx.pack.fold_name(trimmed).into_owned();
    };
    let bare = trimmed.strip_prefix(escape).unwrap_or(trimmed);
    let inner = bare
        .strip_prefix(OPEN_BRACKET)
        .and_then(|rest| rest.strip_suffix(CLOSE_BRACKET))
        .unwrap_or(bare);
    ctx.pack.fold_name(inner).into_owned()
}

/// Where a declared name becomes visible: after the value that initialises it (`let a = a();`),
/// which the declaration names as its `value`; else at the name.
fn visible_from(name: Node<'_>) -> usize {
    name.parent()
        .and_then(|declaration| declaration.child_by_field_name(VALUE_FIELD))
        .filter(|value| value.start_byte() >= name.end_byte())
        .map_or(name.start_byte(), |value| value.end_byte())
}

/// Removes the occurrences that a veto covers, and the argument counts of a list with a spread.
fn drop_vetoed(facts: &mut Facts<'_>) {
    let vetoed = std::mem::take(&mut facts.vetoed);
    let spreads = std::mem::take(&mut facts.spreads);
    facts
        .occurrences
        .retain(|o| !vetoed.contains(&o.name.byte_range()));
    for occurrence in &mut facts.occurrences {
        if occurrence
            .arguments
            .as_ref()
            .is_some_and(|(list, _)| spreads.contains(list))
        {
            occurrence.arguments = None;
        }
    }
}

/// Finds every occurrence the pack's `references.scm` marks. Occurrences outside any declaration
/// belong to the module symbol of the file. Packs without the query yield no occurrences.
///
/// # Errors
/// A model error if an occurrence has an invalid span, which Tree-sitter never produces.
pub fn extract(
    ctx: &SymbolContext<'_>,
    root: Node<'_>,
    table: &SymbolTable,
) -> Result<Vec<PendingReference>, ParsingError> {
    let Some(vocabulary) = &ctx.pack.queries.references else {
        return Ok(Vec::new());
    };
    let mut facts = Facts::collect(ctx, vocabulary, root);
    drop_vetoed(&mut facts);
    facts.occurrences = expand(ctx, table, std::mem::take(&mut facts.occurrences));
    let scopes = Scopes::new(
        &facts.scopes,
        facts.declarations.clone(),
        facts.bounds.clone(),
    );
    let called = names_of_kind(&facts.occurrences, ReferenceKind::Call);
    let written = names_of_kind(&facts.occurrences, ReferenceKind::Write);
    let bindings = module_bindings(ctx, &facts.occurrences);
    let mut seen = HashSet::new();
    let mut pending = Vec::new();
    for occurrence in &facts.occurrences {
        let range = occurrence.name.byte_range();
        // A name that is called or written is no read: `a?.B()` is a call of `B` and `a.B = 1` a
        // write of it, not a read as well.
        let is_shadowed_read = occurrence.kind == ReferenceKind::Read
            && (called.contains(&range) || written.contains(&range));
        let key = (occurrence.kind, range, occurrence.text.clone());
        if is_shadowed_read || !seen.insert(key) {
            continue;
        }
        pending.extend(pending_reference(
            ctx,
            (table, &facts, &scopes, &bindings),
            occurrence,
        )?);
    }
    Ok(pending)
}

/// Qualified names written in the code and names that count only in their file (ADR 0129).
///
/// A name followed by the group separator and another name (`c_style-width`) is a read of every
/// prefix of the chain: the group and its member. An occurrence marked `@file_bound` stays only
/// for the prefixes that name a symbol of the file of a kind the pack lists, except at the place
/// where that symbol is declared.
fn expand<'t>(
    ctx: &SymbolContext<'_>,
    table: &SymbolTable,
    occurrences: Vec<Occurrence<'t>>,
) -> Vec<Occurrence<'t>> {
    let separator = ctx.pack.group_separator.as_deref();
    let (names, declared_at) = file_names(ctx, table);
    let mut expanded = Vec::with_capacity(occurrences.len());
    for occurrence in occurrences {
        let chain = chain_of(ctx, occurrence.name, separator);
        if occurrence.bound {
            let place = occurrence.name.start_byte();
            let wanted = chain.iter().flatten().filter(|name| names.contains(*name));
            if !declared_at.contains(&place) {
                expanded.extend(wanted.map(|name| named(&occurrence, name)));
            }
            continue;
        }
        if occurrence.kind == ReferenceKind::Read {
            let longer = chain.iter().flatten().skip(1);
            expanded.extend(longer.map(|name| named(&occurrence, name)));
        }
        expanded.push(occurrence);
    }
    expanded
}

fn named<'t>(occurrence: &Occurrence<'t>, name: &str) -> Occurrence<'t> {
    Occurrence {
        kind: occurrence.kind,
        name: occurrence.name,
        bound: false,
        text: Some(name.to_owned()),
        module: occurrence.module.clone(),
        arguments: occurrence.arguments.clone(),
        type_arguments: occurrence.type_arguments,
        page: occurrence.page.clone(),
        namespace: occurrence.namespace.clone(),
        binding: occurrence.binding,
        of_module: occurrence.of_module,
    }
}

/// The names of the symbols of the file whose kind the pack lists as file bound, and the byte
/// offsets where they are declared.
fn file_names(ctx: &SymbolContext<'_>, table: &SymbolTable) -> (HashSet<String>, HashSet<usize>) {
    let mut names = HashSet::new();
    let mut declared_at = HashSet::new();
    for (symbol, range) in table.spans() {
        if ctx.pack.kind_rules.file_bound.contains(&symbol.kind) {
            names.insert(symbol.name.to_string());
            declared_at.insert(range.start);
        }
    }
    (names, declared_at)
}

/// The names that the chain of names starting at `first` can stand for, shortest first: `a`,
/// `a-b`, `a-b-c`. `None` if there is no group separator, or if `first` is itself a later part of a
/// chain, which its first part has already taken care of.
fn chain_of(
    ctx: &SymbolContext<'_>,
    first: Node<'_>,
    separator: Option<&str>,
) -> Option<Vec<String>> {
    let fold = |node: Node<'_>| {
        ctx.pack
            .fold_name(text_of(node, ctx.source).trim())
            .into_owned()
    };
    let Some(separator) = separator else {
        return Some(vec![fold(first)]);
    };
    let is_separator = |node: Node<'_>| text_of(node, ctx.source).trim() == separator;
    let before = first.prev_sibling();
    if before.is_some_and(|op| op.end_byte() == first.start_byte() && is_separator(op)) {
        return None;
    }
    let mut names = vec![fold(first)];
    let mut last = first;
    while let Some(next) = next_in_chain(last, first.kind(), &is_separator) {
        let joined = [
            names.last().map_or_else(<&str>::default, String::as_str),
            separator,
            fold(next).as_str(),
        ]
        .concat();
        names.push(joined);
        last = next;
    }
    Some(names)
}

/// The name that follows `last` directly, with the separator in between and no blank.
fn next_in_chain<'t>(
    last: Node<'t>,
    kind: &str,
    is_separator: &dyn Fn(Node<'_>) -> bool,
) -> Option<Node<'t>> {
    let operator = last
        .next_sibling()
        .filter(|op| op.start_byte() == last.end_byte() && is_separator(*op))?;
    operator
        .next_sibling()
        .filter(|next| next.kind() == kind && next.start_byte() == operator.end_byte())
}

/// The names that a value of a markup file holds; with `last_only` only the last of them (the
/// class of a page: the segments in front of it are its namespace, ADR 0284).
/// The names in front of it are given as well, as the second part of the answer.
fn markup_names(text: &str, rules: &ValueNames, last_only: bool) -> (Vec<MarkupName>, Vec<String>) {
    let mut names = prefixed_names_of(text, rules);
    let mut spelled = Vec::new();
    if last_only {
        let keep_from = names.len().saturating_sub(1);
        spelled = names
            .drain(..keep_from)
            .map(|dropped| dropped.name)
            .collect();
    }
    (names, spelled)
}

/// The byte ranges of the names that some pattern of the query reports with `kind`.
fn names_of_kind(occurrences: &[Occurrence<'_>], kind: ReferenceKind) -> HashSet<Range<usize>> {
    occurrences
        .iter()
        .filter(|o| o.kind == kind)
        .map(|o| o.name.byte_range())
        .collect()
}

/// The byte range of the argument list and the number of its arguments: its named children that
/// are no comments (ADR 0191).
fn argument_count(list: Option<Node<'_>>) -> Option<(Range<usize>, u16)> {
    let list = list?;
    let mut cursor = list.walk();
    let count = list
        .named_children(&mut cursor)
        .filter(|child| !child.is_extra())
        .count();
    Some((list.byte_range(), u16::try_from(count).ok()?))
}

/// The name with the attribute suffix of the pack for a name marked `@attribute`: `[Marker]` names
/// `MarkerAttribute` as well as `Marker` (ADR 0302).
fn attribute_text(ctx: &SymbolContext<'_>, roles: &Roles<'_>, name: Node<'_>) -> Option<String> {
    let suffix = ctx
        .pack
        .implied
        .attribute_suffix
        .as_deref()
        .filter(|_| roles.attribute.is_some())?;
    let written = declared_name(ctx, text_of(name, ctx.source).trim());
    if written.ends_with(suffix) {
        return None;
    }
    Some([written.as_str(), suffix].concat())
}

/// The number of type arguments written at an occurrence, if the pack counts them (ADR 0274).
fn type_arguments_of(ctx: &SymbolContext<'_>, name: Node<'_>) -> Option<u16> {
    ctx.pack.generics.as_ref()?.written(name)
}

/// The name an occurrence stands for: the text given with it, else the name as the code writes it.
fn written_name<'a>(ctx: &'a SymbolContext<'_>, occurrence: &'a Occurrence<'_>) -> Cow<'a, str> {
    occurrence.text.as_deref().map_or_else(
        || {
            ctx.pack.fold_name(unquoted(
                ctx,
                occurrence.name,
                text_of(occurrence.name, ctx.source).trim(),
            ))
        },
        Cow::Borrowed,
    )
}

/// What the references of one file are resolved with: the symbol table, the facts of the query,
/// the scopes and the names that stand for a whole module.
type FileFacts<'a, 't> = (
    &'a SymbolTable,
    &'a Facts<'t>,
    &'a Scopes,
    &'a HashMap<String, String>,
);

fn pending_reference(
    ctx: &SymbolContext<'_>,
    (table, facts, scopes, bindings): FileFacts<'_, '_>,
    occurrence: &Occurrence<'_>,
) -> Result<Option<PendingReference>, ParsingError> {
    let node = occurrence.name;
    let name = written_name(ctx, occurrence);
    let module = imported_module(ctx, occurrence);
    let imported = module.as_deref().filter(|_| !occurrence.of_module);
    let name = imported.unwrap_or(name.as_ref());
    let hidden = is_hidden(table, (facts, scopes), occurrence, name);
    let (Some(from), Ok(target), false) = (
        table.innermost(node.start_byte()),
        QualifiedName::new(name),
        hidden,
    ) else {
        return Ok(None);
    };
    let receiver = module_receiver(
        occurrence,
        module.as_deref(),
        written_receiver(ctx, (facts, scopes), occurrence, from.kind),
        bindings,
    );
    if occurrence.of_module && !matches!(receiver, Some(Receiver::Namespace(_))) {
        return Ok(None);
    }
    Ok(Some(PendingReference {
        from: from.id,
        file: ctx.file,
        span: span_of(node)?,
        kind: occurrence.kind,
        target,
        receiver,
        arguments: occurrence.arguments.as_ref().map(|(_, count)| *count),
        type_arguments: occurrence.type_arguments,
    }))
}

/// Whether a local of that name hides the occurrence: a bare name that a variable declares.
fn is_hidden(
    table: &SymbolTable,
    (facts, scopes): (&Facts<'_>, &Scopes),
    occurrence: &Occurrence<'_>,
    name: &str,
) -> bool {
    let node = occurrence.name;
    !facts.receivers.contains_key(&node.byte_range())
        && scopes
            .find(name, node.start_byte())
            .is_some_and(|d| d.local && !table.declares_callable(d.at))
}

/// The receiver that the code writes for the occurrence, as the query saw it.
fn written_receiver(
    ctx: &SymbolContext<'_>,
    (facts, scopes): (&Facts<'_>, &Scopes),
    occurrence: &Occurrence<'_>,
    container: SymbolKind,
) -> Option<Receiver> {
    match facts.receivers.get(&occurrence.name.byte_range()) {
        Some(seen) => receiver_of(seen, scopes, &facts.receivers),
        None => page_receiver(ctx, occurrence)
            .or_else(|| namespace_receiver(occurrence))
            .or_else(|| free_receiver(ctx, container, occurrence.kind)),
    }
}

/// The receiver of an occurrence that is a member of a module (ADR 0313): the namespace of its own
/// module, or of the module that the name in front of it is bound to. A name that is bound to a
/// module gets that namespace as receiver whatever pattern found it.
fn module_receiver(
    occurrence: &Occurrence<'_>,
    module: Option<&str>,
    receiver: Option<Receiver>,
    bindings: &HashMap<String, String>,
) -> Option<Receiver> {
    let own = module.filter(|_| occurrence.of_module);
    let bound = match &receiver {
        Some(Receiver::Named(name)) => bindings.get(name.as_str()),
        _ => None,
    };
    match own.or(bound.map(String::as_str)) {
        Some(module) => QualifiedName::new(module).ok().map(Receiver::Namespace),
        None => receiver,
    }
}

/// The names that the imports of the file bind to a whole module, with the qualified name of that
/// module: only for a specifier that ends with a `bound_extensions` entry of the pack, a file of
/// another language such as a style sheet (ADR 0313).
fn module_bindings(
    ctx: &SymbolContext<'_>,
    occurrences: &[Occurrence<'_>],
) -> HashMap<String, String> {
    let Some(rules) = ctx.pack.module_paths.as_ref() else {
        return HashMap::new();
    };
    occurrences
        .iter()
        .filter(|occurrence| occurrence.binding)
        .filter(|occurrence| {
            occurrence
                .module
                .as_deref()
                .is_some_and(|module| names_bound_file(rules, module))
        })
        .filter_map(|occurrence| {
            let module = imported_module(ctx, occurrence)?;
            Some((text_of(occurrence.name, ctx.source).to_owned(), module))
        })
        .collect()
}

/// Whether the specifier ends with one of the `bound_extensions` of the pack, the files of another
/// language whose import binds a name to the whole file.
fn names_bound_file(rules: &ModulePaths, specifier: &str) -> bool {
    let lower = specifier.to_lowercase();
    rules.bound_extensions.iter().any(|extension| {
        lower
            .strip_suffix(&extension.to_lowercase())
            .is_some_and(|stem| stem.ends_with(PATH_DOT))
    })
}

/// The text of a name that the code writes as a string literal (`CALL FUNCTION 'NAME'`) without
/// its quotes; any other name as it stands.
fn unquoted<'s>(ctx: &SymbolContext<'_>, node: Node<'_>, text: &'s str) -> &'s str {
    if ctx.pack.name_escape.is_none() || !node.kind().contains(STRING_KIND_PART) {
        return text;
    }
    text.strip_prefix(QUOTE_MARKS)
        .and_then(|rest| rest.strip_suffix(QUOTE_MARKS))
        .unwrap_or(text)
}

/// The qualified name of the module that an import comes from, when the module is a file of the
/// project: the path of the file (ADR 0146). The import then widens what its file sees by that
/// module, as an import of a namespace does. `None` for every other occurrence.
fn imported_module(ctx: &SymbolContext<'_>, occurrence: &Occurrence<'_>) -> Option<String> {
    let module = occurrence.module.as_deref()?;
    let rules = ctx.pack.module_paths.as_ref()?;
    let file = ctx
        .modules
        .resolve(rules, ctx.root, (ctx.path.as_str(), module))?;
    Some(file.replace(PATH_SEPARATOR_TEXT, ctx.pack.separator.as_str()))
}

/// The receiver of a name in a path that is read from the class of a markup file (ADR 0284).
fn page_receiver(ctx: &SymbolContext<'_>, occurrence: &Occurrence<'_>) -> Option<Receiver> {
    let names: Result<Vec<QualifiedName>, _> = occurrence
        .page
        .as_ref()?
        .iter()
        .map(|name| QualifiedName::new(ctx.pack.fold_name(name).as_ref()))
        .collect();
    names.ok().map(Receiver::Page)
}

/// The receiver of a name in markup that is written behind a namespace of its file (ADR 0306).
fn namespace_receiver(occurrence: &Occurrence<'_>) -> Option<Receiver> {
    let namespace = occurrence.namespace.as_deref()?;
    QualifiedName::new(namespace).ok().map(Receiver::Namespace)
}

/// The receiver of a name without one: where members need their receiver, a name inside a
/// function is not a member of the enclosing type.
fn free_receiver(
    ctx: &SymbolContext<'_>,
    container: SymbolKind,
    kind: ReferenceKind,
) -> Option<Receiver> {
    let callable = matches!(
        container,
        SymbolKind::Method | SymbolKind::Function | SymbolKind::Constructor | SymbolKind::Property
    );
    // An override names the member of a base type, an import or a base list names no member.
    let used = matches!(
        kind,
        ReferenceKind::Read | ReferenceKind::Write | ReferenceKind::Call
    );
    (callable && used && !ctx.pack.bare_names_reach_members).then_some(Receiver::Free)
}

/// The declaration that a match makes of `node`, with what the syntax says about its type.
fn raw_declaration(
    ctx: &SymbolContext<'_>,
    roles: &Roles<'_>,
    (node, local): (Node<'_>, bool),
) -> RawDeclaration {
    let named =
        |role: Option<Node<'_>>| role.map(|node| declared_name(ctx, text_of(node, ctx.source)));
    RawDeclaration {
        name: declared_name(ctx, text_of(node, ctx.source)),
        declared_type: named(roles.declared_type),
        declared_call: named(roles.declared_call),
        declared_element: named(roles.declared_element),
        element_of: named(roles.element_of),
        at: node.start_byte(),
        visible_from: visible_from(node),
        local,
    }
}

/// A receiver name that is declared counts through its declared type, or through the callable
/// whose result it holds (ADR 0231); an undeclared one by its name. A declared type that is a
/// type parameter counts through its constraint (ADR 0243): one constraint gives that type,
/// several give no type.
fn declared_receiver(
    name: &str,
    declared: Option<Declared<'_>>,
    scopes: &Scopes,
) -> Option<Receiver> {
    let Some(declared) = declared else {
        return QualifiedName::new(name).ok().map(Receiver::Named);
    };
    let typed = declared
        .type_name
        .map(|text| match scopes.bound_of(text, declared.at) {
            Bounded::No => text,
            Bounded::By(bound) => bound,
            Bounded::Several => <&str>::default(),
        });
    let receiver = typed
        .and_then(|text| QualifiedName::new(text).ok())
        .map(Receiver::Typed)
        .or_else(|| {
            declared
                .call
                .filter(|_| typed.is_none())
                .and_then(|text| QualifiedName::new(text).ok())
                .map(Receiver::Call)
        });
    Some(receiver.unwrap_or(Receiver::Unknown))
}

/// The receiver as the resolver gets it: a variable counts through its declared type.
fn receiver_of(
    seen: &Seen,
    scopes: &Scopes,
    receivers: &HashMap<Range<usize>, Seen>,
) -> Option<Receiver> {
    match seen {
        Seen::Own => Some(Receiver::Own),
        Seen::Base => Some(Receiver::Base),
        Seen::Root(name) => QualifiedName::new(name).ok().map(Receiver::Root),
        Seen::Call(..) => call_receiver(seen, receivers),
        Seen::Other => Some(Receiver::Unknown),
        Seen::Type(name) => QualifiedName::new(name).ok().map(Receiver::Typed),
        Seen::Member(name, at) => declared_receiver(name, scopes.find_member(name, *at), scopes),
        Seen::Name(name, at) => declared_receiver(name, scopes.find(name, *at), scopes),
    }
}

/// The receiver that a call result is: one call, or a chain of them (ADR 0242). The call in front
/// of a call is the receiver that the query saw for the name of the inner call.
fn call_receiver(seen: &Seen, receivers: &HashMap<Range<usize>, Seen>) -> Option<Receiver> {
    let mut names = Vec::new();
    let mut current = Some(seen);
    while let Some(Seen::Call(name, range)) = current {
        names.push(QualifiedName::new(name).ok()?);
        current = receivers.get(range);
    }
    names.reverse();
    match names.len() {
        0 => None,
        1 => names.pop().map(Receiver::Call),
        _ => Some(Receiver::Chain(names)),
    }
}
