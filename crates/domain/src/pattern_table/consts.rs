// Generated from the [detect] tables of patterns/*.toml by tools/codegen. Do not edit.

use crate::pattern_rule::{PatternRule, PatternShape};
use crate::symbol::SymbolKind;

/// The rules of every pattern that has a lesson, in the order of the lesson files.
#[rustfmt::skip]
pub static PATTERN_RULES: [PatternRule; 5] = [
    PatternRule { id: "decorator", shape: PatternShape::Wrapper, base_kinds: &[SymbolKind::Interface, SymbolKind::Trait, SymbolKind::Class], min_variants: 1, type_hints: &["*Decorator", "*Wrapper"], member_hints: &[], measured: true },
    PatternRule { id: "factory-method", shape: PatternShape::OverrideFamily, base_kinds: &[SymbolKind::Class, SymbolKind::Interface], min_variants: 2, type_hints: &["*Creator", "*Factory"], member_hints: &["create*", "make*", "build*"], measured: true },
    PatternRule { id: "observer", shape: PatternShape::Family, base_kinds: &[SymbolKind::Interface, SymbolKind::Trait, SymbolKind::Class], min_variants: 2, type_hints: &["*Observer", "*Listener", "*Subscriber"], member_hints: &["subscribe*", "attach*", "register*", "add*listener*", "add*observer*", "add*subscriber*"], measured: false },
    PatternRule { id: "singleton", shape: PatternShape::SingleInstance, base_kinds: &[SymbolKind::Class, SymbolKind::Struct], min_variants: 1, type_hints: &["*Singleton", "*Registry"], member_hints: &["*instance", "shared"], measured: false },
    PatternRule { id: "strategy", shape: PatternShape::Family, base_kinds: &[SymbolKind::Interface, SymbolKind::Trait, SymbolKind::Class], min_variants: 2, type_hints: &["*Strategy", "*Policy"], member_hints: &[], measured: false },
];
