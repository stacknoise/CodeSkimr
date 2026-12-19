//! Drafts of bridge rules from route attributes in code (ADR 0130): `[HttpGet("/x")]` in C#,
//! `@GetMapping("/x")` in Java and Kotlin, `#[get("/x")]` in Rust and `@app.get("/x")` in Python.
//! The file is read as text, line by line; the name of the handler is the word of the declaration
//! that follows the attribute. The server side of a draft names that file, that language and that
//! name; the client side stays empty for the user to fill in.

use codeskimr_application::config::{BridgeKind, BridgeRule, BridgeSide};

use crate::bridge_suggest::FileDrafts;
use crate::consts::{
    ROUTE_SHAPES, RouteShape, SUGGEST_ARGS_OPEN, SUGGEST_ATTR_NAME_JOIN, SUGGEST_ATTR_NAME_PREFIX,
    SUGGEST_COMMENT_STARTS, SUGGEST_CONTRACT_SEPARATOR, SUGGEST_HTTP_METHODS, SUGGEST_IDENT_EXTRA,
    SUGGEST_QUALIFIER, SUGGEST_QUOTES, SUGGEST_SYMBOL_PREFIX,
};

/// A route attribute: the method it stands for and the route text, if it has one.
struct Attribute {
    method: &'static str,
    route: Option<String>,
}

fn is_ident(letter: char) -> bool {
    letter.is_alphanumeric() || letter == SUGGEST_IDENT_EXTRA
}

/// The first text in quotes of `text`.
fn first_quoted(text: &str) -> Option<String> {
    let start = text.find(SUGGEST_QUOTES)?;
    let quote = text.get(start..)?.chars().next()?;
    let body = text.get(start + quote.len_utf8()..)?;
    let end = body.find(quote)?;
    body.get(..end).map(str::to_owned)
}

/// The attribute that `line` is, if it is a route attribute of the language `shape`.
fn attribute_of(shape: &RouteShape, line: &str) -> Option<Attribute> {
    let rest = line.strip_prefix(shape.marker)?;
    let head: String = rest
        .chars()
        .take_while(|letter| is_ident(*letter) || *letter == SUGGEST_QUALIFIER)
        .collect();
    let segment = head.rsplit(SUGGEST_QUALIFIER).next()?;
    let bare = segment
        .strip_prefix(shape.strip_prefix)?
        .strip_suffix(shape.strip_suffix)?
        .to_lowercase();
    let method = SUGGEST_HTTP_METHODS.iter().find(|known| **known == bare)?;
    let arguments = rest.get(head.len()..)?.strip_prefix(SUGGEST_ARGS_OPEN);
    Some(Attribute {
        method,
        route: arguments.and_then(first_quoted),
    })
}

/// Whether `line` may stand between an attribute and its declaration.
fn is_between(shape: &RouteShape, line: &str) -> bool {
    line.is_empty()
        || line.starts_with(shape.marker)
        || SUGGEST_COMMENT_STARTS
            .iter()
            .any(|start| line.starts_with(start))
}

/// The name that the declaration `line` of the language `shape` declares.
fn declared_name(shape: &RouteShape, line: &str) -> Option<String> {
    if shape.declares.is_empty() {
        let head = line.split_once(SUGGEST_ARGS_OPEN)?.0;
        let name = head.trim_end().rsplit(|letter| !is_ident(letter)).next()?;
        return (!name.is_empty()).then(|| name.to_owned());
    }
    let mut words = line
        .split(|letter| !is_ident(letter))
        .filter(|word| !word.is_empty());
    words.find(|word| shape.declares.contains(word))?;
    words.next().map(str::to_owned)
}

/// The slug of a route: its runs of letters and digits in lower case.
fn slug(route: &str) -> Vec<String> {
    route
        .split(|letter: char| !letter.is_alphanumeric())
        .filter(|part| !part.is_empty())
        .map(str::to_lowercase)
        .collect()
}

fn draft(shape: &RouteShape, path: &str, method: &str, route: &str, handler: &str) -> BridgeRule {
    let mut parts = vec![[SUGGEST_ATTR_NAME_PREFIX, method].concat()];
    parts.extend(slug(route));
    BridgeRule {
        name: parts.join(SUGGEST_ATTR_NAME_JOIN),
        kind: BridgeKind::Route,
        contract: [
            method.to_uppercase().as_str(),
            SUGGEST_CONTRACT_SEPARATOR,
            route,
        ]
        .concat(),
        provider: BridgeSide {
            language: Some(shape.language.to_owned()),
            paths: vec![path.to_owned()],
            symbols: vec![[SUGGEST_SYMBOL_PREFIX, handler].concat()],
            ..BridgeSide::default()
        },
        consumer: BridgeSide::default(),
        reason: None,
    }
}

/// The language of the source file `path`, `None` for a file that is not read.
fn shape_of(path: &str) -> Option<&'static RouteShape> {
    let lower = path.to_lowercase();
    ROUTE_SHAPES
        .iter()
        .find(|shape| lower.ends_with(shape.extension))
}

/// Whether the file name `name` is a source file of a language that is read.
pub(crate) fn is_source_file(name: &str) -> bool {
    shape_of(name).is_some()
}

/// The drafts of the route attributes of the source file `path` with the text `text`. An
/// attribute without a route text or without a declaration after it is counted in `skipped`.
pub(crate) fn drafts_from_code(path: &str, text: &str) -> FileDrafts {
    let mut found = FileDrafts {
        drafts: Vec::new(),
        skipped: 0,
    };
    let Some(shape) = shape_of(path) else {
        return found;
    };
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    for (index, line) in lines.iter().enumerate() {
        let Some(attribute) = attribute_of(shape, line) else {
            continue;
        };
        let handler = lines
            .iter()
            .skip(index + 1)
            .find(|next| !is_between(shape, next))
            .and_then(|next| declared_name(shape, next));
        match attribute.route.zip(handler) {
            Some((route, name)) => {
                found
                    .drafts
                    .push(draft(shape, path, attribute.method, &route, &name));
            }
            None => found.skipped += 1,
        }
    }
    found
}
