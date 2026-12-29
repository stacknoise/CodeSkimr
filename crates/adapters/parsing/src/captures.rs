//! The capture vocabulary of language pack queries, resolved once when a pack loads.

use std::str::FromStr;

use codeskimr_domain::{ReferenceKind, SymbolKind};
use tree_sitter::Query;

use crate::consts::{
    ARGUMENTS_CAPTURE, ATTRIBUTE_CAPTURE, BINDING_CAPTURE, COGNITIVE_CAPTURE,
    COGNITIVE_FLAT_CAPTURE, COGNITIVE_SEQUENCE_CAPTURE, COMMENT_CAPTURE, CONTAINER_CAPTURE,
    CONTINUATION_CAPTURE, DECISION_CAPTURE, DECLARED_CALL_CAPTURE, DECLARED_ELEMENT_CAPTURE,
    DECLARED_TYPE_CAPTURE, DOC_CAPTURE, ELEMENT_OF_CAPTURE, FIELD_CAPTURE, FILE_BOUND_CAPTURE,
    GROUP_CLOSE_CAPTURE, GROUP_OPEN_CAPTURE, HELPER_CAPTURE_PREFIX, IMPLIED_CAPTURE,
    LAST_NAME_CAPTURE, LIFT_CAPTURE, LITERAL_CALLEE_CAPTURE, LITERAL_CAPTURE,
    LITERAL_EXEMPT_CAPTURE, LITERAL_FIRST_ARG_CAPTURE, LOCAL_CAPTURE, MODIFIER_CAPTURE,
    MODULE_CAPTURE, NAME_CAPTURE, NESTING_CAPTURE, NOT_REFERENCE_CAPTURE, OF_MODULE_CAPTURE,
    OPERAND_CAPTURE, OPERATOR_CAPTURE, OWNER_CAPTURE, PARAMETER_CAPTURE, RECEIVER_BASE_CAPTURE,
    RECEIVER_CALL_CAPTURE, RECEIVER_CAPTURE, RECEIVER_MEMBER_CAPTURE, RECEIVER_OTHER_CAPTURE,
    RECEIVER_OWN_CAPTURE, RECEIVER_ROOT_CAPTURE, RECEIVER_TYPE_CAPTURE, REFERENCE_CAPTURE_PREFIX,
    RETURN_TYPE_CAPTURE, SCOPE_CAPTURE, SCOPE_END_CAPTURE, SIGNATURE_CAPTURE, SPREAD_CAPTURE,
    STATIC_CAPTURE, STEP_CAPTURE, STEP_PLAIN_CAPTURE, SYMBOL_CAPTURE_PREFIX, TYPE_BOUND_CAPTURE,
    TYPE_PARAM_CAPTURE, VISIBILITY_CAPTURE,
};

/// What the syntax says about the receiver in front of a member name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceiverRole {
    /// A name: a variable, a field or a type.
    Name,
    /// The type of a creation expression.
    Type,
    /// A field or property named behind `this.`.
    Member,
    /// The enclosing object itself.
    Own,
    /// The base of the enclosing object.
    Base,
    /// The first segment of the path of an import (`codeskimr_codes` in `use codeskimr_codes::A`).
    Root,
    /// The name of the callable whose result it is (ADR 0231).
    Call,
    /// Anything else; nothing is known about it.
    Other,
}

/// What a capture of a query stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capture {
    /// A whole declaration of this kind.
    Symbol(SymbolKind),
    /// An occurrence of this kind.
    Reference(ReferenceKind),
    /// Simple name of a declaration or target of a reference.
    Name,
    /// Visibility keyword; may occur several times, such as `protected` and `internal`.
    Visibility,
    /// Any modifier keyword; the pack decides which ones set visibility or static.
    Modifier,
    /// Marker for static declarations.
    Static,
    /// Documentation comment.
    Doc,
    /// Signature text.
    Signature,
    /// The node that names the type a callable returns (ADR 0231).
    ReturnType,
    /// Node whose end is the end of the symbol's scope.
    ScopeEnd,
    /// The receiver in front of the captured name.
    Receiver(ReceiverRole),
    /// The name of a local variable or parameter.
    Local,
    /// The name of a field or property.
    Field,
    /// The type named in a declaration.
    DeclaredType,
    /// The type of the elements of a declared variable that holds several (ADR 0293).
    DeclaredElement,
    /// The variable whose element type a local takes (ADR 0293).
    ElementOf,
    /// The callable whose result initialises a declared name (ADR 0231).
    DeclaredCall,
    /// The name of a type parameter that a constraint limits (ADR 0243).
    TypeParam,
    /// The type that bounds the type parameter of the same match (ADR 0243).
    TypeBound,
    /// A node that opens a scope.
    Scope,
    /// A block without a symbol of its own whose members belong to the type named by `@name`.
    Container,
    /// The type a declaration written outside the type belongs to (ADR 0042).
    Owner,
    /// Marker: the declaration belongs to the parent of the symbol it is written in.
    Lift,
    /// Marker: the declaration opens a group whose members are named after it (ADR 0129).
    GroupOpen,
    /// Marker: the declaration closes the open group and is no symbol (ADR 0129).
    GroupClose,
    /// Marker: the occurrence counts only if its name is declared in the same file (ADR 0129).
    FileBound,
    /// Marker: the name is no occurrence, whatever other patterns say.
    NotReference,
    /// Marker: the occurrence calls the member that the pack names `implied_name` (ADR 0206).
    Implied,
    /// Marker: the name may stand for the same name with the attribute suffix of the pack (ADR 0302).
    Attribute,
    /// Marker: of the dotted names that the value holds, only the last is an occurrence (ADR 0284).
    LastName,
    /// Marker: the name of the import stands for the whole module (ADR 0313).
    Binding,
    /// Marker: the occurrence is a member of a module (ADR 0313).
    OfModule,
    /// The text of the module an import comes from (ADR 0146).
    Module,
    /// The node that holds the arguments of a call; its named children are counted (ADR 0191).
    Arguments,
    /// A spread in the arguments of a call: their number is not known (ADR 0191).
    Spread,
    /// A node that only a predicate looks at (`_keyword` in `(#match? @_keyword ...)`); it has no
    /// meaning for the adapter (ADR 0113).
    Helper,
}

impl Capture {
    /// Interprets a capture name; `None` if it is not part of the vocabulary.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        if name.starts_with(HELPER_CAPTURE_PREFIX) {
            return Some(Self::Helper);
        }
        if let Some(label) = name.strip_prefix(SYMBOL_CAPTURE_PREFIX) {
            return SymbolKind::from_str(label).ok().map(Self::Symbol);
        }
        if let Some(label) = name.strip_prefix(REFERENCE_CAPTURE_PREFIX) {
            return ReferenceKind::from_str(label).ok().map(Self::Reference);
        }
        match name {
            NAME_CAPTURE => Some(Self::Name),
            VISIBILITY_CAPTURE => Some(Self::Visibility),
            MODIFIER_CAPTURE => Some(Self::Modifier),
            STATIC_CAPTURE => Some(Self::Static),
            DOC_CAPTURE => Some(Self::Doc),
            SIGNATURE_CAPTURE => Some(Self::Signature),
            RETURN_TYPE_CAPTURE => Some(Self::ReturnType),
            SCOPE_END_CAPTURE => Some(Self::ScopeEnd),
            LOCAL_CAPTURE => Some(Self::Local),
            FIELD_CAPTURE => Some(Self::Field),
            DECLARED_TYPE_CAPTURE => Some(Self::DeclaredType),
            DECLARED_ELEMENT_CAPTURE => Some(Self::DeclaredElement),
            ELEMENT_OF_CAPTURE => Some(Self::ElementOf),
            DECLARED_CALL_CAPTURE => Some(Self::DeclaredCall),
            TYPE_PARAM_CAPTURE => Some(Self::TypeParam),
            TYPE_BOUND_CAPTURE => Some(Self::TypeBound),
            SCOPE_CAPTURE => Some(Self::Scope),
            CONTAINER_CAPTURE => Some(Self::Container),
            OWNER_CAPTURE => Some(Self::Owner),
            LIFT_CAPTURE => Some(Self::Lift),
            GROUP_OPEN_CAPTURE => Some(Self::GroupOpen),
            GROUP_CLOSE_CAPTURE => Some(Self::GroupClose),
            FILE_BOUND_CAPTURE => Some(Self::FileBound),
            NOT_REFERENCE_CAPTURE => Some(Self::NotReference),
            IMPLIED_CAPTURE => Some(Self::Implied),
            _ => Self::parse_marker(name),
        }
    }

    /// The captures about occurrences that carry no node of their own meaning, and the receivers.
    fn parse_marker(name: &str) -> Option<Self> {
        match name {
            ATTRIBUTE_CAPTURE => Some(Self::Attribute),
            BINDING_CAPTURE => Some(Self::Binding),
            OF_MODULE_CAPTURE => Some(Self::OfModule),
            LAST_NAME_CAPTURE => Some(Self::LastName),
            MODULE_CAPTURE => Some(Self::Module),
            ARGUMENTS_CAPTURE => Some(Self::Arguments),
            SPREAD_CAPTURE => Some(Self::Spread),
            _ => receiver_role(name).map(Self::Receiver),
        }
    }
}

/// The role of a receiver capture.
fn receiver_role(name: &str) -> Option<ReceiverRole> {
    match name {
        RECEIVER_CAPTURE => Some(ReceiverRole::Name),
        RECEIVER_TYPE_CAPTURE => Some(ReceiverRole::Type),
        RECEIVER_MEMBER_CAPTURE => Some(ReceiverRole::Member),
        RECEIVER_OWN_CAPTURE => Some(ReceiverRole::Own),
        RECEIVER_BASE_CAPTURE => Some(ReceiverRole::Base),
        RECEIVER_ROOT_CAPTURE => Some(ReceiverRole::Root),
        RECEIVER_CALL_CAPTURE => Some(ReceiverRole::Call),
        RECEIVER_OTHER_CAPTURE => Some(ReceiverRole::Other),
        _ => None,
    }
}

/// A query together with the meaning of each of its captures.
pub struct Vocabulary {
    /// The compiled query.
    pub query: Query,
    roles: Vec<Capture>,
}

impl Vocabulary {
    /// Resolves every capture name of `query`.
    ///
    /// # Errors
    /// The offending capture name if it is not part of the vocabulary.
    pub fn new(query: Query) -> Result<Self, String> {
        let roles = query
            .capture_names()
            .iter()
            .map(|name| Capture::parse(name).ok_or_else(|| (*name).to_owned()))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self { query, roles })
    }

    /// Meaning of the capture with this index.
    #[must_use]
    pub fn role(&self, index: u32) -> Option<Capture> {
        self.roles.get(usize::try_from(index).ok()?).copied()
    }
}

/// What a capture of `metrics.scm` stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MetricRole {
    /// A comment; the line kinds come from `comment_nodes`, so the capture is accepted but unused.
    Comment,
    /// A decision point.
    Decision,
    /// An operator token.
    Operator,
    /// An operand.
    Operand,
    /// A structure that adds to the cognitive complexity, more the deeper it is nested.
    Cognitive,
    /// A structure that adds one to the cognitive complexity at any depth.
    CognitiveFlat,
    /// The operator of a boolean operation; a run of the same one counts once.
    CognitiveSequence,
    /// A node that nests what is inside it.
    Nesting,
    /// A structure that continues the chain of the one around it, such as `else if`.
    Continuation,
    /// A parameter of a callable declaration.
    Parameter,
    /// A literal the rule of no literals reports.
    Literal,
    /// A node whose literal is an exception: it is not reported although `@literal` matches it.
    LiteralExempt,
    /// The name of a called function; it pairs with the first argument (ADR 0149).
    LiteralCallee,
    /// The first positional string argument of a call (ADR 0149).
    LiteralFirstArg,
    /// A statement of a constructor body.
    Step,
    /// A statement of a constructor body that is plain (ADR 0135).
    StepPlain,
    /// A node that only a predicate looks at (`_word`); it counts for nothing (ADR 0113).
    Helper,
}

/// The compiled `metrics.scm` of a pack.
pub struct MetricsQuery {
    pub(crate) query: Query,
    pub(crate) roles: Vec<MetricRole>,
}

impl MetricsQuery {
    /// Whether the pack counts the cognitive complexity (it captures `@cognitive`).
    #[must_use]
    pub fn counts_cognitive(&self) -> bool {
        self.roles.contains(&MetricRole::Cognitive)
    }

    /// Whether the pack reports literals (it captures `@literal`, ADR 0058).
    #[must_use]
    pub fn counts_literals(&self) -> bool {
        self.roles.contains(&MetricRole::Literal)
    }

    /// Whether the pack tells plain constructor bodies (it captures `@step`, ADR 0135).
    #[must_use]
    pub fn counts_steps(&self) -> bool {
        self.roles.contains(&MetricRole::Step)
    }

    /// Whether the pack counts parameters (it captures `@parameter`).
    #[must_use]
    pub fn counts_parameters(&self) -> bool {
        self.roles.contains(&MetricRole::Parameter)
    }
}

impl MetricsQuery {
    /// Resolves every capture name of `query`.
    ///
    /// # Errors
    /// The offending capture name if it is not one of ADR 0015 and ADR 0048.
    // codeskimr: allow CHK-102 maps the capture names of the metrics query into its roles
    pub fn new(query: Query) -> Result<Self, String> {
        let roles = query
            .capture_names()
            .iter()
            .map(|name| role_of(name).ok_or_else(|| (*name).to_owned()))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self { query, roles })
    }
}

fn role_of(name: &str) -> Option<MetricRole> {
    if name.starts_with(HELPER_CAPTURE_PREFIX) {
        return Some(MetricRole::Helper);
    }
    match name {
        COMMENT_CAPTURE => Some(MetricRole::Comment),
        DECISION_CAPTURE => Some(MetricRole::Decision),
        OPERATOR_CAPTURE => Some(MetricRole::Operator),
        OPERAND_CAPTURE => Some(MetricRole::Operand),
        COGNITIVE_CAPTURE => Some(MetricRole::Cognitive),
        COGNITIVE_FLAT_CAPTURE => Some(MetricRole::CognitiveFlat),
        COGNITIVE_SEQUENCE_CAPTURE => Some(MetricRole::CognitiveSequence),
        NESTING_CAPTURE => Some(MetricRole::Nesting),
        CONTINUATION_CAPTURE => Some(MetricRole::Continuation),
        PARAMETER_CAPTURE => Some(MetricRole::Parameter),
        LITERAL_CAPTURE => Some(MetricRole::Literal),
        LITERAL_EXEMPT_CAPTURE => Some(MetricRole::LiteralExempt),
        LITERAL_CALLEE_CAPTURE => Some(MetricRole::LiteralCallee),
        LITERAL_FIRST_ARG_CAPTURE => Some(MetricRole::LiteralFirstArg),
        STEP_CAPTURE => Some(MetricRole::Step),
        STEP_PLAIN_CAPTURE => Some(MetricRole::StepPlain),
        _ => None,
    }
}
