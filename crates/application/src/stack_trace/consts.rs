//! Fixed values of the stack trace module (ADR 0311).

use codeskimr_domain::SymbolKind;
use std::time::Duration;

/// The time one request may take.
pub const TRACE_BUDGET: Duration = Duration::from_secs(5);
/// The kinds of the types that can hold a callable that the compiler made (a bridge method).
pub(crate) const HOLDER_KINDS: [SymbolKind; 6] = [
    SymbolKind::Class,
    SymbolKind::Record,
    SymbolKind::Struct,
    SymbolKind::Interface,
    SymbolKind::Constant,
    SymbolKind::Field,
];
