//! Names declared in a file and the scopes they are visible in (blueprint 9.2, steps 1 and 3).
//!
//! A local variable or parameter hides a member of the same name, so an occurrence of it is not a
//! reference to a symbol. A declared type tells which type a receiver has.

use std::collections::HashMap;
use std::ops::Range;

/// A declaration as the query found it, before its scope is known.
#[derive(Debug, Clone)]
pub struct RawDeclaration {
    /// The declared name.
    pub name: String,
    /// The type named in the declaration, if the syntax names one.
    pub declared_type: Option<String>,
    /// The callable whose call result initialises it, if the syntax says so (ADR 0231).
    pub declared_call: Option<String>,
    /// The type of the elements, if the declared type holds several (`Entry` in `List<Entry>`).
    pub declared_element: Option<String>,
    /// The variable whose element type this one takes (`foreach`, lambda parameter; ADR 0293).
    pub element_of: Option<String>,
    /// Byte offset of the name.
    pub at: usize,
    /// Byte offset from which a local variable is visible: where its initial value ends, so the
    /// value of `let a = a();` still means the outer `a`.
    pub visible_from: usize,
    /// Whether it is a local variable or parameter (it hides members) and not a field.
    pub local: bool,
}

/// A constraint of a type parameter as the query found it (ADR 0243).
#[derive(Debug, Clone)]
pub struct RawBound {
    /// The type parameter.
    pub name: String,
    /// The type that bounds it.
    pub bound: String,
    /// Byte offset of the type parameter in its constraint.
    pub at: usize,
}

/// What the constraints say about a type name used as a declared type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bounded<'a> {
    /// The name is no type parameter with a constraint.
    No,
    /// A type parameter with one constraint: its members are those of that type.
    By(&'a str),
    /// A type parameter with several constraints: the type of its members is not one type.
    Several,
}

/// A type parameter constraint and the scope that declares the parameter.
#[derive(Debug, Clone)]
struct Bound {
    raw: RawBound,
    scope: Range<usize>,
}

/// A name visible in a scope.
#[derive(Debug, Clone)]
struct Declaration {
    raw: RawDeclaration,
    scope: Range<usize>,
}

/// What a lookup of a name found.
#[derive(Debug, Clone, Copy)]
pub struct Declared<'a> {
    /// The declared type, if the syntax names one.
    pub type_name: Option<&'a str>,
    /// The callable whose call result it holds, if the syntax names one (ADR 0231).
    pub call: Option<&'a str>,
    /// The type of its elements, if the declared type holds several (ADR 0293).
    pub element: Option<&'a str>,
    /// Whether the name is a local variable or parameter.
    pub local: bool,
    /// Byte offset of the declared name.
    pub at: usize,
}

/// All declarations of a file with their scopes.
#[derive(Debug, Default)]
pub struct Scopes {
    declarations: Vec<Declaration>,
    bounds: Vec<Bound>,
}

impl Scopes {
    /// Places every declaration in the smallest scope that contains it. A declaration that the
    /// query found several times, with and without a type, keeps the type.
    #[must_use]
    pub fn new(scopes: &[Range<usize>], raw: Vec<RawDeclaration>, bounds: Vec<RawBound>) -> Self {
        let mut unique: HashMap<usize, RawDeclaration> = HashMap::new();
        for declaration in raw {
            let kept = unique
                .entry(declaration.at)
                .or_insert_with(|| declaration.clone());
            if kept.declared_type.is_none() {
                kept.declared_type = declaration.declared_type;
            }
            if kept.declared_call.is_none() {
                kept.declared_call = declaration.declared_call;
            }
            if kept.declared_element.is_none() {
                kept.declared_element = declaration.declared_element;
            }
            if kept.element_of.is_none() {
                kept.element_of = declaration.element_of;
            }
        }
        let declarations = unique
            .into_values()
            .filter_map(|raw| {
                let scope = innermost(scopes, raw.at)?;
                Some(Declaration { raw, scope })
            })
            .collect();
        let bounds = bounds
            .into_iter()
            .filter_map(|raw| {
                let scope = innermost(scopes, raw.at)?;
                Some(Bound { raw, scope })
            })
            .collect();
        Self {
            declarations,
            bounds,
        }
    }

    /// What the constraints of the type parameter `name` say at byte offset `at` (ADR 0243): the
    /// innermost scope around `at` that declares a parameter of that name decides.
    #[must_use]
    pub fn bound_of(&self, name: &str, at: usize) -> Bounded<'_> {
        let Some(scope) = self
            .bounds
            .iter()
            .filter(|found| found.raw.name == name && found.scope.contains(&at))
            .map(|found| &found.scope)
            .min_by_key(|scope| scope.len())
        else {
            return Bounded::No;
        };
        let mut types: Vec<&str> = self
            .bounds
            .iter()
            .filter(|found| found.raw.name == name && found.scope == *scope)
            .map(|found| found.raw.bound.as_str())
            .collect();
        types.sort_unstable();
        types.dedup();
        match types.as_slice() {
            [only] => Bounded::By(only),
            _ => Bounded::Several,
        }
    }

    /// The declaration that `name` at byte offset `at` refers to: the innermost scope wins, and a
    /// local variable counts only after its declaration.
    #[must_use]
    pub fn find(&self, name: &str, at: usize) -> Option<Declared<'_>> {
        self.innermost_match(name, at, |found| {
            !found.raw.local || found.raw.visible_from <= at
        })
    }

    /// Like [`Scopes::find`], but only a field or property: `this.name` never means a local.
    #[must_use]
    pub fn find_member(&self, name: &str, at: usize) -> Option<Declared<'_>> {
        self.innermost_match(name, at, |found| !found.raw.local)
    }

    /// The declaration called `name` whose scope contains `at` and that passes `accept`; the
    /// innermost scope wins, and within it the latest declaration.
    fn innermost_match(
        &self,
        name: &str,
        at: usize,
        accept: impl Fn(&Declaration) -> bool,
    ) -> Option<Declared<'_>> {
        self.declarations
            .iter()
            .filter(|found| found.raw.name == name && found.scope.contains(&at) && accept(found))
            .min_by_key(|found| (found.scope.len(), usize::MAX - found.raw.at))
            .map(|found| Declared {
                type_name: found
                    .raw
                    .declared_type
                    .as_deref()
                    .or_else(|| self.element_type_of(&found.raw)),
                call: found.raw.declared_call.as_deref(),
                element: found.raw.declared_element.as_deref(),
                local: found.raw.local,
                at: found.raw.at,
            })
    }

    /// The type that a local takes from the elements of the variable it names (`foreach`, a lambda
    /// given to a method of that variable): the element type of the declaration that variable has
    /// where the local is declared (ADR 0293).
    fn element_type_of(&self, local: &RawDeclaration) -> Option<&str> {
        let source = local.element_of.as_deref()?;
        self.find(source, local.at)?.element
    }
}

fn innermost(scopes: &[Range<usize>], at: usize) -> Option<Range<usize>> {
    scopes
        .iter()
        .filter(|scope| scope.contains(&at))
        .min_by_key(|scope| scope.len())
        .cloned()
}
