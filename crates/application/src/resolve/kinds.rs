//! Which symbol kinds a kind of occurrence can point to, best candidates first.

use codeskimr_domain::{ReferenceKind, SymbolKind};

/// Kinds that are types.
pub const TYPES: &[SymbolKind] = &[
    SymbolKind::Class,
    SymbolKind::Interface,
    SymbolKind::Trait,
    SymbolKind::Record,
    SymbolKind::Struct,
    SymbolKind::Enum,
    SymbolKind::Union,
    SymbolKind::TypeAlias,
];
/// Kinds of types that also exist as a value: a class, an enum, a struct can be named where a value
/// stands (`new Foo`, `Foo::new`, `<Foo />`).
const VALUE_TYPES: &[SymbolKind] = &[
    SymbolKind::Class,
    SymbolKind::Record,
    SymbolKind::Struct,
    SymbolKind::Enum,
    SymbolKind::Union,
];
/// Kinds of types that only exist for the type system: no value stands for them, so a name in a
/// value position reaches them only if nothing else of that name does (issue #611).
const TYPE_ONLY: &[SymbolKind] = &[
    SymbolKind::Interface,
    SymbolKind::Trait,
    SymbolKind::TypeAlias,
];
/// Kinds that can be called; they may report a return type (ADR 0231).
pub const CALLABLES: &[SymbolKind] = &[
    SymbolKind::Method,
    SymbolKind::Function,
    SymbolKind::Constructor,
];
/// Kinds that report a type for what they return or hold (ADR 0231, 0283): the receiver of a call
/// result or of a member in a chain is found among them.
pub const RESULTS: &[SymbolKind] = &[
    SymbolKind::Method,
    SymbolKind::Function,
    SymbolKind::Constructor,
    SymbolKind::Field,
    SymbolKind::Property,
];
/// Kinds that hold a value.
pub const VALUES: &[SymbolKind] = &[
    SymbolKind::Property,
    SymbolKind::Field,
    SymbolKind::Constant,
    SymbolKind::EnumMember,
    SymbolKind::Event,
    SymbolKind::CssClass,
];
/// Kinds of members that a subtype can replace; a call through the base may reach the subtype.
pub const OVERRIDABLE: &[SymbolKind] = &[
    SymbolKind::Method,
    SymbolKind::Property,
    SymbolKind::Event,
    // The associated type of a trait (`type Output;`) that an implementation fixes.
    SymbolKind::TypeAlias,
];
/// Kinds that an import names: a namespace or module, or a type (`import a.B`, `using static A.B`,
/// ADR 0230).
const NAMESPACES: &[SymbolKind] = &[SymbolKind::Namespace, SymbolKind::Module];
/// Kinds of types that only declare what implementers provide.
const CONTRACTS: &[SymbolKind] = &[SymbolKind::Interface, SymbolKind::Trait];

const CALL: &[&[SymbolKind]] = &[CALLABLES, VALUES];
const READ: &[&[SymbolKind]] = &[VALUES, VALUE_TYPES, CALLABLES, TYPE_ONLY];
const WRITE: &[&[SymbolKind]] = &[VALUES];
const TYPE_USE: &[&[SymbolKind]] = &[TYPES];
const OVERRIDE: &[&[SymbolKind]] = &[OVERRIDABLE];
const IMPORT: &[&[SymbolKind]] = &[NAMESPACES, TYPES];
const TEST: &[&[SymbolKind]] = &[CALLABLES, VALUES, TYPES];

/// The kinds an occurrence of `kind` can point to, in order of preference: a lookup tries the
/// first group completely before it looks at the next.
pub const fn candidates(kind: ReferenceKind) -> &'static [&'static [SymbolKind]] {
    match kind {
        ReferenceKind::Call => CALL,
        ReferenceKind::Read => READ,
        ReferenceKind::Write => WRITE,
        ReferenceKind::TypeUse | ReferenceKind::Inherit | ReferenceKind::Implement => TYPE_USE,
        ReferenceKind::Override => OVERRIDE,
        ReferenceKind::Import => IMPORT,
        ReferenceKind::Test => TEST,
    }
}

/// Whether the kind is a type.
pub fn is_type(kind: SymbolKind) -> bool {
    TYPES.contains(&kind)
}

/// Whether the kind only declares members that implementers provide.
pub fn is_contract(kind: SymbolKind) -> bool {
    CONTRACTS.contains(&kind)
}

/// Whether a subtype can replace members of this kind.
pub fn is_overridable(kind: SymbolKind) -> bool {
    OVERRIDABLE.contains(&kind)
}

/// The kind of a use in a test file: a call, read, write or type use is a `test` reference. Imports
/// and base types keep their kind, because they decide what a file sees and what a type inherits.
pub const fn in_test(kind: ReferenceKind) -> ReferenceKind {
    match kind {
        ReferenceKind::Call
        | ReferenceKind::Read
        | ReferenceKind::Write
        | ReferenceKind::TypeUse => ReferenceKind::Test,
        other => other,
    }
}

/// The kind a reference is reported as once its target is known: a name in a value position that
/// turns out to be a type is a type use, and a base type that is an interface is implemented.
pub fn reported(kind: ReferenceKind, target: SymbolKind) -> ReferenceKind {
    match kind {
        ReferenceKind::Read if is_type(target) => ReferenceKind::TypeUse,
        ReferenceKind::Inherit if is_contract(target) => ReferenceKind::Implement,
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::{VALUES, candidates};
    use codeskimr_domain::{ReferenceKind, SymbolKind};

    #[test]
    fn a_read_can_reach_the_class_of_a_css_module() {
        // `styles.ask` is a read of a name (ADR 0313): the values come first, and a class is one.
        assert!(VALUES.contains(&SymbolKind::CssClass));
        assert!(candidates(ReferenceKind::Read)[0].contains(&SymbolKind::CssClass));
    }
}
