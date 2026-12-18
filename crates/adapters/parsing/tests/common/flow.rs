//! Helpers shared by the golden tests of the `flow.scm` files (ADR 0158).

use std::path::Path;

use codeskimr_application::ports::FlowReader;
use codeskimr_domain::{FlowItem, LanguageId, LineRange};
use codeskimr_parsing::TreeSitterFlowReader;

/// The language that the scan gives a file by its extension, for the samples of the tests.
fn language_of(file: &str) -> &'static str {
    match file.rsplit_once('.').map(|(_, extension)| extension) {
        Some("rs") => "rust",
        Some("py") => "python",
        Some("java") => "java",
        Some("kt") => "kotlin",
        Some("go") => "go",
        Some("cs") => "csharp",
        Some("ts") => "typescript",
        Some("tsx") => "tsx",
        Some("js" | "jsx") => "javascript",
        Some("c" | "h") => "c",
        Some("cpp") => "cpp",
        Some("php") => "php",
        _ => "unknown",
    }
}

/// Reads the callable of `file` whose body lies inside `first..=last` (rows, counted from 0); the
/// language is the one the extension names.
pub fn read_as(file: &str, text: &str, first: u32, last: u32) -> Option<Vec<FlowItem>> {
    read_in(language_of(file), text, first, last)
}

/// Reads the callable of the language `language` whose body lies inside `first..=last`.
pub fn read_in(language: &str, text: &str, first: u32, last: u32) -> Option<Vec<FlowItem>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages");
    let language = LanguageId::new(language).expect("language");
    TreeSitterFlowReader::new(&root).read(&language, text, first..=last)
}

/// The lines `first` to `last`.
pub fn at(first: u32, last: u32) -> LineRange {
    LineRange::new(first, last)
}

/// A plain step on one line.
pub fn step(line: u32) -> FlowItem {
    FlowItem::Step(at(line, line))
}

/// What an `if` with an `else if` and a final `else` reads as when its head is on line `first`
/// and every branch has one line of its own below the other (the `else if` nests in the way that
/// `otherwise` takes).
pub fn else_if_items(first: u32, outer_last: u32, inner_last: u32) -> Vec<FlowItem> {
    let inner = FlowItem::Branch {
        condition: at(first + 2, first + 2),
        span: at(first + 2, inner_last),
        then: vec![step(first + 3)],
        otherwise: vec![step(first + 5)],
    };
    vec![FlowItem::Branch {
        condition: at(first, first),
        span: at(first, outer_last),
        then: vec![step(first + 1)],
        otherwise: vec![inner],
    }]
}

/// A loop whose head is on line `head` and that ends on line `last`, with `body` inside.
pub fn loop_over(head: u32, last: u32, body: Vec<FlowItem>) -> FlowItem {
    FlowItem::Loop {
        head: at(head, head),
        span: at(head, last),
        body,
    }
}

/// A branch without an `else` whose condition is on line `line` and that ends on line `last`.
pub fn branch_over(line: u32, last: u32, then: Vec<FlowItem>) -> FlowItem {
    FlowItem::Branch {
        condition: at(line, line),
        span: at(line, last),
        then,
        otherwise: Vec::new(),
    }
}
