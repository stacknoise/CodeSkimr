//! The rules of the convention check as the table "Rules and limits" knows them (ADR 0134): the
//! code of each rule and, for a rule with a limit, the key of the limit, what it counts, its
//! largest value and how it is read from and set in the configuration.

use codeskimr_application::config::Conventions;
use codeskimr_codes::ErrorCode;

use super::consts::{
    CONVENTIONS_KEY_COMPLEXITY, CONVENTIONS_KEY_CONSTRUCTOR, CONVENTIONS_KEY_LINES,
    CONVENTIONS_KEY_PARAMETERS, CONVENTIONS_KEY_SIMILARITY, CONVENTIONS_MAX_COMPLEXITY,
    CONVENTIONS_MAX_LINES, CONVENTIONS_MAX_PARAMETERS, CONVENTIONS_MAX_SIMILARITY,
    CONVENTIONS_ROW_CONSTRUCTOR, LIMIT_UNIT_COUNT, LIMIT_UNIT_LINES, LIMIT_UNIT_NONE,
    LIMIT_UNIT_PERCENT,
};

/// The limit of a rule.
pub(super) struct Limit {
    /// The key in the table `conventions`.
    pub(super) key: &'static str,
    /// What the limit counts.
    pub(super) unit: &'static str,
    /// The largest value the screen offers.
    pub(super) max: u32,
    /// The value in a configuration.
    pub(super) get: fn(&Conventions) -> u32,
    /// Sets the value in a configuration.
    pub(super) set: fn(&mut Conventions, u32),
    /// Sets the other limits of the same rule out of the way, so a try of this limit alone counts
    /// only what it covers.
    pub(super) isolate: fn(&mut Conventions),
}

/// One rule of the check: its code and its limit, if it has one.
pub(super) struct Spec {
    /// The id of the row in the table: the code of the rule, or the code with a suffix for a
    /// second limit of the same rule.
    pub(super) row: &'static str,
    pub(super) code: ErrorCode,
    pub(super) limit: Option<Limit>,
}

impl Spec {
    /// What the limit counts; `none` for a rule without one.
    pub(super) fn unit(&self) -> &'static str {
        self.limit
            .as_ref()
            .map_or(LIMIT_UNIT_NONE, |limit| limit.unit)
    }

    /// The largest limit; 0 for a rule without one.
    pub(super) fn max(&self) -> u32 {
        self.limit.as_ref().map_or(0, |limit| limit.max)
    }
}

const fn bare(code: ErrorCode) -> Spec {
    Spec {
        row: code.id(),
        code,
        limit: None,
    }
}

const fn with_limit(code: ErrorCode, limit: Limit) -> Spec {
    Spec {
        row: code.id(),
        code,
        limit: Some(limit),
    }
}

/// Leaves the limits as they are.
fn keep(_: &mut Conventions) {}

/// The rules in the order of their codes; `CHK-103` is listed and follows the layers.
pub(super) static SPECS: &[Spec] = &[
    bare(ErrorCode::LiteralFound),
    with_limit(
        ErrorCode::DuplicateBlock,
        Limit {
            key: CONVENTIONS_KEY_SIMILARITY,
            unit: LIMIT_UNIT_PERCENT,
            max: CONVENTIONS_MAX_SIMILARITY,
            get: |c| c.duplicate_similarity_percent,
            set: |c, value| c.duplicate_similarity_percent = value,
            isolate: keep,
        },
    ),
    bare(ErrorCode::LayerViolation),
    with_limit(
        ErrorCode::FunctionTooLong,
        Limit {
            key: CONVENTIONS_KEY_LINES,
            unit: LIMIT_UNIT_LINES,
            max: CONVENTIONS_MAX_LINES,
            get: |c| c.max_function_lines,
            set: |c, value| c.max_function_lines = value,
            isolate: keep,
        },
    ),
    with_limit(
        ErrorCode::ComplexityTooHigh,
        Limit {
            key: CONVENTIONS_KEY_COMPLEXITY,
            unit: LIMIT_UNIT_COUNT,
            max: CONVENTIONS_MAX_COMPLEXITY,
            get: |c| c.max_cognitive_complexity,
            set: |c, value| c.max_cognitive_complexity = value,
            isolate: keep,
        },
    ),
    with_limit(
        ErrorCode::TooManyParameters,
        Limit {
            key: CONVENTIONS_KEY_PARAMETERS,
            unit: LIMIT_UNIT_COUNT,
            max: CONVENTIONS_MAX_PARAMETERS,
            get: |c| c.max_parameters,
            set: |c, value| c.max_parameters = value,
            isolate: keep,
        },
    ),
    Spec {
        row: CONVENTIONS_ROW_CONSTRUCTOR,
        code: ErrorCode::TooManyParameters,
        limit: Some(Limit {
            key: CONVENTIONS_KEY_CONSTRUCTOR,
            unit: LIMIT_UNIT_COUNT,
            max: CONVENTIONS_MAX_PARAMETERS,
            get: Conventions::constructor_parameter_limit,
            set: |c, value| c.max_constructor_parameters = value,
            isolate: |c| c.max_parameters = CONVENTIONS_MAX_PARAMETERS,
        }),
    },
];
