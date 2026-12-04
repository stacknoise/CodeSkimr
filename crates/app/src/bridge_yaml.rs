//! Drafts of bridge rules from `OpenAPI` files in YAML (ADR 0132). The parser of `yaml-rust2` is
//! used for its events only: its own loader copies the node of an alias, so a file of nested
//! aliases (a "billion laughs" file) would grow without bound. This reader builds the tree itself
//! and counts the nodes; an alias counts as the size of the node it points to, and a file that
//! needs more than `SUGGEST_YAML_MAX_NODES` is not read.

use std::collections::HashMap;

use serde_json::{Map, Value};
use yaml_rust2::parser::{Event, MarkedEventReceiver, Parser};
use yaml_rust2::scanner::Marker;

use crate::bridge_suggest::{Drafted, drafts_from_document};
use crate::consts::{SUGGEST_YAML_MAX_DEPTH, SUGGEST_YAML_MAX_NODES};

/// A list or a map that is being read.
enum Frame {
    List {
        items: Vec<Value>,
        anchor: usize,
        start: usize,
    },
    Map {
        entries: Map<String, Value>,
        key: Option<String>,
        anchor: usize,
        start: usize,
    },
}

/// Builds the first document of a YAML text as a JSON value, within the node limit.
#[derive(Default)]
struct Builder {
    /// Nodes built so far, copies of aliased nodes included.
    count: usize,
    /// Whether the limit was passed or the file is broken; later events are ignored.
    failed: bool,
    /// Whether it failed because a limit of size or depth was passed (#949).
    exceeded: bool,
    stack: Vec<Frame>,
    /// The aliased nodes seen so far: their value and size by anchor id.
    anchors: HashMap<usize, (Value, usize)>,
    done: Option<Value>,
}

impl Builder {
    /// Counts `size` more nodes and fails if that is too many.
    fn spend(&mut self, size: usize) {
        self.count = self.count.saturating_add(size);
        self.exceed(self.count > SUGGEST_YAML_MAX_NODES);
    }

    /// Counts a list or map that starts, and fails if it is nested too deep: a value of great depth
    /// would overflow the stack when it is cloned or dropped.
    fn open(&mut self) {
        self.spend(1);
        self.exceed(self.stack.len() >= SUGGEST_YAML_MAX_DEPTH);
    }

    /// Fails because of a limit if `over` is true.
    fn exceed(&mut self, over: bool) {
        self.exceeded |= over;
        self.failed |= over;
    }

    /// Puts a finished value into the list or map that is open, or makes it the document.
    fn add(&mut self, value: Value) {
        match self.stack.last_mut() {
            Some(Frame::List { items, .. }) => items.push(value),
            Some(Frame::Map { entries, key, .. }) => match key.take() {
                Some(name) => {
                    entries.insert(name, value);
                }
                None => {
                    *key = Some(match value {
                        Value::String(text) => text,
                        other => other.to_string(),
                    });
                }
            },
            None => self.done = Some(value),
        }
    }

    /// A finished node; remembers it if it has an anchor.
    fn finish(&mut self, value: Value, anchor: usize, start: usize) {
        if anchor != 0 {
            let size = self.count.saturating_sub(start).max(1);
            self.anchors.insert(anchor, (value.clone(), size));
        }
        self.add(value);
    }

    fn alias(&mut self, anchor: usize) {
        let Some(size) = self.anchors.get(&anchor).map(|(_, size)| *size) else {
            self.failed = true;
            return;
        };
        self.spend(size);
        if self.failed {
            return;
        }
        if let Some(copy) = self.anchors.get(&anchor).map(|(value, _)| value.clone()) {
            self.add(copy);
        }
    }

    fn close(&mut self) {
        match self.stack.pop() {
            Some(Frame::List {
                items,
                anchor,
                start,
            }) => self.finish(Value::Array(items), anchor, start),
            Some(Frame::Map {
                entries,
                anchor,
                start,
                ..
            }) => self.finish(Value::Object(entries), anchor, start),
            None => self.failed = true,
        }
    }
}

impl MarkedEventReceiver for Builder {
    fn on_event(&mut self, event: Event, _mark: Marker) {
        if self.failed {
            return;
        }
        match event {
            Event::Scalar(text, _, anchor, _) => {
                let start = self.count;
                self.spend(1);
                self.finish(Value::String(text), anchor, start);
            }
            Event::SequenceStart(anchor, _) => {
                self.open();
                self.stack.push(Frame::List {
                    items: Vec::new(),
                    anchor,
                    start: self.count,
                });
            }
            Event::MappingStart(anchor, _) => {
                self.open();
                self.stack.push(Frame::Map {
                    entries: Map::new(),
                    key: None,
                    anchor,
                    start: self.count,
                });
            }
            Event::Alias(anchor) => self.alias(anchor),
            Event::SequenceEnd | Event::MappingEnd => self.close(),
            _ => {}
        }
    }
}

/// What reading the first document of a YAML text gave.
enum Document {
    Value(Value),
    TooBig,
    Broken,
}

/// The first document of `text` as a JSON value; `TooBig` if it needs more than the node or depth
/// limit, `Broken` if the text is no YAML.
fn first_document(text: &str) -> Document {
    let mut builder = Builder::default();
    let mut parser = Parser::new_from_str(text);
    // `Parser::load` recurses once per nesting level and would overflow the stack on a deep file;
    // pulling the events one by one needs no recursion, and the builder stops us at its limits.
    while !builder.failed {
        let Ok((event, mark)) = parser.next_token() else {
            return Document::Broken;
        };
        let ended = matches!(event, Event::DocumentEnd | Event::StreamEnd);
        builder.on_event(event, mark);
        if ended {
            break;
        }
    }
    match (builder.exceeded, builder.failed, builder.done) {
        (true, ..) => Document::TooBig,
        (false, false, Some(value)) => Document::Value(value),
        _ => Document::Broken,
    }
}

/// The drafts of a YAML text, or that it is over the limits (#949) or no interface file.
pub(crate) fn read_yaml(text: &str) -> Drafted {
    match first_document(text) {
        Document::Value(value) => drafts_from_document(&value).map_or(Drafted::No, Drafted::Drafts),
        Document::TooBig => Drafted::TooBig,
        Document::Broken => Drafted::No,
    }
}

/// The drafts of an `OpenAPI` or Swagger document in YAML; `None` if `text` is no such document.
#[cfg(test)]
pub(crate) fn drafts_from_yaml(text: &str) -> Option<crate::bridge_suggest::FileDrafts> {
    match read_yaml(text) {
        Drafted::Drafts(found) => Some(found),
        Drafted::TooBig | Drafted::No => None,
    }
}
