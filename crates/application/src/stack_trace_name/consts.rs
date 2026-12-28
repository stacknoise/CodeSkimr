//! Fixed values of the stack trace name module (ADR 0311).

use codeskimr_domain::SymbolKind;

/// The kinds that a frame can name.
pub(crate) const CALLABLE_KINDS: [SymbolKind; 4] = [
    SymbolKind::Method,
    SymbolKind::Function,
    SymbolKind::Constructor,
    SymbolKind::Property,
];
/// The most symbols of one name that are read.
pub(crate) const MAX_CANDIDATES: u32 = 200;
pub(crate) const NAME_SEPARATOR: &str = ".";
/// What a language prints for code of its framework and standard library.
pub(crate) const CSHARP_FRAMEWORK: [&str; 3] = ["System", "Microsoft", "Windows"];
pub(crate) const JAVA_FRAMEWORK: [&str; 5] = ["java", "javax", "jdk", "sun", "com.sun"];
/// The modifiers in front of a parameter type that are no part of the type.
pub(crate) const PARAMETER_MODIFIERS: [&str; 7] =
    ["this", "ref", "out", "in", "params", "final", "readonly"];
/// The type names of a trace and the keyword of the source that means the same.
pub(crate) const TYPE_ALIASES: [(&str, &str); 14] = [
    ("int", "int32"),
    ("long", "int64"),
    ("short", "int16"),
    ("uint", "uint32"),
    ("ulong", "uint64"),
    ("ushort", "uint16"),
    ("byte", "byte"),
    ("sbyte", "sbyte"),
    ("bool", "boolean"),
    ("float", "single"),
    ("double", "double"),
    ("decimal", "decimal"),
    ("string", "string"),
    ("object", "object"),
];
pub(crate) const GENERIC_OPEN: char = '<';
pub(crate) const GENERIC_CLOSE: char = '>';
pub(crate) const PARAMETER_LIST_START: char = '(';
pub(crate) const NAME_GAP: char = ' ';
pub(crate) const ARRAY_OPEN: char = '[';
pub(crate) const NAMESPACE_MARK: char = '.';
pub(crate) const LIST_SEPARATOR: char = ',';
pub(crate) const WORD_JOINER: &str = " ";
/// Fewer candidates than this need no narrowing.
pub(crate) const FEWEST_TO_NARROW: usize = 2;
