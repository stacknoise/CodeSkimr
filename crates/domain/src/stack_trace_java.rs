//! The reader for the frames of a Java exception text (ADR 0311).
//!
//! A frame reads `at pkg.Outer$Inner.method(File.java:12)`. The class is cut into package and
//! types, `$` becomes a dot, the numbers of anonymous classes are taken off, a lambda
//! (`lambda$run$0`) is taken back to the method around it and `<init>` becomes the constructor of
//! the type. A Java frame prints no parameter types. The reader scans the text once and uses no
//! pattern engine.

use crate::stack_trace_frame::{Frame, FrameKind};

const FRAME_PREFIX: &str = "at ";
const NATIVE_METHOD: &str = "Native Method";
const UNKNOWN_SOURCE: &str = "Unknown Source";
const SOURCE_EXTENSION: &str = ".java";
const LINE_SEPARATOR: char = ':';
const PARAMETERS_OPEN: char = '(';
const PARAMETERS_CLOSE: char = ')';
const MODULE_SEPARATOR: char = '/';
const PACKAGE_SEPARATOR: char = '.';
const NESTED_SEPARATOR: char = '$';
const LAMBDA_PREFIX: &str = "lambda$";
const CONSTRUCTOR: &str = "<init>";
const STATIC_INITIALISER: &str = "<clinit>";
const ACCESS_PREFIX: &str = "access$";
const PATH_SEPARATOR: &str = "/";

/// Whether the line reads like a frame of a Java exception text.
pub(crate) fn looks_like_frame(line: &str) -> bool {
    let Some(call) = line.trim().strip_prefix(FRAME_PREFIX) else {
        return false;
    };
    call.rsplit_once(PARAMETERS_OPEN)
        .and_then(|(_, inner)| inner.strip_suffix(PARAMETERS_CLOSE))
        .is_some_and(|inner| {
            inner.contains(SOURCE_EXTENSION) || inner == NATIVE_METHOD || inner == UNKNOWN_SOURCE
        })
}

/// The frame of the line, `None` if the line is no frame.
pub(crate) fn read_frame(line: &str) -> Option<Frame> {
    let call = line.trim().strip_prefix(FRAME_PREFIX)?;
    let (head, inner) = call.rsplit_once(PARAMETERS_OPEN)?;
    let inner = inner.strip_suffix(PARAMETERS_CLOSE)?;
    let head = head
        .rsplit_once(MODULE_SEPARATOR)
        .map_or(head, |(_, name)| name);
    let (class, method) = head.rsplit_once(PACKAGE_SEPARATOR)?;
    let (file_name, line) = read_location(inner);
    let owner = read_owner(class);
    let (member, kind, generated) = read_member(method, &owner.types);
    let file = file_name.map(|name| source_path(&owner.package, name));
    Some(Frame {
        owner: owner.name(),
        member,
        enclosing: None,
        kind,
        parameters: None,
        file,
        line,
        generated: generated || method.starts_with(ACCESS_PREFIX),
        anonymous: owner.anonymous,
    })
}

struct Owner {
    package: String,
    types: Vec<String>,
    anonymous: bool,
}

impl Owner {
    fn name(&self) -> String {
        let separator = PACKAGE_SEPARATOR.to_string();
        let mut parts: Vec<&str> = Vec::new();
        if !self.package.is_empty() {
            parts.push(&self.package);
        }
        let types = self.types.join(&separator);
        parts.push(&types);
        parts.join(&separator)
    }
}

/// The package, the types (outer first) and whether an anonymous class was among them.
fn read_owner(class: &str) -> Owner {
    let mut package = Vec::new();
    let mut types = Vec::new();
    let mut anonymous = false;
    for segment in class.split(PACKAGE_SEPARATOR) {
        if types.is_empty() && segment.chars().next().is_some_and(char::is_lowercase) {
            package.push(segment);
            continue;
        }
        for (index, part) in segment.split(NESTED_SEPARATOR).enumerate() {
            if part.chars().all(|ch| ch.is_ascii_digit()) && (index > 0 || !part.is_empty()) {
                anonymous = true;
            } else if !part.is_empty() {
                types.push(part.to_owned());
            }
        }
    }
    Owner {
        package: package.join(&PACKAGE_SEPARATOR.to_string()),
        types,
        anonymous,
    }
}

fn read_member(method: &str, types: &[String]) -> (String, FrameKind, bool) {
    let type_name = types.last().cloned().unwrap_or_default();
    if method == CONSTRUCTOR {
        (type_name, FrameKind::Constructor, false)
    } else if method == STATIC_INITIALISER {
        (type_name, FrameKind::StaticConstructor, false)
    } else if let Some(rest) = method.strip_prefix(LAMBDA_PREFIX) {
        let name = rest.split(NESTED_SEPARATOR).next().unwrap_or(rest);
        (name.to_owned(), FrameKind::Method, true)
    } else {
        (method.to_owned(), FrameKind::Method, false)
    }
}

/// The file name and the line from `File.java:12`; neither for `Native Method` and
/// `Unknown Source`.
fn read_location(inner: &str) -> (Option<&str>, Option<u32>) {
    if inner == NATIVE_METHOD || inner == UNKNOWN_SOURCE {
        return (None, None);
    }
    match inner.rsplit_once(LINE_SEPARATOR) {
        Some((name, number)) => (Some(name), number.trim().parse().ok()),
        None => (Some(inner), None),
    }
}

fn source_path(package: &str, file_name: &str) -> String {
    if package.is_empty() {
        file_name.to_owned()
    } else {
        let folders = package.replace(PACKAGE_SEPARATOR, PATH_SEPARATOR);
        format!("{folders}{PATH_SEPARATOR}{file_name}")
    }
}
