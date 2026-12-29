//! Named things in the code: classes, functions, fields and so on.

use crate::consts::{
    KIND_CLASS, KIND_CONSTANT, KIND_CONSTRUCTOR, KIND_CSS_CLASS, KIND_ENUM, KIND_ENUM_MEMBER,
    KIND_EVENT, KIND_FIELD, KIND_FUNCTION, KIND_INTERFACE, KIND_METHOD, KIND_MODULE,
    KIND_NAMESPACE, KIND_PARAMETER, KIND_PROPERTY, KIND_RECORD, KIND_STRUCT, KIND_TRAIT,
    KIND_TYPE_ALIAS, KIND_UNION, ORIGIN_INDEX, ORIGIN_SYNTAX, VISIBILITY_INTERNAL,
    VISIBILITY_PRIVATE, VISIBILITY_PROTECTED, VISIBILITY_PUBLIC,
};
use crate::file::FileId;
use crate::qualified_name::QualifiedName;
use crate::span::Span;
use crate::vocabulary::{id_type, labeled_enum, text_type};

id_type!(
    /// Identifies a symbol within a snapshot.
    SymbolId
);
text_type!(
    /// Simple name of a symbol.
    SymbolName
);

labeled_enum!(
    /// Language-neutral kind of a symbol. Language packs map their syntax onto these.
    SymbolKind {
        /// File-level container; free functions belong to it.
        Module => KIND_MODULE,
        /// Namespace or package.
        Namespace => KIND_NAMESPACE,
        /// Class.
        Class => KIND_CLASS,
        /// Interface.
        Interface => KIND_INTERFACE,
        /// Trait.
        Trait => KIND_TRAIT,
        /// Record.
        Record => KIND_RECORD,
        /// Struct.
        Struct => KIND_STRUCT,
        /// Enumeration.
        Enum => KIND_ENUM,
        /// Union.
        Union => KIND_UNION,
        /// Free function.
        Function => KIND_FUNCTION,
        /// Method of a type.
        Method => KIND_METHOD,
        /// Constructor.
        Constructor => KIND_CONSTRUCTOR,
        /// Property.
        Property => KIND_PROPERTY,
        /// Field.
        Field => KIND_FIELD,
        /// Constant.
        Constant => KIND_CONSTANT,
        /// Event.
        Event => KIND_EVENT,
        /// Member of an enumeration.
        EnumMember => KIND_ENUM_MEMBER,
        /// Parameter.
        Parameter => KIND_PARAMETER,
        /// Type alias.
        TypeAlias => KIND_TYPE_ALIAS,
        /// Class of a CSS module (ADR 0313).
        CssClass => KIND_CSS_CLASS,
    }
);

labeled_enum!(
    /// Who can see a symbol.
    Visibility {
        /// Visible everywhere.
        Public => VISIBILITY_PUBLIC,
        /// Visible in the type and its subtypes.
        Protected => VISIBILITY_PROTECTED,
        /// Visible in the same package or assembly.
        Internal => VISIBILITY_INTERNAL,
        /// Visible only in the declaring scope.
        Private => VISIBILITY_PRIVATE,
    }
);

labeled_enum!(
    /// Where a symbol comes from (ADR 0055).
    SymbolOrigin {
        /// Read from the syntax tree by level 1.
        Syntax => ORIGIN_SYNTAX,
        /// Created by level 2 from what an index defines and level 1 does not know.
        Index => ORIGIN_INDEX,
    }
);

impl SymbolKind {
    /// Whether the symbol has a body that is measured: function, method or constructor.
    #[must_use]
    pub const fn is_callable(self) -> bool {
        matches!(self, Self::Function | Self::Method | Self::Constructor)
    }

    /// Whether the symbol is a type that holds members.
    // codeskimr: allow CHK-102 lists the kinds that match, as every such predicate does
    #[must_use]
    pub const fn is_type(self) -> bool {
        matches!(
            self,
            Self::Class
                | Self::Interface
                | Self::Trait
                | Self::Record
                | Self::Struct
                | Self::Enum
                | Self::Union
        )
    }

    /// Whether the symbol has a text of its own, so that the parse stage takes a content hash of it
    /// (ADR 0068) and the AI can explain it (ADR 0228): a type and every member. A namespace has no hash of its own, it is derived from its children; a module (the
    /// whole file) and a parameter have none.
    #[must_use]
    pub const fn has_content_hash(self) -> bool {
        self.is_type()
            || self.is_callable()
            || matches!(
                self,
                Self::Property
                    | Self::Field
                    | Self::Constant
                    | Self::Event
                    | Self::EnumMember
                    | Self::TypeAlias
                    | Self::CssClass
            )
    }

    /// Whether the AI can explain the symbol (ADR 0228): the symbols with a text of their own, and
    /// a module or a namespace, which it explains from an overview of its children (ADR 0259).
    #[must_use]
    pub const fn is_explainable(self) -> bool {
        self.has_content_hash() || self.is_container()
    }

    /// Whether the symbol is a module or a namespace: it has no text of its own (ADR 0259).
    #[must_use]
    pub const fn is_container(self) -> bool {
        matches!(self, Self::Module | Self::Namespace)
    }

    /// Whether callables roll up into the symbol: a type, module or namespace (ADR 0015).
    #[must_use]
    pub const fn is_rollup_target(self) -> bool {
        self.is_type() || matches!(self, Self::Module | Self::Namespace)
    }
}

/// How the callable of a symbol is reached by a call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CallForm {
    /// Declared in a type or a module and reached by its name.
    #[default]
    Member,
    /// An extension method: also reached on a receiver of another type.
    Extension,
}

/// Anything with a name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Symbol {
    /// Identity.
    pub id: SymbolId,
    /// File that declares it.
    pub file: FileId,
    /// Kind.
    pub kind: SymbolKind,
    /// Simple name.
    pub name: SymbolName,
    /// Fully qualified name.
    pub qualified_name: QualifiedName,
    /// Enclosing symbol, absent for top-level modules.
    pub parent: Option<SymbolId>,
    /// Visibility; `None` where the language has no such concept or it is unknown.
    pub visibility: Option<Visibility>,
    /// Whether the symbol is static.
    pub is_static: bool,
    /// Declaration range.
    pub span: Span,
    /// Signature as written, if any.
    pub signature: Option<String>,
    /// Documentation comment, if any.
    pub doc: Option<String>,
    /// Who created the symbol; level 2 never changes a symbol of origin `Syntax`.
    pub origin: SymbolOrigin,
    /// Whether the pack found the symbol to be test code by what is written at it or around it
    /// (`#[test]`, `#[cfg(test)]`, ADR 0141), although its file is no test file. A symbol inside
    /// such a symbol has the mark too.
    pub is_test: bool,
    /// Whether the pack found the symbol to be an entry point that the runtime or a framework
    /// calls by name (`__post_init__`, `async_setup_entry`; ADR 0151), so that no usage in the
    /// code says nothing about it.
    pub is_entry: bool,
    /// The fewest arguments a call of a function, method or constructor can pass, as the pack
    /// computes it from the parameter list (ADR 0191); `None` if not known.
    pub min_arguments: Option<u16>,
    /// The most arguments such a call can pass; `None` if not known or without an upper limit
    /// (a variadic one).
    pub max_arguments: Option<u16>,
    /// How a call reaches the callable. An extension method is a static method whose first
    /// parameter is the receiver (`this string text` in C#): a call `value.Name()` that no member
    /// of the type of `value` answers reaches it (ADR 0191, amendment of 2026-12-07).
    pub form: CallForm,
    /// The simple name of the type a function, method or constructor returns, as its pack reads it
    /// from the declaration (ADR 0231); `None` if the pack reports none or the result has no single
    /// type name.
    pub return_type: Option<String>,
    /// The number of type parameters a type declares (`2` for `Pair<A, B>`, `0` for `Pair`), as
    /// its pack counts them (ADR 0274); `None` if the pack does not count them or the symbol is no
    /// type. Types of one name that differ in this number are different types.
    pub type_parameters: Option<u16>,
}

#[cfg(test)]
mod tests {
    use super::SymbolKind;

    #[test]
    fn the_ai_explains_bodies_types_declarations_and_containers_but_not_parameters() {
        for kind in [
            SymbolKind::Function,
            SymbolKind::Class,
            SymbolKind::Enum,
            SymbolKind::Field,
            SymbolKind::Property,
            SymbolKind::EnumMember,
            SymbolKind::TypeAlias,
            SymbolKind::CssClass,
            SymbolKind::Module,
            SymbolKind::Namespace,
        ] {
            assert!(kind.is_explainable(), "{kind:?}");
        }
        assert!(!SymbolKind::Parameter.is_explainable());
    }
}
