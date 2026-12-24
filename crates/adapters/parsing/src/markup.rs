//! What a markup file says about the class it belongs to (ADR 0284): the class that its root
//! element names (`x:Class`) and whether a binding stands in a template with a source of its own.

use tree_sitter::Node;

use crate::consts::QUOTE_MARKS;
use crate::manifest::ValueNames;

/// Node kinds of the XML grammar that the markup packs use.
const ATTRIBUTE: &str = "Attribute";
const ATTRIBUTE_VALUE: &str = "AttValue";
const ELEMENT: &str = "element";
const ELEMENT_NAME: &str = "Name";
const START_TAG: &str = "STag";

/// The simple name of the class that the first attribute named `rules.class_attribute` gives, in
/// document order: the root element comes first, so this is its class.
pub(crate) fn page_class(
    root: Node<'_>,
    source: &str,
    rules: &ValueNames,
    separator: &str,
) -> Option<String> {
    let attribute = rules.class_attribute.as_deref()?;
    let value = find_attribute(root, source, attribute)?;
    let last = value.rsplit(separator).next()?.trim();
    (!last.is_empty()).then(|| last.to_owned())
}

/// The value, without its quotes, of the first attribute `name` below `node`.
fn find_attribute<'s>(node: Node<'_>, source: &'s str, name: &str) -> Option<&'s str> {
    if node.kind() == ATTRIBUTE {
        let (key, value) = attribute_parts(node, source)?;
        if key == name {
            return Some(value.trim_matches(QUOTE_MARKS));
        }
    }
    let mut cursor = node.walk();
    node.children(&mut cursor)
        .find_map(|child| find_attribute(child, source, name))
}

/// The name and the value (with its quotes) of an attribute node.
fn attribute_parts<'s>(attribute: Node<'_>, source: &'s str) -> Option<(&'s str, &'s str)> {
    let mut cursor = attribute.walk();
    let children: Vec<Node<'_>> = attribute.children(&mut cursor).collect();
    let name = children.iter().find(|child| child.kind() == ELEMENT_NAME)?;
    let value = children
        .iter()
        .find(|child| child.kind() == ATTRIBUTE_VALUE)?;
    Some((
        source.get(name.byte_range())?.trim(),
        source.get(value.byte_range())?.trim(),
    ))
}

/// Whether `node` stands inside an element that has a source of its own: one of the
/// `rules.template_elements`, or an element with the `rules.data_type_attribute`.
pub(crate) fn inside_template(node: Node<'_>, source: &str, rules: &ValueNames) -> bool {
    let mut current = node.parent();
    while let Some(ancestor) = current {
        if ancestor.kind() == ELEMENT && has_own_source(ancestor, source, rules) {
            return true;
        }
        current = ancestor.parent();
    }
    false
}

/// Whether the start tag of `element` names a template or carries the data type attribute.
fn has_own_source(element: Node<'_>, source: &str, rules: &ValueNames) -> bool {
    let mut cursor = element.walk();
    let Some(tag) = element
        .children(&mut cursor)
        .find(|child| child.kind() == START_TAG)
    else {
        return false;
    };
    let mut inner = tag.walk();
    tag.children(&mut inner).any(|child| match child.kind() {
        ELEMENT_NAME => source.get(child.byte_range()).is_some_and(|text| {
            rules
                .template_elements
                .iter()
                .any(|template| template == text.trim())
        }),
        ATTRIBUTE => attribute_parts(child, source)
            .is_some_and(|(key, _)| rules.data_type_attribute.as_deref() == Some(key)),
        _ => false,
    })
}
