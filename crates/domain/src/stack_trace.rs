//! A stack trace that a person pasted, read into frames (ADR 0311).
//!
//! The text is foreign input: it is cut at fixed limits, read as text only and never kept longer
//! than the request. `Debug` of the types prints counts and never content, so that a trace cannot
//! reach a log through a debug print.

use std::fmt;

use crate::stack_trace_csharp;
use crate::stack_trace_java;

/// The most bytes of text that are read; the rest is cut.
pub const MAX_TRACE_BYTES: usize = 256 * 1024;
/// The most lines that are read.
pub const MAX_TRACE_LINES: usize = 4_000;
/// The most bytes of one line that are read.
pub const MAX_TRACE_LINE_BYTES: usize = 2 * 1024;
/// The most frames that are read.
pub const MAX_TRACE_FRAMES: usize = 200;

const DEBUG_FRAME: &str = "Frame";
const DEBUG_HAS_FILE: &str = "has_file";
const DEBUG_HAS_LINE: &str = "has_line";
const DEBUG_TRACE: &str = "StackTrace";
const DEBUG_LANGUAGE: &str = "language";
const DEBUG_FRAMES: &str = "frames";
const DEBUG_CUT: &str = "cut";
const REFERENCE_MARKER: char = '&';
const ARRAY_OPEN: char = '[';
const NAMESPACE_SEPARATOR: char = '.';
const ARITY_MARKER: char = '`';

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

impl fmt::Debug for Frame {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct(DEBUG_FRAME)
            .field(DEBUG_HAS_FILE, &self.file.is_some())
            .field(DEBUG_HAS_LINE, &self.line.is_some())
            .finish_non_exhaustive()
    }
}

/// The frames of a stack trace in the order of the text (the newest call first, as both
/// languages print them).
#[derive(Clone, PartialEq, Eq)]
pub struct StackTrace {
    /// The language the text was read in.
    pub language: StackLanguage,
    /// The frames that were read.
    pub frames: Vec<Frame>,
    /// Whether text, lines or frames were cut at a limit.
    pub cut: bool,
}

impl fmt::Debug for StackTrace {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct(DEBUG_TRACE)
            .field(DEBUG_LANGUAGE, &self.language)
            .field(DEBUG_FRAMES, &self.frames.len())
            .field(DEBUG_CUT, &self.cut)
            .finish()
    }
}

impl StackTrace {
    /// Reads the text in the given language, or in the one that [`detect_language`] finds.
    /// `None` if the language is not given and not recognised. A text without frames gives a
    /// trace without frames.
    #[must_use]
    pub fn read(text: &str, language: Option<StackLanguage>) -> Option<Self> {
        let language = language.or_else(|| detect_language(text))?;
        let (lines, mut cut) = limited_lines(text);
        let mut frames = Vec::new();
        for line in lines {
            if frames.len() == MAX_TRACE_FRAMES {
                cut = true;
                break;
            }
            if let Some(frame) = read_frame(language, line) {
                frames.push(frame);
            }
        }
        Some(Self {
            language,
            frames,
            cut,
        })
    }
}

/// The language the frames of the text are written in, `None` if no line reads as a frame.
#[must_use]
pub fn detect_language(text: &str) -> Option<StackLanguage> {
    let (lines, _) = limited_lines(text);
    let (mut java, mut csharp) = (0_usize, 0_usize);
    for line in lines {
        if stack_trace_java::looks_like_frame(line) {
            java += 1;
        } else if stack_trace_csharp::looks_like_frame(line) {
            csharp += 1;
        }
    }
    match (java, csharp) {
        (0, 0) => None,
        (java, csharp) if java >= csharp => Some(StackLanguage::Java),
        _ => Some(StackLanguage::CSharp),
    }
}

fn read_frame(language: StackLanguage, line: &str) -> Option<Frame> {
    match language {
        StackLanguage::CSharp => stack_trace_csharp::read_frame(line),
        StackLanguage::Java => stack_trace_java::read_frame(line),
    }
}

/// The lines of the text within the limits, and whether anything was cut.
fn limited_lines(text: &str) -> (Vec<&str>, bool) {
    let (text, mut cut) = cut_at(text, MAX_TRACE_BYTES);
    let mut lines = Vec::new();
    for line in text.lines() {
        if lines.len() == MAX_TRACE_LINES {
            cut = true;
            break;
        }
        let (line, line_cut) = cut_at(line, MAX_TRACE_LINE_BYTES);
        cut |= line_cut;
        lines.push(line);
    }
    (lines, cut)
}

/// The text up to `limit` bytes, cut at a character border, and whether it was cut.
fn cut_at(text: &str, limit: usize) -> (&str, bool) {
    if text.len() <= limit {
        return (text, false);
    }
    let end = (0..=limit)
        .rev()
        .find(|at| text.is_char_boundary(*at))
        .unwrap_or(0);
    (&text[..end], true)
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
