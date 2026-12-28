//! Fixed values of the stack trace java reader (ADR 0311).

pub(crate) const FRAME_PREFIX: &str = "at ";
pub(crate) const NATIVE_METHOD: &str = "Native Method";
pub(crate) const UNKNOWN_SOURCE: &str = "Unknown Source";
pub(crate) const SOURCE_EXTENSION: &str = ".java";
pub(crate) const LINE_SEPARATOR: char = ':';
pub(crate) const PARAMETERS_OPEN: char = '(';
pub(crate) const PARAMETERS_CLOSE: char = ')';
pub(crate) const MODULE_SEPARATOR: char = '/';
pub(crate) const PACKAGE_SEPARATOR: char = '.';
pub(crate) const NESTED_SEPARATOR: char = '$';
pub(crate) const LAMBDA_PREFIX: &str = "lambda$";
pub(crate) const CONSTRUCTOR: &str = "<init>";
pub(crate) const STATIC_INITIALISER: &str = "<clinit>";
pub(crate) const ACCESS_PREFIX: &str = "access$";
pub(crate) const PATH_SEPARATOR: &str = "/";
