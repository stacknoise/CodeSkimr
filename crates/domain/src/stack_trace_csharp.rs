//! The reader for the frames of a .NET exception text (ADR 0311).
//!
//! A frame reads `at Namespace.Type.Method(Type arg, Type arg) in /path/File.cs:line 12`. The
//! names that the compiler makes (`<Pay>d__4.MoveNext`, `<>c__DisplayClass0_0.<Run>b__0`,
//! `<Run>g__Local|0_0`, `.ctor`) are taken back to the name in the source. The reader scans the
//! text once and uses no pattern engine.

use crate::stack_trace_frame::{Frame, FrameKind, short_type_name};

const FRAME_PREFIX: &str = "at ";
const LOCATION_SEPARATOR: &str = ") in ";
const LINE_MARKER: &str = ":line ";
const PARAMETER_SEPARATOR: &str = ", ";
const CONSTRUCTOR_SUFFIXES: [(&str, FrameKind); 4] = [
    ("..ctor", FrameKind::Constructor),
    (".ctor", FrameKind::Constructor),
    ("..cctor", FrameKind::StaticConstructor),
    (".cctor", FrameKind::StaticConstructor),
];
const LOCAL_FUNCTION_MARKER: &str = "g__";
const LOCAL_FUNCTION_END: char = '|';
const ANGLE_OPEN: char = '<';
const ANGLE_CLOSE: char = '>';
const SEGMENT_SEPARATOR: char = '.';
const PARAMETERS_OPEN: char = '(';
const PARAMETERS_CLOSE: char = ')';
const GENERIC_OPEN: char = '[';
const GENERIC_CLOSE: char = ']';
const ARITY_MARK: char = '`';
const PARAMETER_NAME_SEPARATOR: char = ' ';
const NAME_FILLER: char = '_';
const ACCESSOR_PREFIXES: [&str; 2] = ["get_", "set_"];

/// Whether the line reads like a frame of a .NET exception text.
pub(crate) fn looks_like_frame(line: &str) -> bool {
    line.trim_start()
        .strip_prefix(FRAME_PREFIX)
        .is_some_and(|call| {
            call.contains(PARAMETERS_OPEN) && call.trim_end().ends_with(PARAMETERS_CLOSE)
                || call.contains(LOCATION_SEPARATOR)
        })
}

/// The frame of the line, `None` if the line is no frame.
pub(crate) fn read_frame(line: &str) -> Option<Frame> {
    let body = line.trim().strip_prefix(FRAME_PREFIX)?;
    let (call, location) = split_location(body);
    let open = call.find(PARAMETERS_OPEN)?;
    let parameters = call[open + 1..].strip_suffix(PARAMETERS_CLOSE)?;
    let head = read_head(&call[..open])?;
    Some(Frame {
        owner: head.owner,
        member: head.member,
        enclosing: head.enclosing,
        kind: head.kind,
        parameters: Some(read_parameters(parameters)),
        file: location.as_ref().map(|(path, _)| path.clone()),
        line: location.map(|(_, line)| line),
        generated: head.generated,
        anonymous: false,
    })
}

/// The call part of a frame and the path and line after `in`, if there are any.
fn split_location(body: &str) -> (&str, Option<(String, u32)>) {
    let Some(at) = body.find(LOCATION_SEPARATOR) else {
        return (body.trim_end(), None);
    };
    let call = &body[..=at];
    let location = body[at + LOCATION_SEPARATOR.len()..].trim();
    let parsed = location
        .rsplit_once(LINE_MARKER)
        .and_then(|(path, number)| {
            number
                .trim()
                .parse::<u32>()
                .ok()
                .map(|line| (path.to_owned(), line))
        });
    (call, parsed)
}

fn read_parameters(list: &str) -> Vec<String> {
    list.split(PARAMETER_SEPARATOR)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(|text| {
            let kind = text
                .rsplit_once(PARAMETER_NAME_SEPARATOR)
                .map_or(text, |(kind, _)| kind);
            short_type_name(kind)
        })
        .collect()
}

struct Head {
    owner: String,
    member: String,
    enclosing: Option<String>,
    kind: FrameKind,
    generated: bool,
}

/// The owner, member and kind of the name before the parameter list.
fn read_head(written: &str) -> Option<Head> {
    let written = strip_generic_arguments(written);
    let (rest, kind) = CONSTRUCTOR_SUFFIXES
        .iter()
        .find_map(|(suffix, kind)| written.strip_suffix(suffix).map(|rest| (rest, *kind)))
        .unwrap_or((written, FrameKind::Method));
    let segments: Vec<&str> = rest
        .split(SEGMENT_SEPARATOR)
        .filter(|segment| !segment.is_empty())
        .collect();
    let first_generated = segments
        .iter()
        .position(|segment| segment.starts_with(ANGLE_OPEN));
    match (first_generated, kind) {
        (Some(at), _) => generated_head(&segments, at, kind),
        (None, FrameKind::Method) => plain_head(&segments),
        (None, _) => constructor_head(&segments, kind),
    }
}

fn plain_head(segments: &[&str]) -> Option<Head> {
    let (member, owner) = segments.split_last()?;
    let accessor = ACCESSOR_PREFIXES
        .iter()
        .find_map(|prefix| member.strip_prefix(prefix));
    Some(Head {
        owner: join_owner(owner),
        member: accessor.unwrap_or(member).to_owned(),
        enclosing: None,
        kind: FrameKind::Method,
        generated: false,
    })
}

fn constructor_head(segments: &[&str], kind: FrameKind) -> Option<Head> {
    let name = clean_segment(segments.last()?);
    Some(Head {
        owner: join_owner(segments),
        member: name,
        enclosing: None,
        kind,
        generated: false,
    })
}

/// A frame of code that the compiler made: the owner is what stands before the first generated
/// segment, the member is the name between the angle brackets.
fn generated_head(segments: &[&str], at: usize, kind: FrameKind) -> Option<Head> {
    let (owner, generated) = segments.split_at_checked(at)?;
    let name = generated.iter().find_map(|segment| angle_name(segment))?;
    let local = generated
        .iter()
        .find_map(|segment| local_function_name(segment));
    let (member, enclosing) = match local {
        Some(local) => (local, Some(name)),
        None => (name, None),
    };
    Some(Head {
        owner: join_owner(owner),
        member,
        enclosing,
        kind,
        generated: true,
    })
}

/// The name between the first pair of angle brackets that holds a name (`<Pay>d__4`,
/// `<<Main>$>b__32`); `<>c__DisplayClass0_0` holds none.
fn angle_name(segment: &str) -> Option<String> {
    let mut start = None;
    for (at, ch) in segment.char_indices() {
        match ch {
            ANGLE_OPEN => start = Some(at + ch.len_utf8()),
            ANGLE_CLOSE => {
                let name = start.take().and_then(|from| segment.get(from..at));
                if let Some(name) = name.filter(|name| is_plain_name(name)) {
                    return Some(name.to_owned());
                }
            }
            _ => {}
        }
    }
    None
}

fn is_plain_name(name: &str) -> bool {
    !name.is_empty() && name.chars().all(is_name_char)
}

fn local_function_name(segment: &str) -> Option<String> {
    let (_, after) = segment.split_once(LOCAL_FUNCTION_MARKER)?;
    let name = after.split(LOCAL_FUNCTION_END).next()?;
    (!name.is_empty()).then(|| name.to_owned())
}

fn is_name_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == NAME_FILLER
}

fn clean_segment(segment: &str) -> String {
    segment
        .split(ARITY_MARK)
        .next()
        .unwrap_or(segment)
        .to_owned()
}

fn join_owner(segments: &[&str]) -> String {
    segments
        .iter()
        .map(|segment| clean_segment(segment))
        .collect::<Vec<_>>()
        .join(&SEGMENT_SEPARATOR.to_string())
}

/// The name without the generic arguments of the method (`First[TSource]`).
fn strip_generic_arguments(written: &str) -> &str {
    match (
        written.rfind(GENERIC_OPEN),
        written.ends_with(GENERIC_CLOSE),
    ) {
        (Some(at), true) => &written[..at],
        _ => written,
    }
}
