//! Fixed values of this crate: severity labels and the class digits of the code ids.

/// Label of `Severity::Error`.
pub const SEVERITY_ERROR: &str = "error";
/// Label of `Severity::Warning`.
pub const SEVERITY_WARNING: &str = "warning";
/// Label of `Severity::Info`.
pub const SEVERITY_INFO: &str = "info";

/// Class digit of `Class::InvalidInput`.
pub const CLASS_INVALID_INPUT: u8 = 1;
/// Class digit of `Class::NotFound`.
pub const CLASS_NOT_FOUND: u8 = 2;
/// Class digit of `Class::Conflict`.
pub const CLASS_CONFLICT: u8 = 3;
/// Class digit of `Class::Permission`.
pub const CLASS_PERMISSION: u8 = 4;
/// Class digit of `Class::Limit`.
pub const CLASS_LIMIT: u8 = 5;
/// Class digit of `Class::External`.
pub const CLASS_EXTERNAL: u8 = 6;
/// Class digit of `Class::Internal`.
pub const CLASS_INTERNAL: u8 = 9;

/// The most characters of the value of an error detail; a longer value is cut and ends with the
/// mark `DETAIL_CUT_MARK`.
pub const DETAIL_MAX_CHARS: usize = 120;
/// What a cut value ends with.
pub const DETAIL_CUT_MARK: char = '…';
/// Invisible format characters (zero-width marks, direction marks and isolates, the soft hyphen,
/// the byte order mark) that an error detail never holds: they can hide or reorder text.
pub const DETAIL_INVISIBLE: [std::ops::RangeInclusive<char>; 6] = [
    '\u{00AD}'..='\u{00AD}',
    '\u{200B}'..='\u{200F}',
    '\u{202A}'..='\u{202E}',
    '\u{2060}'..='\u{2064}',
    '\u{2066}'..='\u{2069}',
    '\u{FEFF}'..='\u{FEFF}',
];
/// What replaces a control character in the value of an error detail.
pub const DETAIL_CONTROL_REPLACEMENT: char = ' ';

/// Detail name: the namespace that two layers share (`CFG-101`).
pub const DETAIL_NAMESPACE: &str = "namespace";
/// Detail name: the layer that claims a namespace first (`CFG-101`).
pub const DETAIL_LAYER: &str = "layer";
/// Detail name: the other layer that claims the same namespace (`CFG-101`).
pub const DETAIL_OTHER_LAYER: &str = "other_layer";
/// Detail name: the number that the project may hold at most (`INS-501`).
pub const DETAIL_LIMIT: &str = "limit";
/// Detail name: the number that the project holds already, of the kind that is full (`INS-501`).
pub const DETAIL_HELD: &str = "held";
