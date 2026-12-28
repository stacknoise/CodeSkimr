//! What a markup file says about the class it belongs to (ADR 0284): the class that its root
//! element names (`x:Class`) and whether a binding stands in a template with a source of its own.

use std::collections::{HashMap, HashSet};

use tree_sitter::Node;

use crate::consts::{
    IDENTIFIER_JOINER, NAMESPACE_END, PROPERTY_ELEMENT_MARK, QUOTE_MARKS,
    XML_ATTRIBUTE as ATTRIBUTE, XML_ATTRIBUTE_VALUE as ATTRIBUTE_VALUE, XML_ELEMENT as ELEMENT,
    XML_ELEMENT_NAME as ELEMENT_NAME, XML_EMPTY_TAG as EMPTY_TAG, XML_START_TAG as START_TAG,
};
use crate::manifest::ValueNames;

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

/// The namespace that each prefix of the document is bound to (`xmlns:local="using:Demo.Views"`
/// binds `local` to `Demo.Views`); a value that no scheme of the pack introduces binds nothing
/// (ADR 0306).
pub(crate) fn namespaces(
    root: Node<'_>,
    source: &str,
    rules: &ValueNames,
) -> HashMap<String, String> {
    let mut found = HashMap::new();
    if let Some(start) = rules.namespace_attribute.as_deref() {
        collect_namespaces(root, source, (start, rules), &mut found);
    }
    found
}

fn collect_namespaces(
    node: Node<'_>,
    source: &str,
    (start, rules): (&str, &ValueNames),
    found: &mut HashMap<String, String>,
) {
    if node.kind() == ATTRIBUTE
        && let Some((key, value)) = attribute_parts(node, source)
        && let Some(prefix) = key.strip_prefix(start)
        && let Some(namespace) = namespace_of(value.trim_matches(QUOTE_MARKS), rules)
    {
        found.entry(prefix.to_owned()).or_insert(namespace);
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect_namespaces(child, source, (start, rules), found);
    }
}

/// The namespace that a value names: what follows its scheme, up to a `;`.
fn namespace_of(value: &str, rules: &ValueNames) -> Option<String> {
    let rest = rules
        .namespace_schemes
        .iter()
        .find_map(|scheme| value.strip_prefix(scheme.as_str()))?;
    let namespace = rest.split(NAMESPACE_END).next()?.trim();
    (!namespace.is_empty()).then(|| namespace.to_owned())
}

/// An element that the build gives a field in the class of its page (ADR 0294).
pub(crate) struct NamedElement<'t> {
    /// The value of the name attribute.
    pub name: String,
    /// The element name without its prefix: the type of the field.
    pub element: String,
    /// The tag that carries the name.
    pub tag: Node<'t>,
    /// The attribute value node, where the name is written.
    pub value: Node<'t>,
}

/// The elements below `node` that carry the `rules.name_attribute`, in document order. Elements
/// inside a template are left out: their names belong to the template, not to the class.
pub(crate) fn named_elements<'t>(
    node: Node<'t>,
    source: &str,
    rules: &ValueNames,
) -> Vec<NamedElement<'t>> {
    let mut found = Vec::new();
    collect_named(node, source, rules, &mut found, true);
    // A name that stands twice counts once: the build would not compile it, the first one stays.
    let mut seen = HashSet::new();
    found.retain(|element| seen.insert(element.name.clone()));
    found
}

fn collect_named<'t>(
    node: Node<'t>,
    source: &str,
    rules: &ValueNames,
    found: &mut Vec<NamedElement<'t>>,
    first_element: bool,
) {
    let mut inside = first_element;
    if node.kind() == ELEMENT {
        // The root element is the page itself: a data type on it does not make it a template.
        if !first_element && has_own_source(node, source, rules) {
            return;
        }
        found.extend(named_element(node, source, rules));
        inside = false;
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect_named(child, source, rules, found, inside);
    }
}

/// The name of one element, if its tag carries the name attribute with a plain name.
fn named_element<'t>(
    element: Node<'t>,
    source: &str,
    rules: &ValueNames,
) -> Option<NamedElement<'t>> {
    let attribute = rules.name_attribute.as_deref()?;
    let mut cursor = element.walk();
    let tag = element
        .children(&mut cursor)
        .find(|child| matches!(child.kind(), START_TAG | EMPTY_TAG))?;
    let mut inner = tag.walk();
    let children: Vec<Node<'t>> = tag.children(&mut inner).collect();
    let tag_name = children.iter().find(|child| child.kind() == ELEMENT_NAME)?;
    let written = source.get(tag_name.byte_range())?.trim();
    let element_name = match rules.prefix.as_deref() {
        Some(prefix) => written.rsplit(prefix).next().unwrap_or(written),
        None => written,
    };
    if element_name.contains(PROPERTY_ELEMENT_MARK) {
        return None;
    }
    let (value, text) = children
        .iter()
        .filter(|child| child.kind() == ATTRIBUTE)
        .find_map(|child| {
            let (key, text) = attribute_parts(*child, source)?;
            (key == attribute).then(|| Some((value_node(*child)?, text)))?
        })?;
    let name = text.trim_matches(QUOTE_MARKS);
    let plain = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || c == IDENTIFIER_JOINER);
    plain.then(|| NamedElement {
        name: name.to_owned(),
        element: element_name.to_owned(),
        tag,
        value,
    })
}

/// The node of the value of an attribute.
fn value_node(attribute: Node<'_>) -> Option<Node<'_>> {
    let mut cursor = attribute.walk();
    attribute
        .children(&mut cursor)
        .find(|child| child.kind() == ATTRIBUTE_VALUE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grammar::builtin;

    fn rules() -> ValueNames {
        ValueNames {
            namespace_attribute: Some("xmlns:".to_owned()),
            namespace_schemes: vec!["using:".to_owned(), "clr-namespace:".to_owned()],
            ..ValueNames::default()
        }
    }

    #[test]
    fn a_prefix_is_bound_by_a_using_or_clr_namespace_value_and_by_no_other() {
        let source = "<Page xmlns=\"http://schemas.example/ui\" xmlns:x=\"http://schemas.example/x\" \
            xmlns:a=\"using:Demo.Alpha\" xmlns:b=\"clr-namespace:Demo.Beta;assembly=Demo\"><Inner xmlns:c=\"using:Demo.Gamma\"/></Page>";
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&builtin("xml").expect("xml grammar"))
            .expect("language");
        let tree = parser.parse(source, None).expect("tree");
        let found = namespaces(tree.root_node(), source, &rules());
        let mut listed: Vec<(&str, &str)> = found
            .iter()
            .map(|(prefix, namespace)| (prefix.as_str(), namespace.as_str()))
            .collect();
        listed.sort_unstable();
        assert_eq!(
            listed,
            [("a", "Demo.Alpha"), ("b", "Demo.Beta"), ("c", "Demo.Gamma")]
        );
    }
}
