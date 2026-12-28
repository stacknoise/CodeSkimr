//! Fixed values of the stack trace csharp reader (ADR 0311).

use crate::stack_trace_frame::FrameKind;

pub(crate) const FRAME_PREFIX: &str = "at ";
pub(crate) const LOCATION_SEPARATOR: &str = ") in ";
pub(crate) const LINE_MARKER: &str = ":line ";
pub(crate) const PARAMETER_SEPARATOR: &str = ", ";
pub(crate) const CONSTRUCTOR_SUFFIXES: [(&str, FrameKind); 4] = [
    ("..ctor", FrameKind::Constructor),
    (".ctor", FrameKind::Constructor),
    ("..cctor", FrameKind::StaticConstructor),
    (".cctor", FrameKind::StaticConstructor),
];
pub(crate) const LOCAL_FUNCTION_MARKER: &str = "g__";
pub(crate) const LOCAL_FUNCTION_END: char = '|';
pub(crate) const ANGLE_OPEN: char = '<';
pub(crate) const ANGLE_CLOSE: char = '>';
pub(crate) const SEGMENT_SEPARATOR: char = '.';
pub(crate) const PARAMETERS_OPEN: char = '(';
pub(crate) const PARAMETERS_CLOSE: char = ')';
pub(crate) const GENERIC_OPEN: char = '[';
pub(crate) const GENERIC_CLOSE: char = ']';
pub(crate) const ARITY_MARK: char = '`';
pub(crate) const PARAMETER_NAME_SEPARATOR: char = ' ';
pub(crate) const NAME_FILLER: char = '_';
pub(crate) const ACCESSOR_PREFIXES: [&str; 2] = ["get_", "set_"];
