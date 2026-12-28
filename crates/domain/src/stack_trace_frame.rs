//! The frame of a stack trace and the languages it is read from (ADR 0311).
//!
//! `Debug` of a frame prints no content, so that a trace cannot reach a log through a debug print.

use std::fmt;

mod consts;
use self::consts::{
    ARITY_MARKER, ARRAY_OPEN, DEBUG_FRAME, DEBUG_HAS_FILE, DEBUG_HAS_LINE, NAMESPACE_SEPARATOR,
    REFERENCE_MARKER,
};

/// The language of the text of a stack trace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StackLanguage {
    /// A .NET exception text (`at Namespace.Type.Method(Type arg) in File.cs:line 12`).
    CSharp,
    /// A Java exception text (`at pkg.Type.method(File.java:12)`).
    Java,
}

/// What kind of member a frame names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FrameKind {
    /// A method, function, lambda or accessor: found by its name.
    Method,
    /// An instance constructor; its name is the name of its type.
    Constructor,
    /// A static constructor or type initialiser.
    StaticConstructor,
}

/// One frame of a stack trace.
#[derive(Clone, PartialEq, Eq)]
pub struct Frame {
    /// The namespace and type that hold the member, as the source writes them: dots between the
    /// parts, no generic arity, no compiler-generated part.
    pub owner: String,
    /// The name of the member, with the compiler-generated parts taken off (`<Pay>d__4` is `Pay`).
    pub member: String,
    /// The method that holds a local function (`member` is the local function), if the frame
    /// names one.
    pub enclosing: Option<String>,
    /// What the frame names.
    pub kind: FrameKind,
    /// The types of the parameters, if the language prints them, in the short form of the source
    /// (`String` is `string`, namespaces and arity are off).
    pub parameters: Option<Vec<String>>,
    /// The path of the file as the trace gives it (a Java frame: the folder path of the package
    /// and the file name), if it names one.
    pub file: Option<String>,
    /// The one-based line, if the trace names one.
    pub line: Option<u32>,
    /// The frame names code that the compiler made (a lambda, an async state machine, a
    /// display class), so that the name found is the one of the method around it.
    pub generated: bool,
    /// The frame names an anonymous class: it has no name in the source.
    pub anonymous: bool,
}

impl Frame {
    /// The qualified name the frame prints: the owner, a dot and the member.
    #[must_use]
    pub fn qualified_name(&self) -> String {
        format!("{}{}{}", self.owner, NAMESPACE_SEPARATOR, self.member)
    }
}

impl fmt::Debug for Frame {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct(DEBUG_FRAME)
            .field(DEBUG_HAS_FILE, &self.file.is_some())
            .field(DEBUG_HAS_LINE, &self.line.is_some())
            .finish_non_exhaustive()
    }
}

/// The short form of a type name as it is written in a parameter list: namespace, generic arity
/// marker and reference marker off (a list type of the system namespace becomes `List`).
pub(crate) fn short_type_name(written: &str) -> String {
    let base = written.trim().trim_end_matches(REFERENCE_MARKER);
    let without_arguments = base.split(ARRAY_OPEN).next().unwrap_or(base);
    let name = without_arguments
        .rsplit(NAMESPACE_SEPARATOR)
        .next()
        .unwrap_or(without_arguments);
    let name = name.split(ARITY_MARKER).next().unwrap_or(name);
    let suffix = base.get(without_arguments.len()..).unwrap_or_default();
    format!("{name}{suffix}")
}
