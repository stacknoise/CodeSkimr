//! The names inside the value of a markup attribute (ADR 0156).
//!
//! The grammar of a markup language gives the value as one token, `"{x:Bind Model.Title}"`. The
//! pack says in `[value_names]` how a value is built; this module reads the names out of it.

use crate::consts::NAME_JOINER;
use crate::manifest::{ValueForm, ValueNames};

/// The names that `text` (the value token with its quotes) holds, in the order written. A value
/// that fits no form holds none.
#[must_use]
pub(crate) fn names_of(text: &str, rules: &ValueNames) -> Vec<String> {
    let value = text
        .trim()
        .trim_matches(|c| rules.quotes.contains(&c))
        .trim();
    let Some(form) = rules.forms.iter().find(|form| fits(value, form)) else {
        return Vec::new();
    };
    path_of(value, form)
        .split(form.separator.as_str())
        .map(str::trim)
        .filter_map(|segment| name_of(segment, rules.prefix.as_deref()))
        .collect()
}

/// The name that `segment` holds: itself, or what follows its namespace prefix (`local:Total`).
fn name_of(segment: &str, prefix: Option<&str>) -> Option<String> {
    let name = prefix
        .and_then(|separator| segment.split_once(separator))
        .filter(|(namespace, _)| is_name(namespace))
        .map_or(segment, |(_, name)| name);
    is_name(name).then(|| name.to_owned())
}

/// Whether `value` is built like `form`: it starts with its `open`, or, for a plain form, it does
/// not start with any of its `except_prefix` texts.
fn fits(value: &str, form: &ValueForm) -> bool {
    if form.open.is_empty() {
        !form
            .except_prefix
            .iter()
            .any(|text| value.starts_with(text.as_str()))
    } else {
        value.starts_with(form.open.as_str())
    }
}

/// The part of `value` after the opening text of `form` up to the first closing character, without
/// the key that may name it.
fn path_of<'v>(value: &'v str, form: &ValueForm) -> &'v str {
    let rest = value
        .strip_prefix(form.open.as_str())
        .unwrap_or(value)
        .trim_start();
    let end = rest.find(|c| form.close.contains(&c)).unwrap_or(rest.len());
    let path = rest.get(..end).unwrap_or(rest).trim();
    form.path_key
        .as_deref()
        .and_then(|key| path.strip_prefix(key))
        .unwrap_or(path)
        .trim()
}

/// Whether `text` is a plain name: letters, digits and underscores, not starting with a digit.
fn is_name(text: &str) -> bool {
    let mut chars = text.chars();
    chars
        .next()
        .is_some_and(|first| first.is_alphabetic() || first == NAME_JOINER)
        && chars.all(|c| c.is_alphanumeric() || c == NAME_JOINER)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> ValueNames {
        ValueNames {
            quotes: vec!['"', '\''],
            forms: vec![
                ValueForm {
                    open: "{x:Bind ".to_owned(),
                    except_prefix: Vec::new(),
                    close: vec![',', '}'],
                    path_key: Some("Path=".to_owned()),
                    separator: ".".to_owned(),
                },
                ValueForm {
                    open: "{Binding ".to_owned(),
                    except_prefix: Vec::new(),
                    close: vec![',', '}'],
                    path_key: Some("Path=".to_owned()),
                    separator: ".".to_owned(),
                },
                ValueForm {
                    open: String::new(),
                    except_prefix: vec!["{".to_owned()],
                    close: Vec::new(),
                    path_key: None,
                    separator: ".".to_owned(),
                },
            ],
            prefix: Some(":".to_owned()),
        }
    }

    /// Each text gives the names listed beside it, under the rules of the tests.
    fn assert_names(cases: &[(&str, &[&str])]) {
        for (text, expected) in cases {
            assert_eq!(names_of(text, &rules()), *expected, "{text}");
        }
    }

    #[test]
    fn a_plain_value_is_a_name_or_a_dotted_name() {
        assert_names(&[
            ("\"OnSave\"", &["OnSave"]),
            ("\"Demo.Pages.Main\"", &["Demo", "Pages", "Main"]),
            ("\"Save the file\"", &[]),
        ]);
    }

    #[test]
    fn a_binding_gives_the_names_of_its_path() {
        assert_names(&[
            ("\"{x:Bind Model.Title, Mode=OneWay}\"", &["Model", "Title"]),
            ("\"{Binding Path=Title}\"", &["Title"]),
            ("\"{Binding}\"", &[]),
        ]);
    }

    #[test]
    fn other_expressions_give_nothing() {
        assert_eq!(
            names_of("\"{StaticResource Key}\"", &rules()),
            Vec::<String>::new()
        );
        // A cast in front of a segment makes that segment no name; the plain ones after it stay.
        assert_eq!(
            names_of("\"{x:Bind (local:Kind)Model.Title}\"", &rules()),
            ["Title"]
        );
        assert_eq!(
            names_of("\"{Binding Mode=OneWay, Path=Title}\"", &rules()),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_namespace_prefix_is_dropped_from_a_name() {
        assert_eq!(names_of("\"local:Total\"", &rules()), ["Total"]);
        assert_eq!(names_of("\"local:Main.Item\"", &rules()), ["Main", "Item"]);
        assert_eq!(names_of("\"Save: now\"", &rules()), Vec::<String>::new());
    }
}
