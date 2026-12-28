//! The names inside the value of a markup attribute (ADR 0156).
//!
//! The grammar of a markup language gives the value as one token, `"{x:Bind Model.Title}"`. The
//! pack says in `[value_names]` how a value is built; this module reads the names out of it.

use crate::consts::{
    ASSIGN_SIGN, CLOSE_BRACKET, NAME_JOINER, OPEN_BRACKET, QUOTE_MARKS, WORD_BREAK,
};
use crate::manifest::{ValueForm, ValueNames};

/// A name in a markup value and the namespace prefix written in front of it (`local` of
/// `local:Total`), if there is one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MarkupName {
    /// The name without its prefix.
    pub name: String,
    /// The prefix in front of it.
    pub prefix: Option<String>,
    /// The prefix of the name right in front of it, if that one has a prefix and is joined to this
    /// one by a dot: a member of a type behind a prefix (`local:Panel.Spacing`).
    pub member_of: Option<String>,
}

/// The names that `text` (the value token with its quotes) holds, in the order written. A value
/// that fits no form holds none.
#[cfg(test)]
#[must_use]
pub(crate) fn names_of(text: &str, rules: &ValueNames) -> Vec<String> {
    prefixed_names_of(text, rules)
        .into_iter()
        .map(|found| found.name)
        .collect()
}

/// The names that `text` holds, each with the prefix in front of it (ADR 0306).
#[must_use]
pub(crate) fn prefixed_names_of(text: &str, rules: &ValueNames) -> Vec<MarkupName> {
    let Some((value, form)) = form_of(text, rules) else {
        return Vec::new();
    };
    let path = path_of(value, form);
    let mut names = if form.scan {
        scanned_names(path, rules.prefix.as_deref())
    } else {
        let mut names: Vec<MarkupName> = path
            .split(form.separator.as_str())
            .map(str::trim)
            .filter_map(|segment| name_of(segment, rules.prefix.as_deref()))
            .collect();
        join_members(&mut names);
        names
    };
    if let (Some(suffix), Some(last)) = (form.suffix.as_deref(), names.last()) {
        let carried = MarkupName {
            name: format!("{}{suffix}", last.name),
            prefix: last.prefix.clone(),
            member_of: None,
        };
        names.push(carried);
    }
    names
}

/// Tells the name right behind a prefixed name of a dotted path the prefix of that name
/// (`local:Panel.Spacing`: `Spacing` is a member of the `Panel` of the namespace of `local`).
fn join_members(names: &mut [MarkupName]) {
    let mut before: Option<String> = None;
    for found in names.iter_mut() {
        if found.prefix.is_none() {
            found.member_of = before.take();
        }
        before.clone_from(&found.prefix);
    }
}

/// Whether the value is a path of a form that is `bound` to the class of the markup and holds
/// nothing but dotted names (no call, no cast, no namespace prefix): then each name is a member of
/// the type of the name before it (ADR 0284).
pub(crate) fn is_bound_path(text: &str, rules: &ValueNames) -> bool {
    let Some((value, form)) = form_of(text, rules) else {
        return false;
    };
    let path = path_of(value, form);
    form.bound
        && !path.is_empty()
        && path
            .split(form.separator.as_str())
            .all(|segment| is_name(segment.trim()))
}

/// The words of a path while it is scanned: the word being read, and the prefix that was read
/// in front of the separator and waits for its name.
#[derive(Default)]
struct Scan {
    word: String,
    waiting: Option<String>,
    /// The prefix of the name that was just read, if a dot follows it.
    carried: Option<String>,
    names: Vec<MarkupName>,
}

impl Scan {
    /// A character that ends the word: it is a prefix before the separator, else a name.
    fn end_word(&mut self, c: char, separator: Option<char>) {
        let member_of = self.carried.take();
        if is_name(&self.word) {
            let word = std::mem::take(&mut self.word);
            if Some(c) == separator {
                self.waiting = Some(word);
            } else {
                let prefix = self.waiting.take();
                self.carried = prefix
                    .clone()
                    .filter(|_| c == codeskimr_domain::NAME_SEPARATOR);
                self.names.push(MarkupName {
                    name: word,
                    prefix,
                    member_of,
                });
            }
        }
        self.word.clear();
        if Some(c) != separator {
            self.waiting = None;
        }
    }
}

/// Every name in `path`: words of letters, digits and underscores, outside quoted text, with the
/// namespace prefix in front of a name (`local:Kind`) kept apart from it.
fn scanned_names(path: &str, prefix: Option<&str>) -> Vec<MarkupName> {
    let separator = prefix.and_then(|text| text.chars().next());
    let mut scan = Scan::default();
    let mut quote: Option<char> = None;
    for c in path.chars().chain(std::iter::once(WORD_BREAK)) {
        if let Some(open) = quote {
            quote = (c != open).then_some(open);
        } else if c.is_alphanumeric() || c == NAME_JOINER {
            scan.word.push(c);
        } else {
            scan.end_word(c, separator);
            quote = QUOTE_MARKS.contains(&c).then_some(c);
        }
    }
    scan.names
}

/// The name that `segment` holds: itself, or what follows its namespace prefix (`local:Total`).
fn name_of(segment: &str, prefix: Option<&str>) -> Option<MarkupName> {
    let (namespace, name) = prefix
        .and_then(|separator| segment.split_once(separator))
        .filter(|(namespace, _)| is_name(namespace))
        .map_or((None, segment), |(namespace, name)| (Some(namespace), name));
    is_name(name).then(|| MarkupName {
        name: name.to_owned(),
        prefix: namespace.map(str::to_owned),
        member_of: None,
    })
}

/// The value of `text` without its quotes and the first form that it is built like.
fn form_of<'v, 'r>(text: &'v str, rules: &'r ValueNames) -> Option<(&'v str, &'r ValueForm)> {
    let value = text
        .trim()
        .trim_matches(|c| rules.quotes.contains(&c))
        .trim();
    let form = rules.forms.iter().find(|form| fits(value, form))?;
    Some((value, form))
}

/// Whether `value` is built like `form`: it starts with its `open` and not with any of its
/// `except_prefix` texts.
fn fits(value: &str, form: &ValueForm) -> bool {
    value.starts_with(form.open.as_str())
        && !form
            .except_prefix
            .iter()
            .any(|text| value.starts_with(text.as_str()))
}

/// The part of `value` after the opening text of `form` that holds the names: what follows the
/// key (`Path=`) wherever it stands, else the first argument, up to the first closing character
/// outside of brackets. A first argument that is a key of its own (`Mode=OneWay`) holds none.
fn path_of<'v>(value: &'v str, form: &ValueForm) -> &'v str {
    let rest = value
        .strip_prefix(form.open.as_str())
        .unwrap_or(value)
        .trim_start();
    let keyed = form
        .path_key
        .as_deref()
        .and_then(|key| key_position(rest, key, form).map(|at| (at, key.len())));
    let start = keyed.map_or(0, |(at, len)| at + len);
    let tail = rest.get(start..).unwrap_or_default();
    let path = tail.get(..argument_end(tail, form)).unwrap_or(tail).trim();
    let before_call = path.split(OPEN_BRACKET).next().unwrap_or(path);
    if keyed.is_none() && before_call.contains(ASSIGN_SIGN) {
        <&str>::default()
    } else {
        path
    }
}

/// Where the `key` starts in `rest`: at its start or behind a closing character or a space.
fn key_position(rest: &str, key: &str, form: &ValueForm) -> Option<usize> {
    rest.match_indices(key).map(|(at, _)| at).find(|&at| {
        rest.get(..at)
            .and_then(|before| before.chars().last())
            .is_none_or(|c| c.is_whitespace() || form.close.contains(&c))
    })
}

/// The length of the argument at the start of `text`: up to the first closing character that is
/// not inside brackets.
fn argument_end(text: &str, form: &ValueForm) -> usize {
    let mut depth = usize::default();
    for (at, c) in text.char_indices() {
        if c == OPEN_BRACKET {
            depth += 1;
        } else if c == CLOSE_BRACKET {
            depth = depth.saturating_sub(1);
        } else if depth == 0 && form.close.contains(&c) {
            return at;
        }
    }
    text.len()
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

    /// A form that starts with `open`, ends at a comma or a brace and joins names with a dot.
    fn form(open: &str) -> ValueForm {
        ValueForm {
            open: open.to_owned(),
            close: vec![',', '}'],
            separator: ".".to_owned(),
            ..ValueForm::default()
        }
    }

    /// The forms of a binding: a path with an optional `Path=` key, every name of it read.
    fn binding(open: &str) -> ValueForm {
        ValueForm {
            path_key: Some("Path=".to_owned()),
            scan: true,
            ..form(open)
        }
    }

    /// The form of a markup extension of the project, and the plain form after it.
    fn extension_and_plain() -> [ValueForm; 2] {
        [
            ValueForm {
                except_prefix: ["{x:", "{Binding", "{StaticResource"]
                    .map(str::to_owned)
                    .to_vec(),
                close: vec![' ', ',', '}'],
                suffix: Some("Extension".to_owned()),
                ..form("{")
            },
            ValueForm {
                except_prefix: vec!["{".to_owned()],
                close: Vec::new(),
                ..form("")
            },
        ]
    }

    fn rules() -> ValueNames {
        let [extension, plain] = extension_and_plain();
        ValueNames {
            quotes: vec!['"', '\''],
            forms: vec![
                binding("{x:Bind "),
                binding("{Binding "),
                form("{x:Static "),
                extension,
                plain,
            ],
            prefix: Some(":".to_owned()),
            ..ValueNames::default()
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
        // A binding that only names keys has no path.
        assert_eq!(
            names_of("\"{Binding Mode=OneWay}\"", &rules()),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_path_behind_other_keys_a_cast_or_a_call_gives_its_names() {
        assert_names(&[
            ("\"{Binding Mode=OneWay, Path=Title}\"", &["Title"]),
            (
                "\"{Binding ElementName=box, Path=Text, Mode=TwoWay}\"",
                &["Text"],
            ),
            (
                "\"{x:Bind (local:Kind)Model.Title}\"",
                &["Kind", "Model", "Title"],
            ),
            (
                "\"{x:Bind local:Helper.Format(Model.Total, 'a b'), Mode=OneWay}\"",
                &["Helper", "Format", "Model", "Total"],
            ),
        ]);
    }

    #[test]
    fn a_static_member_and_a_markup_extension_name_their_classes() {
        assert_names(&[
            ("\"{x:Static local:Limits.Max}\"", &["Limits", "Max"]),
            ("\"{local:Total Path=Sum}\"", &["Total", "TotalExtension"]),
            ("\"{Binding}\"", &[]),
        ]);
    }

    #[test]
    fn a_namespace_prefix_is_dropped_from_a_name() {
        assert_eq!(names_of("\"local:Total\"", &rules()), ["Total"]);
        assert_eq!(names_of("\"local:Main.Item\"", &rules()), ["Main", "Item"]);
        assert_eq!(names_of("\"Save: now\"", &rules()), Vec::<String>::new());
    }

    #[test]
    fn the_prefix_in_front_of_a_name_is_given_with_it() {
        let found = |text: &str| -> Vec<(String, Option<String>)> {
            prefixed_names_of(text, &rules())
                .into_iter()
                .map(|found| (found.name, found.prefix))
                .collect()
        };
        let pair = |name: &str, prefix: Option<&str>| (name.to_owned(), prefix.map(str::to_owned));
        assert_eq!(
            found("\"{x:Static local:Limits.Max}\""),
            [pair("Limits", Some("local")), pair("Max", None)]
        );
        assert_eq!(
            found("\"{x:Bind (local:Kind)Model.Title}\""),
            [
                pair("Kind", Some("local")),
                pair("Model", None),
                pair("Title", None)
            ]
        );
        assert_eq!(
            found("\"{local:Total}\""),
            [
                pair("Total", Some("local")),
                pair("TotalExtension", Some("local"))
            ]
        );
    }

    #[test]
    fn only_the_member_right_behind_a_prefixed_name_is_its_member() {
        let members = |text: &str| -> Vec<(String, Option<String>)> {
            prefixed_names_of(text, &rules())
                .into_iter()
                .map(|found| (found.name, found.member_of))
                .collect()
        };
        let pair = |name: &str, of: Option<&str>| (name.to_owned(), of.map(str::to_owned));
        // A path that is split at the dots, and a path that is scanned.
        assert_eq!(
            members("\"{x:Static local:Limits.Max}\""),
            [pair("Limits", None), pair("Max", Some("local"))]
        );
        assert_eq!(
            members("\"{x:Bind local:Helper.Format}\""),
            [pair("Helper", None), pair("Format", Some("local"))]
        );
        // The member of a member, a name behind a comma and a cast are no members of the prefix.
        assert_eq!(
            members("\"{x:Static local:A.B.C}\""),
            [pair("A", None), pair("B", Some("local")), pair("C", None)]
        );
        assert_eq!(members("\"{Binding local:X, Path=B}\""), [pair("B", None)]);
        assert_eq!(
            members("\"{x:Bind (local:Kind)Model.Title}\""),
            [pair("Kind", None), pair("Model", None), pair("Title", None)]
        );
    }

    #[test]
    fn only_a_plain_path_of_a_bound_form_is_read_from_the_class() {
        let mut rules = rules();
        rules.forms[0].bound = true;
        let bound = |text: &str| is_bound_path(text, &rules);
        assert!(bound("\"{x:Bind Model.Title, Mode=OneWay}\""));
        assert!(bound("\"{x:Bind Path=Model.Title}\""));
        assert!(!bound("\"{x:Bind local:Helper.Format(Model.Total)}\""));
        assert!(!bound("\"{x:Bind Mode=OneWay}\""));
        assert!(!bound("\"{Binding Model.Title}\""));
    }
}
