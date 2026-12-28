//! `CHK-104`: functions with more code lines than allowed (R-02).

use std::collections::HashMap;

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{BodyCounts, RelativePath, Symbol, SymbolCounts, SymbolId, SymbolKind};

use super::allowed::Marks;
use super::model::{Detail, Finding, Location};
use crate::ports::FileFacts;

/// A function-like symbol with a body, as the checks see it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Callable {
    pub location: Location,
    pub lines: u32,
    pub id: SymbolId,
    /// Cognitive complexity; `None` if the language pack does not count it.
    pub cognitive: Option<u32>,
    /// Number of parameters; `None` if the language pack does not count them.
    pub parameters: Option<u32>,
    /// Literals outside the exceptions; `None` if the language pack does not report them.
    pub literals: Option<u32>,
    /// The zero-based lines of those literals, in ascending order.
    pub literal_lines: Vec<u32>,
    /// A constructor that only hands its parameters on (ADR 0135): no copy of logic, and a list
    /// of dependencies is no reason for a parameter object.
    pub plain_constructor: bool,
    /// The symbol is a constructor (plain or not): it has its own parameter limit (ADR 0159).
    pub is_constructor: bool,
    /// A function that only builds a value from names and fields (ADR 0160): no branch, no loop,
    /// and every step is a plain one. It is no copy of logic.
    pub plain_mapping: bool,
    /// What the comment above the function excuses, when that is known from stored data (ADR 0303);
    /// `None` means the source has to be asked.
    pub excused: Option<Marks>,
}

/// Whether a function that is no constructor only builds a value from names and fields (ADR 0160):
/// it has steps, all of them plain, and no decision.
fn is_plain_mapping(kind: SymbolKind, body: &BodyCounts) -> bool {
    kind != SymbolKind::Constructor
        && body.plain_body == Some(true)
        && body.steps > 0
        && body.cognitive == Some(0)
}

/// The literals of `symbol` that the rule reports: none in test code (ADR 0249), and `None` stays
/// `None` so that a pack that counts none still lists the rule as not checked.
fn reported_literals(symbol: &Symbol, counted: Option<u32>) -> Option<u32> {
    counted.map(|count| if symbol.is_test { 0 } else { count })
}

/// The rows of the literals of `symbol` that the rule reports: none in test code.
fn reported_lines(symbol: &Symbol, rows: Option<&&[u32]>) -> Vec<u32> {
    rows.filter(|_| !symbol.is_test)
        .map_or_else(Vec::new, |lines| lines.to_vec())
}

/// The callables of a file that have a measured body. Test code that a pack marks inside a file that
/// is no test file (`#[cfg(test)]`, ADR 0141) has no literals to report (ADR 0249).
pub(super) fn callables(path: &RelativePath, facts: &FileFacts) -> Vec<Callable> {
    let sites: HashMap<SymbolId, &[u32]> = facts
        .literal_sites
        .iter()
        .map(|site| (site.symbol, site.lines.as_slice()))
        .collect();
    let counts: HashMap<SymbolId, &SymbolCounts> = facts
        .counts
        .iter()
        .map(|count| (count.symbol, count))
        .collect();
    facts
        .symbols
        .iter()
        .enumerate()
        .filter(|(_, symbol)| symbol.kind.is_callable())
        .filter_map(|(index, symbol)| {
            let count = counts.get(&symbol.id)?;
            let body = count.body?;
            Some(Callable {
                location: Location {
                    path: path.clone(),
                    span: symbol.span,
                    symbol: facts.check_name(index)?.clone(),
                },
                lines: count.loc.0,
                id: symbol.id,
                cognitive: body.cognitive,
                parameters: body.parameters,
                literals: reported_literals(symbol, body.literals),
                is_constructor: symbol.kind == SymbolKind::Constructor,
                plain_constructor: symbol.kind == SymbolKind::Constructor
                    && body.plain_body == Some(true),
                plain_mapping: is_plain_mapping(symbol.kind, &body),
                literal_lines: reported_lines(symbol, sites.get(&symbol.id)),
                excused: None,
            })
        })
        .collect()
}

/// One finding for every callable longer than `limit`.
pub(super) fn too_long(callables: &[Callable], limit: u32) -> Vec<Finding> {
    callables
        .iter()
        .filter(|callable| callable.lines > limit)
        .map(|callable| Finding {
            code: ErrorCode::FunctionTooLong,
            location: callable.location.clone(),
            detail: Detail::TooLong {
                lines: callable.lines,
                limit,
            },
        })
        .collect()
}

/// One finding for every callable whose cognitive complexity is above `limit`.
pub(super) fn too_complex(callables: &[Callable], limit: u32) -> Vec<Finding> {
    over(callables, ErrorCode::ComplexityTooHigh, limit, |callable| {
        callable.cognitive
    })
}

/// One finding for every callable with more than `limit` parameters.
/// A plain constructor is left out (ADR 0135); a constructor has its own limit (ADR 0159).
pub(super) fn too_many_parameters(
    callables: &[Callable],
    limit: u32,
    constructor_limit: u32,
) -> Vec<Finding> {
    let mut findings = over(callables, ErrorCode::TooManyParameters, limit, |callable| {
        callable
            .parameters
            .filter(|_| !callable.plain_constructor && !callable.is_constructor)
    });
    findings.extend(over(
        callables,
        ErrorCode::TooManyParameters,
        constructor_limit,
        |callable| {
            callable
                .parameters
                .filter(|_| !callable.plain_constructor && callable.is_constructor)
        },
    ));
    findings
}

/// One finding for every callable that contains literals (R-06).
pub(super) fn with_literals(callables: &[Callable]) -> Vec<Finding> {
    callables
        .iter()
        .filter_map(|callable| {
            let count = callable.literals.filter(|count| *count > 0)?;
            Some(Finding {
                code: ErrorCode::LiteralFound,
                location: callable.location.clone(),
                detail: Detail::Literals {
                    count,
                    lines: callable.literal_lines.clone(),
                },
            })
        })
        .collect()
}

fn over(
    callables: &[Callable],
    code: ErrorCode,
    limit: u32,
    count: impl Fn(&Callable) -> Option<u32>,
) -> Vec<Finding> {
    callables
        .iter()
        .filter_map(|callable| {
            let value = count(callable).filter(|value| *value > limit)?;
            Some(Finding {
                code,
                location: callable.location.clone(),
                detail: Detail::Over { value, limit },
            })
        })
        .collect()
}
