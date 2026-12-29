//! The resolution steps of blueprint 9.2 for one pending name.

use std::borrow::Cow;
use std::collections::HashSet;
use std::sync::PoisonError;

use codeskimr_domain::{
    CallForm, Confidence, FileId, QualifiedName, ReferenceKind, Symbol, SymbolId, SymbolKind,
};

use super::consts::{NAME_JOINER, PACKAGE_PATH_SEPARATOR};
use super::context::Context;
use super::generics::may_be_type_parameter;
use super::kinds::{
    CALLABLES, OVERRIDABLE, RESULTS, TYPES, VALUES, candidates, is_contract, is_overridable,
    is_type, reported,
};
use crate::ports::{PendingReference, Receiver};

/// One symbol that a pending name resolves to.
#[derive(Debug, Clone, Copy)]
pub struct Hit {
    /// The target.
    pub to: SymbolId,
    /// The kind the reference is reported as.
    pub kind: ReferenceKind,
    /// How sure the resolution is.
    pub confidence: Confidence,
}

/// The hits of one occurrence and whether the occurrence was given up for having too many.
#[derive(Debug, Default)]
pub struct Lookup {
    /// The hits; none if the occurrence was given up.
    pub hits: Vec<Hit>,
    /// The bare name reached more symbols than the limit and nothing narrowed it down (ADR 0084).
    pub given_up: bool,
}

impl Lookup {
    const fn of(hits: Vec<Hit>) -> Self {
        Self {
            hits,
            given_up: false,
        }
    }

    const fn given_up() -> Self {
        Self {
            hits: Vec::new(),
            given_up: true,
        }
    }
}

/// Candidates of one step and whether they come from the last resort.
struct Found<'a> {
    symbols: Vec<&'a Symbol>,
    /// Step 5: the name matched without any scope or type telling it apart.
    global: bool,
}

impl<'a> Found<'a> {
    const fn near(symbols: Vec<&'a Symbol>) -> Self {
        Self {
            symbols,
            global: false,
        }
    }
}

impl<'a> Context<'a> {
    /// Resolves one occurrence. Names that match nothing give no hit.
    pub fn lookup(&self, occurrence: &PendingReference) -> Lookup {
        if occurrence.kind == ReferenceKind::Import {
            return Lookup::of(self.exact(occurrence));
        }
        if occurrence.kind == ReferenceKind::TypeUse && occurrence.receiver == Some(Receiver::Own) {
            return Lookup::of(self.own_type_hit(occurrence));
        }
        let receiver = self.receiver_types(occurrence);
        let groups = candidates(occurrence.kind);
        let in_module = matches!(occurrence.receiver, Some(Receiver::Namespace(_)));
        for (index, kinds) in groups.iter().enumerate() {
            let kinds = reachable_kinds(kinds, in_module);
            let mut found = self.search(occurrence, receiver.as_deref(), &kinds);
            let before = found.symbols.len();
            self.drop_unmeant(occurrence, &mut found);
            Self::keep_in_namespace(occurrence, &mut found);
            Self::keep_fitting_overloads(occurrence, &mut found.symbols);
            Self::keep_fitting_generics(occurrence, &mut found.symbols);
            if before > 0 && found.symbols.is_empty() {
                // The occurrence is the declaration itself: no use, and no other symbol of the name.
                return Lookup::default();
            }
            let later = groups.get(index + 1..).unwrap_or_default();
            if found.global
                && !found.symbols.is_empty()
                && !self.has_unknown_receiver(occurrence)
                && self.is_nearer_later(occurrence, receiver.as_deref(), later)
            {
                // A name that a scope of the occurrence declares (a component of the same file)
                // wins over a symbol of a preferred kind that only the bare name reaches.
                continue;
            }
            if found.global && found.symbols.len() > self.max_candidates {
                // The name alone reaches too many symbols to say anything about one of them.
                return Lookup::given_up();
            }
            if !found.symbols.is_empty() {
                return Lookup::of(self.hits(occurrence, found));
            }
        }
        Lookup::default()
    }

    /// For a name written behind a namespace (ADR 0306): the symbols declared directly in that
    /// namespace, if there are any, else the members of types declared directly in it. The namespace tells the symbol apart from the bare name, so
    /// one of them is no last resort any more. Where none is declared there, nothing is dropped:
    /// the namespace may be of a library or the symbol of a kind or place the names do not show.
    fn keep_in_namespace(occurrence: &PendingReference, found: &mut Found<'a>) {
        let Some(Receiver::Namespace(namespace)) = &occurrence.receiver else {
            return;
        };
        let direct =
            |symbol: &&'a Symbol| symbol.qualified_name.enclosing() == Some(namespace.as_str());
        let mut inside: Vec<&'a Symbol> = found.symbols.iter().copied().filter(direct).collect();
        if inside.is_empty() {
            inside = found
                .symbols
                .iter()
                .copied()
                .filter(|symbol| Self::member_of_type_in(symbol, namespace.as_str()))
                .collect();
        }
        if !inside.is_empty() {
            found.symbols = inside;
            found.global = false;
        }
    }

    /// Whether `symbol` is a member of a type that is declared directly in `namespace`
    /// (`local:Panel.Spacing` names the property of the `Panel` of the namespace of `local`).
    fn member_of_type_in(symbol: &Symbol, namespace: &str) -> bool {
        symbol.parent.is_some()
            && symbol
                .qualified_name
                .enclosing()
                .and_then(|holder| holder.rsplit_once(codeskimr_domain::NAME_SEPARATOR))
                .is_some_and(|(outer, _)| outer == namespace)
    }

    /// Takes out of `found` the symbol that the occurrence declares itself and, for a member of a
    /// receiver of unknown type, the symbols of tests and examples when the occurrence is in code
    /// (ADR 0301). If nothing is left of what the name matched, no other kind of symbol is tried.
    fn drop_unmeant(&self, occurrence: &PendingReference, found: &mut Found<'a>) {
        found
            .symbols
            .retain(|symbol| !Self::is_declared_at(occurrence, symbol));
        if found.global && self.has_unknown_receiver(occurrence) {
            found
                .symbols
                .retain(|symbol| self.may_mean(occurrence.file, symbol.file));
            if self.has_reached_members(occurrence.file) {
                let reached: Vec<&Symbol> = found
                    .symbols
                    .iter()
                    .copied()
                    .filter(|symbol| self.reaches(occurrence.file, symbol))
                    .collect();
                if !reached.is_empty() {
                    found.symbols = reached;
                }
            }
        }
    }

    fn reaches(&self, file: FileId, symbol: &Symbol) -> bool {
        if symbol.file == file {
            return true;
        }
        let Some(names) = self.imports.get(&file) else {
            return false;
        };
        let mut at = symbol.parent;
        while let Some(parent) = at.and_then(|id| self.table.get(id)) {
            if names.contains(parent.qualified_name.as_str()) {
                return true;
            }
            at = parent.parent;
        }
        false
    }

    /// A type use that the pack marked as the enclosing object itself (`Self` in Rust) names the
    /// type that holds the occurrence, whatever it is called.
    fn own_type_hit(&self, occurrence: &PendingReference) -> Vec<Hit> {
        self.enclosing_type(occurrence.from)
            .and_then(|own| self.table.get(own))
            .map(|symbol| Hit {
                to: symbol.id,
                kind: reported(occurrence.kind, symbol.kind),
                confidence: Confidence::Certain,
            })
            .into_iter()
            .collect()
    }

    /// Drops the candidates that a call cannot reach because of its number of arguments (ADR 0191).
    /// Only a call whose pack counted its arguments, and only a candidate that has a known range,
    /// is judged; if that would drop every candidate, none is dropped.
    fn keep_fitting_overloads(occurrence: &PendingReference, symbols: &mut Vec<&'a Symbol>) {
        let (ReferenceKind::Call, Some(given)) = (occurrence.kind, occurrence.arguments) else {
            return;
        };
        if symbols.iter().all(|symbol| !accepts(symbol, given)) {
            return;
        }
        symbols.retain(|symbol| accepts(symbol, given));
    }

    /// Drops the types that a name cannot mean because of its number of type arguments
    /// (ADR 0274): `Result<T>` is not the type `Result`, and `Result` is not `Result<T>`. Only a
    /// name whose pack counted its type arguments, and only a type that has a known number of type
    /// parameters, is judged; if that would drop every candidate, none is dropped.
    fn keep_fitting_generics(occurrence: &PendingReference, symbols: &mut Vec<&'a Symbol>) {
        let Some(given) = occurrence.type_arguments else {
            return;
        };
        if symbols.iter().all(|symbol| !takes(symbol, given)) {
            return;
        }
        symbols.retain(|symbol| takes(symbol, given));
    }

    /// The candidates of one group of kinds: members of the receiver types, the last resort for a
    /// receiver of unknown type, or what the scopes and imports reach.
    fn search(
        &self,
        occurrence: &PendingReference,
        receiver: Option<&[SymbolId]>,
        kinds: &[SymbolKind],
    ) -> Found<'a> {
        let mut named = self.named_of(occurrence.file, occurrence.target.as_str(), kinds);
        if occurrence.receiver == Some(Receiver::Free) {
            // A member needs its receiver here: a bare name is never one.
            named.retain(|symbol| !self.is_member(symbol));
        }
        match receiver {
            Some(types) => {
                let found = self.in_types(types, &named);
                if found.symbols.is_empty() {
                    Self::extensions(&named)
                } else {
                    found
                }
            }
            None if self.has_unknown_receiver(occurrence) => Self::unknown(&named),
            None => self
                .page_members(occurrence, &named)
                .or_else(|| self.declared_in_qualifier(occurrence, &named))
                .unwrap_or_else(|| self.in_scope(occurrence.from, occurrence.file, &named)),
        }
    }

    /// A name read from the class of a markup page (ADR 0284): the members of that class, or of the
    /// type that the names in front of it lead to, if the class and every type on the way is known
    /// and one of them bears the name. `None` otherwise, so that the ordinary lookup decides.
    fn page_members(
        &self,
        occurrence: &PendingReference,
        named: &[&'a Symbol],
    ) -> Option<Found<'a>> {
        let Some(Receiver::Page(path)) = &occurrence.receiver else {
            return None;
        };
        let (class, steps) = path.split_first()?;
        let mut types = self.type_ids(occurrence, class.as_str());
        for step in steps {
            let candidates = self.result_candidates(occurrence.file, step.as_str());
            let members = self.in_types(&types, &candidates).symbols;
            types = self.result_types(occurrence, &members)?;
        }
        let inside = self.in_types(&types, named).symbols;
        (!inside.is_empty()).then(|| Found::near(inside))
    }

    /// A name written behind a module or namespace (`strategy::round_to_ten`,
    /// `report_service.count_by_unit`) is one that the qualifier declares directly. `None` if the
    /// occurrence has no such qualifier or the qualifier declares nothing of that name; the scopes
    /// and imports then decide.
    fn declared_in_qualifier(
        &self,
        occurrence: &PendingReference,
        named: &[&'a Symbol],
    ) -> Option<Found<'a>> {
        let Some(Receiver::Named(qualifier)) = &occurrence.receiver else {
            return None;
        };
        let owners: Vec<SymbolId> = self
            .table
            .named(qualifier.as_str())
            .iter()
            .filter(|symbol| matches!(symbol.kind, SymbolKind::Module | SymbolKind::Namespace))
            .map(|symbol| symbol.id)
            .collect();
        let inside: Vec<&'a Symbol> = named
            .iter()
            .copied()
            .filter(|symbol| symbol.parent.is_some_and(|parent| owners.contains(&parent)))
            .collect();
        (!inside.is_empty()).then(|| Found::near(inside))
    }

    /// Whether a later group of kinds has a candidate that a scope of the occurrence reaches.
    fn is_nearer_later(
        &self,
        occurrence: &PendingReference,
        receiver: Option<&[SymbolId]>,
        later: &[&[SymbolKind]],
    ) -> bool {
        later.iter().any(|kinds| {
            let found = self.search(occurrence, receiver, kinds);
            !found.global && !found.symbols.is_empty()
        })
    }

    /// Whether the occurrence is the name in the declaration of `symbol`: `name: str` in a class
    /// body writes nothing, it declares the field.
    fn is_declared_at(occurrence: &PendingReference, symbol: &Symbol) -> bool {
        occurrence.kind == ReferenceKind::Write
            && symbol.file == occurrence.file
            && symbol.span.start() == occurrence.span.start()
    }

    /// Whether the symbol is a member: declared directly in a type, or a method or constructor,
    /// which a pack may nest in a module (the `impl` of Rust stands for no symbol).
    fn is_member(&self, symbol: &Symbol) -> bool {
        matches!(symbol.kind, SymbolKind::Method | SymbolKind::Constructor)
            || symbol
                .parent
                .and_then(|parent| self.table.get(parent))
                .is_some_and(|parent| is_type(parent.kind))
    }

    /// An import: the name is a qualified name; if it is none, an import of a package of the
    /// workspace is looked up by the package and the last name (ADR 0297).
    fn exact(&self, occurrence: &PendingReference) -> Vec<Hit> {
        let found: Vec<&Symbol> = self
            .table
            .qualified(occurrence.target.as_str())
            .iter()
            .copied()
            .filter(|symbol| self.is_imported_by(occurrence, symbol))
            .collect();
        let found = if found.is_empty() {
            self.in_package(occurrence)
        } else {
            found
        };
        found
            .into_iter()
            .map(|symbol| Hit {
                to: symbol.id,
                kind: reported(occurrence.kind, symbol.kind),
                confidence: Confidence::Certain,
            })
            .collect()
    }

    /// Whether the import may name `symbol`: the kind fits and the file may see the symbol.
    fn is_imported_by(&self, occurrence: &PendingReference, symbol: &Symbol) -> bool {
        fits(occurrence.kind, symbol.kind) && self.is_reachable(occurrence.file, symbol.file)
    }

    /// The symbol that an import of a package of the workspace names (ADR 0297): the one
    /// declaration of the last name inside the package, whatever module it is declared in, so a
    /// re-export in the root of the package needs no rule. Nothing if there are several
    /// declarations of the name (the import stays a dependency on the package), or if the name is
    /// a member.
    fn in_package(&self, occurrence: &PendingReference) -> Vec<&'a Symbol> {
        let Some(Receiver::Root(root)) = &occurrence.receiver else {
            return Vec::new();
        };
        if !self.is_package(root.as_str()) {
            return Vec::new();
        }
        let inside = format!("{}{}", root.as_str(), PACKAGE_PATH_SEPARATOR);
        let found: Vec<&'a Symbol> = self
            .table
            .named(occurrence.target.as_str())
            .iter()
            .copied()
            .filter(|symbol| {
                symbol.qualified_name.as_str().starts_with(&inside)
                    && !self.is_member(symbol)
                    && self.is_imported_by(occurrence, symbol)
            })
            .collect();
        let one_name = found.first().is_some_and(|first| {
            found
                .iter()
                .all(|s| s.qualified_name == first.qualified_name)
        });
        if one_name { found } else { Vec::new() }
    }

    /// The symbols of that name and one of the kinds that a name written in `from` can reach.
    fn named_of(&self, from: FileId, name: &str, kinds: &[SymbolKind]) -> Vec<&'a Symbol> {
        let viewpoint = self.viewpoint(from);
        self.table
            .named(name)
            .iter()
            .copied()
            .filter(|symbol| kinds.contains(&symbol.kind) && self.sees(viewpoint, symbol.file))
            .collect()
    }

    /// Whether the receiver says nothing about the type of the target. A named receiver counts when
    /// it is a variable or a member: its members are not the names of the scope. A namespace or a
    /// module is no receiver of a member but a qualifier, which the scope and the imports resolve.
    fn has_unknown_receiver(&self, occurrence: &PendingReference) -> bool {
        match &occurrence.receiver {
            Some(Receiver::Unknown) => true,
            Some(Receiver::Call(_) | Receiver::Chain(_)) => {
                self.receiver_types(occurrence).is_none()
            }
            Some(Receiver::Named(name)) => !Self::has_qualifier(self.table.named(name.as_str())),
            _ => false,
        }
    }

    /// Whether one of the symbols is a namespace or a module, which qualifies a name.
    pub(super) fn has_qualifier(named: &[&Symbol]) -> bool {
        named
            .iter()
            .any(|symbol| matches!(symbol.kind, SymbolKind::Namespace | SymbolKind::Module))
    }

    /// The types in which a member must be found (step 3), or `None` if the syntax says nothing
    /// usable about the receiver. A receiver of a type outside the project gives an empty list,
    /// so its members are not mistaken for project symbols of the same name.
    fn receiver_types(&self, occurrence: &PendingReference) -> Option<Vec<SymbolId>> {
        match (&occurrence.receiver, occurrence.kind) {
            (Some(Receiver::Own), _) => self.enclosing_type(occurrence.from).map(|own| vec![own]),
            (Some(Receiver::Base), _) | (None, ReferenceKind::Override) => self
                .enclosing_type_of_member(occurrence.from)
                .map(|own| self.hierarchy.direct_bases_of(own)),
            (Some(Receiver::Typed(name)), _) => {
                self.typed_receiver_types(occurrence, name.as_str())
            }
            (Some(Receiver::Named(name)), _) => {
                self.named_receiver_types(occurrence, name.as_str())
            }
            (Some(Receiver::Call(name)), _) => self.call_result_types(occurrence, name.as_str()),
            (Some(Receiver::Chain(calls)), _) => self.chain_result_types(occurrence, calls),
            (
                Some(
                    Receiver::Unknown
                    | Receiver::Free
                    | Receiver::Root(_)
                    | Receiver::Page(_)
                    | Receiver::Namespace(_),
                )
                | None,
                _,
            ) => None,
        }
    }

    /// The type that a call result has (ADR 0231): the callables of that name that the occurrence
    /// reaches must all report the same return type, and that type must be a type of the project
    /// that the occurrence sees. In every other case nothing is known about the receiver.
    fn call_result_types(
        &self,
        occurrence: &PendingReference,
        callee: &str,
    ) -> Option<Vec<SymbolId>> {
        let callables = self.result_candidates(occurrence.file, callee);
        self.result_types(occurrence, &callables)
    }

    /// The type that a chain of calls ends in (ADR 0242): the first call is looked up by its name
    /// as a single call is; each later one among the members of the type of the call before it.
    /// A type outside the project ends the chain: what its members return is not known.
    fn chain_result_types(
        &self,
        occurrence: &PendingReference,
        calls: &[QualifiedName],
    ) -> Option<Vec<SymbolId>> {
        let (first, later) = calls.split_first()?;
        let mut types = self.call_result_types(occurrence, first.as_str())?;
        for call in later {
            if types.is_empty() {
                return None;
            }
            let named = self.result_candidates(occurrence.file, call.as_str());
            let members = self.in_types(&types, &named).symbols;
            types = self.result_types(occurrence, &members)?;
        }
        Some(types)
    }

    /// The callables, fields and properties of that name that the file reaches. A field or
    /// property without a declared type is left out: most packs report none, and such a symbol
    /// must not hide what the callables of that name say (ADR 0283).
    fn result_candidates(&self, file: FileId, name: &str) -> Vec<&'a Symbol> {
        let mut named = self.named_of(file, name, RESULTS);
        named.retain(|symbol| CALLABLES.contains(&symbol.kind) || symbol.return_type.is_some());
        named
    }

    /// The type that all of these callables return, if they agree.
    fn result_types(
        &self,
        occurrence: &PendingReference,
        callables: &[&Symbol],
    ) -> Option<Vec<SymbolId>> {
        let first = callables.first()?.return_type.as_deref()?;
        if callables
            .iter()
            .any(|symbol| symbol.return_type.as_deref() != Some(first))
        {
            return None;
        }
        let types = self.type_ids(occurrence, first);
        if !types.is_empty() {
            return Some(types);
        }
        // A type parameter is no outside type: what it stands for is not known (ADR 0286).
        if callables
            .iter()
            .any(|symbol| may_be_type_parameter(&self.table, symbol, first))
        {
            return None;
        }
        // A type that no symbol of the project bears is an outside type: its members are no
        // project symbols, as for a declared outside type. One that the project declares but the
        // occurrence does not see tells nothing.
        let declared = self
            .table
            .named(first)
            .iter()
            .any(|symbol| TYPES.contains(&symbol.kind));
        (!declared).then(Vec::new)
    }

    /// A receiver name that is a project type gives that type. One that is no project type and no
    /// value in reach is an outside type (`File.Exists`) or an outside variable: its members are
    /// not project symbols. A value of the project that the scope reaches, or a namespace, may be
    /// a variable of unknown type, which tells nothing.
    fn named_receiver_types(
        &self,
        occurrence: &PendingReference,
        name: &str,
    ) -> Option<Vec<SymbolId>> {
        let types = self.type_ids(occurrence, name);
        if !types.is_empty() {
            return Some(types);
        }
        if self.is_imported_from_outside(occurrence.file, name) {
            // The name stands for a type of a library, not for a value of the project.
            return Some(Vec::new());
        }
        let named = self.table.named(name);
        (!Self::has_qualifier(named) && !self.is_value_in_reach(occurrence, named)).then(Vec::new)
    }

    /// Whether one of the symbols is a value (field, property, ...) that the scopes of the
    /// occurrence reach, also in another part of a `partial` type that encloses it. A value of
    /// the same name in an unrelated type is not one: the name then stands for something outside
    /// the project.
    fn is_value_in_reach(&self, occurrence: &PendingReference, named: &[&'a Symbol]) -> bool {
        let values: Vec<&'a Symbol> = named
            .iter()
            .copied()
            .filter(|symbol| VALUES.contains(&symbol.kind))
            .collect();
        if values.is_empty() {
            return false;
        }
        if !self
            .in_scope(occurrence.from, occurrence.file, &values)
            .global
        {
            return true;
        }
        let owners: HashSet<&str> = self
            .table
            .ancestors(occurrence.from)
            .filter(|symbol| is_type(symbol.kind))
            .map(|symbol| symbol.qualified_name.as_str())
            .collect();
        values.iter().any(|value| {
            value
                .parent
                .and_then(|parent| self.table.get(parent))
                .is_some_and(|parent| owners.contains(parent.qualified_name.as_str()))
        })
    }

    /// The type that declares the member `from`, which may itself be a type (an associated type).
    fn enclosing_type_of_member(&self, from: SymbolId) -> Option<SymbolId> {
        self.table
            .ancestors(from)
            .skip(1)
            .find(|symbol| is_type(symbol.kind))
            .map(|symbol| symbol.id)
    }

    fn enclosing_type(&self, from: SymbolId) -> Option<SymbolId> {
        self.table
            .ancestors(from)
            .find(|symbol| is_type(symbol.kind))
            .map(|symbol| symbol.id)
    }

    /// The types of a declared type name. A name that no type of the project bears and that may be
    /// a type parameter of the code around stands for an unknown type (ADR 0293).
    fn typed_receiver_types(
        &self,
        occurrence: &PendingReference,
        name: &str,
    ) -> Option<Vec<SymbolId>> {
        let types = self.type_ids(occurrence, name);
        let from = self.table.get(occurrence.from)?;
        if types.is_empty() && may_be_type_parameter(&self.table, from, name) {
            return None;
        }
        Some(types)
    }

    fn type_ids(&self, occurrence: &PendingReference, name: &str) -> Vec<SymbolId> {
        let named = self.named_of(occurrence.file, name, TYPES);
        let found = self.in_scope(occurrence.from, occurrence.file, &named);
        if found.global && self.is_imported_from_outside(occurrence.file, name) {
            // Only the bare name reaches the type of the project, and the file imports that name
            // from a library: the type is the library's, whose members are not known.
            return Vec::new();
        }
        found.symbols.iter().map(|symbol| symbol.id).collect()
    }

    /// Whether `file` imports the bare `name` from outside the project (`use tree_sitter::Node`).
    fn is_imported_from_outside(&self, file: FileId, name: &str) -> bool {
        self.outside
            .get(&file)
            .is_some_and(|names| names.contains(name))
    }

    /// Members of `types` and their base types.
    fn in_types(&self, types: &[SymbolId], named: &[&'a Symbol]) -> Found<'a> {
        let mut found: Vec<&'a Symbol> = types
            .iter()
            .flat_map(|&root| self.nearest(root, named))
            .collect();
        found.sort_by_key(|symbol| symbol.id);
        found.dedup_by_key(|symbol| symbol.id);
        Found::near(found)
    }

    /// What a call on a receiver reaches when no member of its type has the name: the extension
    /// methods of that name (`text.Shout()`). Which of them fits the receiver is not read from the
    /// parameter type, so the hits are never more than `probable` (ADR 0191, amendment).
    fn extensions(named: &[&'a Symbol]) -> Found<'a> {
        Found {
            symbols: named
                .iter()
                .copied()
                .filter(|symbol| symbol.form == CallForm::Extension)
                .collect(),
            global: true,
        }
    }

    /// A member of a receiver of unknown type: the scopes of the enclosing symbols say nothing,
    /// so only the name is left. It is the last resort and never more than `probable`. Every
    /// candidate is kept, also if the owners have nothing to do with each other: level 1 never
    /// drops a match, the reference is marked unchecked instead (ADR 0033).
    fn unknown(named: &[&'a Symbol]) -> Found<'a> {
        Found {
            symbols: named.to_vec(),
            global: true,
        }
    }

    /// `named` without the symbols that a function or method declares inside its body: a bare name
    /// that no scope of the occurrence reaches is never one of those, they are seen from inside
    /// their function only (issue 2149). A member of an unknown receiver may well be one (a method
    /// of an object written inside a function), so this does not apply to it.
    fn without_locals(&self, named: &[&'a Symbol]) -> Vec<&'a Symbol> {
        named
            .iter()
            .copied()
            .filter(|symbol| !self.is_local(symbol))
            .collect()
    }

    /// Whether a function, a method or a constructor declares the symbol in its body.
    fn is_local(&self, symbol: &Symbol) -> bool {
        symbol
            .parent
            .and_then(|parent| self.table.get(parent))
            .is_some_and(|parent| CALLABLES.contains(&parent.kind))
    }

    /// The members of `root` or, if it has none of that name, of its nearest base type that has.
    fn nearest(&self, root: SymbolId, named: &[&'a Symbol]) -> Vec<&'a Symbol> {
        for id in self.hierarchy.closure(root) {
            let found: Vec<&'a Symbol> = named
                .iter()
                .copied()
                .filter(|symbol| {
                    symbol.parent == Some(id)
                        || self.is_written_apart(symbol, id)
                        || self.is_generated_for(symbol, id)
                })
                .collect();
            if !found.is_empty() {
                return found;
            }
        }
        Vec::new()
    }

    /// Whether `symbol` is a field that the build generates from a name in markup for the type
    /// `owner` (ADR 0294): its qualified name is `<type name>.<name>`.
    fn is_generated_for(&self, symbol: &Symbol, owner: SymbolId) -> bool {
        if !self.generated.contains(&symbol.id) {
            return false;
        }
        let Some(owner) = self.table.get(owner) else {
            return false;
        };
        symbol
            .qualified_name
            .as_str()
            .strip_suffix(symbol.name.as_str())
            .is_some_and(|rest| {
                rest.trim_end_matches(|c: char| !(c.is_alphanumeric() || c == NAME_JOINER))
                    == owner.name.as_str()
            })
    }

    /// Whether `symbol` is a member of the type `owner` that a block in another module declares
    /// (`impl Store { .. }` in a second file of a Rust crate): it is no child of the type, but its
    /// qualified name says it, `module::Store::name`.
    fn is_written_apart(&self, symbol: &Symbol, owner: SymbolId) -> bool {
        if !self.apart.contains(&symbol.id) {
            return false;
        }
        let (Some(owner), Some(parent)) = (
            self.table.get(owner),
            symbol.parent.and_then(|parent| self.table.get(parent)),
        ) else {
            return false;
        };
        symbol
            .qualified_name
            .as_str()
            .strip_prefix(parent.qualified_name.as_str())
            .and_then(|rest| rest.strip_suffix(symbol.name.as_str()))
            .is_some_and(|between| {
                between.trim_matches(|c: char| !(c.is_alphanumeric() || c == NAME_JOINER))
                    == owner.name.as_str()
            })
    }

    /// Steps 1, 2, 4 and 5 for a name without usable receiver: enclosing scopes from the inside
    /// out, then the imports of the file, then the name alone.
    fn in_scope(&self, from: SymbolId, file: FileId, named: &[&'a Symbol]) -> Found<'a> {
        for container in self.table.ancestors(from) {
            let found = self.visible_in(container, named);
            if !found.is_empty() {
                return Found::near(found);
            }
        }
        let imported: Vec<&'a Symbol> = named
            .iter()
            .copied()
            .filter(|symbol| self.is_imported(file, symbol))
            .collect();
        if !imported.is_empty() {
            return Found::near(imported);
        }
        if let [only] = named
            && self.has_global_names(file)
            && self.is_top_level(only)
        {
            // A flat namespace (ABAP): the one top-level declaration of the name is the target.
            return Found::near(vec![*only]);
        }
        Found {
            symbols: self.without_locals(named),
            global: true,
        }
    }

    /// Whether the symbol stands directly in the module of its file or has no parent.
    fn is_top_level(&self, symbol: &Symbol) -> bool {
        symbol.parent.is_none_or(|parent| {
            self.table.get(parent).is_some_and(|parent| {
                matches!(parent.kind, SymbolKind::Module | SymbolKind::Namespace)
            })
        })
    }

    fn visible_in(&self, container: &Symbol, named: &[&'a Symbol]) -> Vec<&'a Symbol> {
        if is_type(container.kind) {
            return self.nearest(container.id, named);
        }
        named
            .iter()
            .copied()
            .filter(|symbol| self.is_declared_in(container, symbol))
            .collect()
    }

    /// Whether `symbol` is a direct child of `container`, or of a namespace that encloses it.
    fn is_declared_in(&self, container: &Symbol, symbol: &Symbol) -> bool {
        let Some(parent) = symbol.parent.and_then(|id| self.table.get(id)) else {
            return false;
        };
        parent.id == container.id
            || (container.kind == SymbolKind::Namespace
                && parent.kind == SymbolKind::Namespace
                && encloses(
                    parent.qualified_name.as_str(),
                    container.qualified_name.as_str(),
                ))
    }

    fn is_imported(&self, file: FileId, symbol: &Symbol) -> bool {
        // A type that the file imports by its own qualified name (`import a.b.Store;`) is reached
        // by its bare name.
        if is_type(symbol.kind)
            && self
                .imports
                .get(&file)
                .is_some_and(|names| names.contains(symbol.qualified_name.as_str()))
        {
            return true;
        }
        let Some(parent) = symbol.parent.and_then(|id| self.table.get(id)) else {
            return false;
        };
        let imported = self
            .imports
            .get(&file)
            .is_some_and(|names| names.contains(parent.qualified_name.as_str()));
        // A namespace or module is imported as a whole; of an imported type only its static
        // members are reached by the bare name (`using static`, `import static`, ADR 0230).
        imported
            && (matches!(parent.kind, SymbolKind::Namespace | SymbolKind::Module)
                || (is_type(parent.kind) && symbol.is_static))
    }

    /// Turns candidates into hits. Several candidates, the last resort and a dispatch that can
    /// reach more targets than the written one make every hit probable (blueprint 9.2).
    fn hits(&self, occurrence: &PendingReference, found: Found<'a>) -> Vec<Hit> {
        let mut targets = found.symbols;
        // An override names its base member and `base.M()` is bound to that member: neither
        // reaches the members of subtypes.
        let others = if occurrence.kind == ReferenceKind::Override
            || occurrence.receiver == Some(Receiver::Base)
        {
            Vec::new()
        } else {
            self.dispatch_targets(&targets)
        };
        let probable = found.global
            || targets.len() > 1
            || !others.is_empty()
            || targets
                .iter()
                .any(|symbol| self.is_declared_by_contract(symbol));
        targets.extend(others);
        targets.sort_by_key(|symbol| symbol.id);
        targets.dedup_by_key(|symbol| symbol.id);
        let confidence = if probable {
            Confidence::Probable
        } else {
            Confidence::Certain
        };
        targets
            .into_iter()
            .map(|symbol| Hit {
                to: symbol.id,
                kind: reported(occurrence.kind, symbol.kind),
                confidence,
            })
            .collect()
    }

    /// Whether the symbol is a member of an interface or trait: a call of it is a dispatch.
    fn is_declared_by_contract(&self, symbol: &Symbol) -> bool {
        symbol
            .parent
            .and_then(|parent| self.table.get(parent))
            .is_some_and(|parent| is_contract(parent.kind))
    }

    /// The members of subtypes that replace or implement a member of `targets`: a call through
    /// a base type or an interface may end up in any of them.
    fn dispatch_targets(&self, targets: &[&'a Symbol]) -> Vec<&'a Symbol> {
        targets
            .iter()
            .filter(|member| is_overridable(member.kind))
            .flat_map(|member| self.replacements_of(member))
            .collect()
    }

    fn replacements_of(&self, member: &Symbol) -> Vec<&'a Symbol> {
        let known = self
            .replacements
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&member.id)
            .cloned();
        if let Some(known) = known {
            return known;
        }
        let found = self.find_replacements(member);
        self.replacements
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(member.id, found.clone());
        found
    }

    fn find_replacements(&self, member: &Symbol) -> Vec<&'a Symbol> {
        let Some(owner) = member.parent else {
            return Vec::new();
        };
        if !self.hierarchy.has_subtypes(owner) {
            return Vec::new();
        }
        let below: HashSet<SymbolId> = self.hierarchy.descendants_of(owner).into_iter().collect();
        self.named_of(member.file, member.name.as_str(), OVERRIDABLE)
            .into_iter()
            .filter(|symbol| symbol.kind == member.kind)
            .filter(|symbol| symbol.parent.is_some_and(|parent| below.contains(&parent)))
            .collect()
    }
}

/// Whether the group of kinds of this reference kind contains `kind`.
/// Whether a call with `given` arguments can reach the symbol: a symbol without a known range, or
/// that is no callable, is never ruled out (ADR 0191).
fn accepts(symbol: &Symbol, given: u16) -> bool {
    !symbol.kind.is_callable()
        || (symbol.min_arguments.is_none_or(|fewest| fewest <= given)
            && symbol.max_arguments.is_none_or(|most| given <= most))
}

/// Whether a name written with `given` type arguments can mean the symbol: a symbol that is no
/// type, or whose number of type parameters is not known, is never ruled out (ADR 0274).
fn takes(symbol: &Symbol, given: u16) -> bool {
    !symbol.kind.is_type()
        || symbol
            .type_parameters
            .is_none_or(|declared| declared == given)
}

fn fits(reference: ReferenceKind, kind: SymbolKind) -> bool {
    candidates(reference)
        .iter()
        .any(|group| group.contains(&kind))
}

/// Whether the namespace `outer` is `inner` or a part of its name in front of a separator.
fn encloses(outer: &str, inner: &str) -> bool {
    inner.strip_prefix(outer).is_some_and(|rest| {
        rest.chars()
            .next()
            .is_none_or(|next| !(next.is_alphanumeric() || next == NAME_JOINER))
    })
}

/// The kinds of a group that the occurrence can reach: the class of a CSS module only through its
/// module (`styles.card`, `composes … from`), never by its bare name, which every script of the
/// project could write for something else (ADR 0313).
fn reachable_kinds(kinds: &[SymbolKind], in_module: bool) -> Cow<'_, [SymbolKind]> {
    if in_module || !kinds.contains(&SymbolKind::CssClass) {
        return Cow::Borrowed(kinds);
    }
    Cow::Owned(
        kinds
            .iter()
            .copied()
            .filter(|kind| *kind != SymbolKind::CssClass)
            .collect(),
    )
}
