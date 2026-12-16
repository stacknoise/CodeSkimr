//! The shape of the answers of the list tools (ADR 0240): `detail` asks for shorter items,
//! `fields` names the fields the items keep, and every such answer says how large it is in tokens,
//! roughly. Both arguments are taken off before the tool parses its own, like `refresh`, so no
//! tool knows them; the lists stay as the tool made them unless the caller asks.

use rmcp::model::{JsonObject, Tool};
use serde_json::Value;

use crate::consts::{
    ANSWER_APPROX_TOKENS, ARG_DETAIL, ARG_FIELDS, COMPACT_LISTS, DETAIL_COMPACT, DETAIL_MODES,
    DETAIL_NORMAL, SCHEMA_ARRAY, SCHEMA_DESCRIPTION, SCHEMA_ENUM, SCHEMA_ITEMS, SCHEMA_PROPERTIES,
    SCHEMA_STRING, SCHEMA_TYPE, SHAPE_BYTES_PER_TOKEN,
};
use crate::error::McpError;

/// How a caller wants the items of the lists.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Shape {
    compact: bool,
    fields: Option<Vec<String>>,
}

/// Whether the tool has lists that `detail` and `fields` shape.
pub(crate) fn takes_shape(name: &str) -> bool {
    COMPACT_LISTS.iter().any(|(tool, _, _)| *tool == name)
}

/// Adds the arguments `detail` and `fields` to the schema of a tool (they are no part of the
/// argument types).
pub(crate) fn add_properties(tool: &mut Tool, (detail_text, fields_text): (&str, &str)) {
    let mut detail = JsonObject::new();
    detail.insert(SCHEMA_TYPE.to_owned(), Value::from(SCHEMA_STRING));
    detail.insert(SCHEMA_ENUM.to_owned(), Value::from(DETAIL_MODES.to_vec()));
    detail.insert(SCHEMA_DESCRIPTION.to_owned(), Value::from(detail_text));
    let mut items = JsonObject::new();
    items.insert(SCHEMA_TYPE.to_owned(), Value::from(SCHEMA_STRING));
    let mut fields = JsonObject::new();
    fields.insert(SCHEMA_TYPE.to_owned(), Value::from(SCHEMA_ARRAY));
    fields.insert(SCHEMA_ITEMS.to_owned(), Value::Object(items));
    fields.insert(SCHEMA_DESCRIPTION.to_owned(), Value::from(fields_text));
    let schema = std::sync::Arc::make_mut(&mut tool.input_schema);
    if let Some(Value::Object(properties)) = schema.get_mut(SCHEMA_PROPERTIES) {
        properties.insert(ARG_DETAIL.to_owned(), Value::Object(detail));
        properties.insert(ARG_FIELDS.to_owned(), Value::Object(fields));
    }
}

/// Takes `detail` and `fields` off the arguments of a tool that takes them.
///
/// # Errors
/// `MCP-101` for a `detail` that is no mode or a `fields` that is no list of names.
pub(crate) fn take(
    name: &str,
    arguments: Option<JsonObject>,
) -> Result<(Option<JsonObject>, Shape), McpError> {
    let (true, Some(mut arguments)) = (takes_shape(name), arguments.clone()) else {
        return Ok((arguments, Shape::default()));
    };
    let compact = match arguments.remove(ARG_DETAIL) {
        None | Some(Value::Null) => false,
        Some(Value::String(text)) if text == DETAIL_NORMAL => false,
        Some(Value::String(text)) if text == DETAIL_COMPACT => true,
        Some(other) => return Err(McpError::ArgumentsInvalid(other.to_string())),
    };
    let fields = match arguments.remove(ARG_FIELDS) {
        None | Some(Value::Null) => None,
        Some(Value::Array(names)) => Some(names_of(names)?),
        Some(other) => return Err(McpError::ArgumentsInvalid(other.to_string())),
    };
    Ok((Some(arguments), Shape { compact, fields }))
}

fn names_of(names: Vec<Value>) -> Result<Vec<String>, McpError> {
    names
        .into_iter()
        .map(|name| match name {
            Value::String(text) => Ok(text),
            other => Err(McpError::ArgumentsInvalid(other.to_string())),
        })
        .collect()
}

/// The answer of `name` shaped as asked, with its size in tokens. `fields` wins over `compact`.
pub(crate) fn apply(name: &str, mut answer: Value, shape: &Shape) -> Value {
    if !takes_shape(name) {
        return answer;
    }
    for (tool, key, kept) in COMPACT_LISTS {
        if tool == name {
            cut_list(&mut answer, key, wanted(shape, kept));
        }
    }
    let tokens = answer_tokens(&answer);
    if let Some(object) = answer.as_object_mut() {
        object.insert(ANSWER_APPROX_TOKENS.to_owned(), Value::from(tokens));
    }
    answer
}

/// The fields the items keep: the named ones, else those of `compact`, else all (`None`).
fn wanted<'a>(shape: &'a Shape, kept: &'a [&'a str]) -> Option<Vec<&'a str>> {
    match (&shape.fields, shape.compact) {
        (Some(fields), _) => Some(fields.iter().map(String::as_str).collect()),
        (None, true) => Some(kept.to_vec()),
        (None, false) => None,
    }
}

/// Cuts the items of the list `key` of the answer to the wanted fields.
fn cut_list(answer: &mut Value, key: &str, wanted: Option<Vec<&str>>) {
    let (Some(wanted), Some(Value::Array(items))) = (wanted, answer.get_mut(key)) else {
        return;
    };
    for item in items {
        keep(item, &wanted);
    }
}

/// Drops from an item the fields that are not wanted.
fn keep(item: &mut Value, wanted: &[&str]) {
    if let Some(fields) = item.as_object_mut() {
        fields.retain(|key, _| wanted.contains(&key.as_str()));
    }
}

/// The size of the answer in tokens, roughly: its bytes as JSON over the bytes of a token.
fn answer_tokens(answer: &Value) -> usize {
    answer.to_string().len().div_ceil(SHAPE_BYTES_PER_TOKEN)
}

#[cfg(test)]
#[path = "shape_tests.rs"]
mod tests;
