// Generated from the [detect] tables of patterns/*.toml by tools/codegen. Do not edit.

use crate::pattern_rule::{PatternRule, PatternShape};
use crate::symbol::SymbolKind;

/// The rules of every pattern that has a lesson, in the order of the lesson files.
#[rustfmt::skip]
pub static PATTERN_RULES: [PatternRule; 16] = [
    PatternRule { id: "abstract-factory", shape: PatternShape::OverrideFamily, base_kinds: &[SymbolKind::Interface, SymbolKind::Trait, SymbolKind::Class], min_variants: 2, type_hints: &["*AbstractFactory", "*Kit", "*Toolkit"], member_hints: &["create*", "make*", "new*"], measured: false, hint_required: false },
    PatternRule { id: "adapter", shape: PatternShape::Delegator, base_kinds: &[SymbolKind::Interface, SymbolKind::Trait, SymbolKind::Class], min_variants: 1, type_hints: &["*Adapter", "*Adaptor"], member_hints: &[], measured: false, hint_required: false },
    PatternRule { id: "builder", shape: PatternShape::NamedType, base_kinds: &[SymbolKind::Class, SymbolKind::Struct, SymbolKind::Interface, SymbolKind::Trait, SymbolKind::Record], min_variants: 1, type_hints: &["*Builder"], member_hints: &["build", "build*"], measured: false, hint_required: false },
    PatternRule { id: "command", shape: PatternShape::Family, base_kinds: &[SymbolKind::Interface, SymbolKind::Trait, SymbolKind::Class], min_variants: 2, type_hints: &["*Command"], member_hints: &["execute*", "run*", "invoke*", "press*", "click*"], measured: false, hint_required: true },
    PatternRule { id: "composite", shape: PatternShape::Wrapper, base_kinds: &[SymbolKind::Interface, SymbolKind::Trait, SymbolKind::Class], min_variants: 1, type_hints: &["*Composite", "*Group", "*Folder", "*Directory"], member_hints: &[], measured: false, hint_required: true },
    PatternRule { id: "decorator", shape: PatternShape::Wrapper, base_kinds: &[SymbolKind::Interface, SymbolKind::Trait, SymbolKind::Class], min_variants: 1, type_hints: &["*Decorator", "*Wrapper"], member_hints: &[], measured: true, hint_required: false },
    PatternRule { id: "facade", shape: PatternShape::Hub, base_kinds: &[SymbolKind::Class, SymbolKind::Struct, SymbolKind::Record], min_variants: 2, type_hints: &["*Facade", "*Gateway"], member_hints: &[], measured: false, hint_required: false },
    PatternRule { id: "factory-method", shape: PatternShape::OverrideFamily, base_kinds: &[SymbolKind::Class, SymbolKind::Interface], min_variants: 2, type_hints: &["*Creator", "*Factory"], member_hints: &["create*", "make*", "build*"], measured: true, hint_required: false },
    PatternRule { id: "iterator", shape: PatternShape::OverrideFamily, base_kinds: &[SymbolKind::Interface, SymbolKind::Trait, SymbolKind::Class], min_variants: 1, type_hints: &["*Iterator", "*Cursor"], member_hints: &["next*", "has*next*", "move*next*"], measured: false, hint_required: true },
    PatternRule { id: "observer", shape: PatternShape::Family, base_kinds: &[SymbolKind::Interface, SymbolKind::Trait, SymbolKind::Class], min_variants: 2, type_hints: &["*Observer", "*Listener", "*Subscriber"], member_hints: &["subscribe*", "attach*", "register*", "add*listener*", "add*observer*", "add*subscriber*"], measured: false, hint_required: false },
    PatternRule { id: "prototype", shape: PatternShape::OverrideFamily, base_kinds: &[SymbolKind::Interface, SymbolKind::Trait, SymbolKind::Class], min_variants: 2, type_hints: &["*Prototype", "*Cloneable"], member_hints: &["clone*", "copy*"], measured: false, hint_required: false },
    PatternRule { id: "proxy", shape: PatternShape::Delegator, base_kinds: &[SymbolKind::Interface, SymbolKind::Trait, SymbolKind::Class], min_variants: 1, type_hints: &["*Proxy", "Lazy*", "*Guard"], member_hints: &[], measured: false, hint_required: false },
    PatternRule { id: "singleton", shape: PatternShape::SingleInstance, base_kinds: &[SymbolKind::Class, SymbolKind::Struct], min_variants: 1, type_hints: &["*Singleton", "*Registry"], member_hints: &["*instance", "shared"], measured: false, hint_required: false },
    PatternRule { id: "state", shape: PatternShape::Family, base_kinds: &[SymbolKind::Interface, SymbolKind::Trait, SymbolKind::Class], min_variants: 2, type_hints: &["*State"], member_hints: &["set*state*", "change*", "transition*", "press*", "handle*"], measured: false, hint_required: true },
    PatternRule { id: "strategy", shape: PatternShape::Family, base_kinds: &[SymbolKind::Interface, SymbolKind::Trait, SymbolKind::Class], min_variants: 2, type_hints: &["*Strategy", "*Policy"], member_hints: &[], measured: false, hint_required: false },
    PatternRule { id: "template-method", shape: PatternShape::OverrideFamily, base_kinds: &[SymbolKind::Interface, SymbolKind::Trait, SymbolKind::Class], min_variants: 1, type_hints: &["*Template", "*Report"], member_hints: &["body", "do*", "step*", "hook*"], measured: false, hint_required: true },
];
