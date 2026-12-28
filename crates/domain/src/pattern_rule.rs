//! The rules that find design patterns in the facts of a scan (ADR 0152). A rule is data: it
//! names a generic shape, the kinds of the base type, how many variants it needs and the name
//! hints that make a place `certain`. The table is generated from `patterns/<id>.toml`; no code
//! per pattern exists.

use crate::consts::{
    CERTAINTY_CERTAIN, CERTAINTY_PROBABLE, ROLE_BASE, ROLE_CREATOR, ROLE_HOLDER, ROLE_INSTANCE,
    ROLE_VARIANT, ROLE_WRAPPER, SHAPE_CONTAINER, SHAPE_DELEGATOR, SHAPE_FAMILY, SHAPE_HUB,
    SHAPE_NAMED_TYPE, SHAPE_OVERRIDE_FAMILY, SHAPE_PRODUCER, SHAPE_SINGLE_INSTANCE, SHAPE_WRAPPER,
};
use crate::symbol::SymbolKind;
use crate::vocabulary::labeled_enum;

labeled_enum!(
    /// The structure a rule looks for.
    PatternShape {
        /// A base type with several direct variants and a holder that keeps the base as a member.
        Family => SHAPE_FAMILY,
        /// A type that is a variant of a base and keeps another one of that base as a member.
        Wrapper => SHAPE_WRAPPER,
        /// A type with a hidden constructor and a static member that hands out the instance.
        SingleInstance => SHAPE_SINGLE_INSTANCE,
        /// A base with a member that several direct variants override.
        OverrideFamily => SHAPE_OVERRIDE_FAMILY,
        /// A variant of a base that keeps a type outside its own base as a member; only a type with a
        /// name hint counts.
        Delegator => SHAPE_DELEGATOR,
        /// A type that keeps several other types as members; only a type with a name hint counts.
        Hub => SHAPE_HUB,
        /// A base that keeps its own type as a member (the list of its children) and has variants.
        Container => SHAPE_CONTAINER,
        /// A type whose name matches a hint and that has a member the member hints ask for.
        NamedType => SHAPE_NAMED_TYPE,
        /// A type with a hinted member that returns a base with enough direct variants.
        Producer => SHAPE_PRODUCER,
    }
);

labeled_enum!(
    /// The part a symbol plays in a place.
    PatternRole {
        /// The type that the others are built on.
        Base => ROLE_BASE,
        /// A type that extends or implements the base.
        Variant => ROLE_VARIANT,
        /// A type that keeps the base as a member.
        Holder => ROLE_HOLDER,
        /// A variant that keeps another one of its base as a member.
        Wrapper => ROLE_WRAPPER,
        /// The type that hands out its single instance.
        Instance => ROLE_INSTANCE,
        /// The base whose member the variants override.
        Creator => ROLE_CREATOR,
    }
);

labeled_enum!(
    /// How sure a place is. Never a verdict: a pattern is no quality mark.
    PatternCertainty {
        /// The structure matches and a name hint agrees.
        Certain => CERTAINTY_CERTAIN,
        /// Only the structure matches.
        Probable => CERTAINTY_PROBABLE,
    }
);

/// An additional demand of a rule on the structure (ADR 0227).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatternDemand {
    /// The variants must override a method of the base. A hierarchy of exceptions or of data
    /// models shares a base but replaces no behaviour; a strategy does.
    Override,
    /// A base of the kind class counts only with a type hint. A plain class with variants is as
    /// often a template method; an interface or a protocol is no such doubt.
    HintedClass,
    /// A base whose type name matches a hint stands for the pattern without a holder that is
    /// hinted: a command is run by code that keeps no `Command` as a member, and a state
    /// is kept by a type that has no member with a telling name. Holders that keep the base are
    /// listed when there are any.
    NamedBase,
}

impl PatternRule {
    /// Whether the rule has this demand.
    #[must_use]
    pub fn demands(&self, demand: PatternDemand) -> bool {
        self.demands.contains(&demand)
    }
}

/// One rule of the generated table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PatternRule {
    /// The id of the pattern, the name of its lesson file.
    pub id: &'static str,
    /// The structure the rule looks for.
    pub shape: PatternShape,
    /// The kinds the base type (or the single instance) may have.
    pub base_kinds: &'static [SymbolKind],
    /// How many direct variants the base needs.
    pub min_variants: usize,
    /// Globs on the names of types; a match makes a place `certain`.
    pub type_hints: &'static [&'static str],
    /// Globs on member names; the holder (or the creator, or the accessor) needs one of them.
    /// Empty means that any member counts.
    pub member_hints: &'static [&'static str],
    /// Whether the precision of the level `certain` was measured on the corpus (ADR 0152). A rule
    /// that is not measured only delivers `probable` places and marks them experimental.
    pub measured: bool,
    /// Whether only places whose type name matches a type hint count. Rules that share a structure
    /// with others (a proxy and a decorator) ask for it, so that the structure alone claims nothing.
    pub hint_required: bool,
    /// What the structure must show besides the shape (ADR 0227).
    pub demands: &'static [PatternDemand],
    /// A second shape that the rule also looks for (the factory that returns a family).
    pub also: Option<PatternShape>,
}
