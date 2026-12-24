//! Type parameters as the result of a callable (ADR 0286): `T Value` of `Box<T>` returns whatever
//! `T` is, which no project type of that name says.

use codeskimr_domain::Symbol;

use super::consts::{NAME_JOINER, PARAMETERS_OPEN, TYPE_PARAMETERS_CLOSE, TYPE_PARAMETERS_OPEN};
use super::table::SymbolTable;

/// Whether `name`, the type that `callable` reports, may be a type parameter: the callable or a
/// type around it is generic and, for the callable itself, lists `name` among its type parameters.
pub(super) fn may_be_type_parameter(
    table: &SymbolTable<'_>,
    callable: &Symbol,
    name: &str,
) -> bool {
    lists_type_parameter(callable, name)
        || table
            .ancestors(callable.id)
            .skip(1)
            .any(|owner| owner.type_parameters.is_some_and(|count| count > 0))
}

/// Whether the signature of `callable` lists `name` between its angle brackets, before the
/// parameters (`Get<T>(int x)`).
fn lists_type_parameter(callable: &Symbol, name: &str) -> bool {
    let Some(signature) = callable.signature.as_deref() else {
        return false;
    };
    let head = signature.split(PARAMETERS_OPEN).next().unwrap_or(signature);
    let Some((_, rest)) = head.split_once(TYPE_PARAMETERS_OPEN) else {
        return false;
    };
    let listed = rest.split(TYPE_PARAMETERS_CLOSE).next().unwrap_or(rest);
    listed
        .split(|c: char| !(c.is_alphanumeric() || c == NAME_JOINER))
        .any(|word| word == name)
}
