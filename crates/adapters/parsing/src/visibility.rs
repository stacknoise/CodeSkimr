//! Visibility rules of a language pack, resolved from the labels in `language.toml`.

use std::collections::{HashMap, HashSet};
use std::str::FromStr;

use codeskimr_domain::{SymbolKind, Visibility};
use tree_sitter::Node;

use crate::consts::KEYWORD_SEPARATOR;
use crate::location::text_of;
use crate::manifest::{NameRule, VisibilityRules, VisibilitySections};

/// How keywords and the place of a declaration decide its visibility.
pub struct Visibilities {
    default: Option<Visibility>,
    keywords: HashMap<String, Visibility>,
    parent_defaults: HashMap<SymbolKind, Visibility>,
    kind_defaults: HashMap<SymbolKind, Visibility>,
    unrated: HashSet<SymbolKind>,
    name_rules: Vec<(NameRule, Visibility)>,
    sections: Option<VisibilitySections>,
}

impl Visibilities {
    /// Resolves the labels of `rules`.
    ///
    /// # Errors
    /// The text of the first label that is not a visibility or symbol kind.
    pub fn resolve(rules: VisibilityRules) -> Result<Self, String> {
        let keywords = rules
            .keywords
            .into_iter()
            .map(|(keyword, label)| Ok((keyword, parse::<Visibility>(&label)?)))
            .collect::<Result<_, String>>()?;
        let parent_defaults = rules
            .parent_defaults
            .into_iter()
            .map(|(kind, label)| Ok((parse::<SymbolKind>(&kind)?, parse::<Visibility>(&label)?)))
            .collect::<Result<_, String>>()?;
        let kind_defaults = rules
            .kind_defaults
            .into_iter()
            .map(|(kind, label)| Ok((parse::<SymbolKind>(&kind)?, parse::<Visibility>(&label)?)))
            .collect::<Result<_, String>>()?;
        let unrated = rules
            .unrated_kinds
            .iter()
            .map(|kind| parse::<SymbolKind>(kind))
            .collect::<Result<_, _>>()?;
        let default = rules.default.map(|label| parse(&label)).transpose()?;
        let name_rules = rules
            .name_rules
            .into_iter()
            .map(|rule| {
                let visibility = parse(&rule.visibility)?;
                Ok((rule, visibility))
            })
            .collect::<Result<_, String>>()?;
        Ok(Self {
            default,
            keywords,
            parent_defaults,
            kind_defaults,
            unrated,
            name_rules,
            sections: rules.sections,
        })
    }

    /// Visibility of a declaration of `kind` named `name` that carries `words` (the texts of its
    /// visibility captures, in source order) inside a parent of kind `parent`.
    ///
    /// Words that are no keyword of the pack are ignored, so a query may capture every modifier.
    /// Several keywords together may have an entry of their own, such as `protected internal`;
    /// otherwise the first keyword counts. Without a keyword the first name rule that fits the
    /// name counts, then the default of the kind, then the default of the parent kind, then the
    /// default of the pack.
    #[must_use]
    pub fn of(
        &self,
        kind: SymbolKind,
        name: &str,
        words: &[&str],
        parent: Option<SymbolKind>,
    ) -> Option<Visibility> {
        if self.unrated.contains(&kind) {
            return None;
        }
        let known: Vec<&str> = words
            .iter()
            .copied()
            .filter(|word| self.keywords.contains_key(*word))
            .collect();
        self.keywords
            .get(known.join(KEYWORD_SEPARATOR).as_str())
            .or_else(|| known.first().and_then(|word| self.keywords.get(*word)))
            .or_else(|| self.by_name(name))
            .or_else(|| self.kind_defaults.get(&kind))
            .or_else(|| parent.and_then(|kind| self.parent_defaults.get(&kind)))
            .or(self.default.as_ref())
            .copied()
    }

    /// The text of the closest marker before the declaration `node` in the block that holds it (the
    /// access specifier of a C++ class), if the pack has sections; a template around the
    /// declaration is looked through (one level). `None` outside such a block or before the first marker.
    #[must_use]
    pub fn section_word<'s>(&self, node: Node<'_>, source: &'s str) -> Option<&'s str> {
        let sections = self.sections.as_ref()?;
        // The declaration stands in the block itself or, as a template, one level below it.
        let parent = node.parent()?;
        let member = if parent.kind() == sections.container {
            node
        } else if parent.parent()?.kind() == sections.container {
            parent
        } else {
            return None;
        };
        std::iter::successors(member.prev_sibling(), Node::prev_sibling)
            .find(|candidate| candidate.kind() == sections.marker)
            .map(|marker| text_of(marker, source).trim())
    }

    fn by_name(&self, name: &str) -> Option<&Visibility> {
        self.name_rules
            .iter()
            .find(|(rule, _)| {
                name.starts_with(rule.prefix.as_str())
                    && (!rule.capitalised || name.chars().next().is_some_and(char::is_uppercase))
                    && rule
                        .suffix
                        .as_deref()
                        .is_none_or(|suffix| name.ends_with(suffix))
            })
            .map(|(_, visibility)| visibility)
    }
}

fn parse<T: FromStr>(label: &str) -> Result<T, String> {
    T::from_str(label).map_err(|_| label.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rules that the text describes.
    fn from_toml(toml: &str) -> Visibilities {
        Visibilities::resolve(toml::from_str(toml).expect("rules")).expect("labels")
    }

    fn rules() -> Visibilities {
        from_toml(
            r#"
            default = "private"
            unrated_kinds = ["namespace"]
            [keywords]
            public = "public"
            protected = "protected"
            internal = "internal"
            "protected internal" = "protected"
            "internal protected" = "protected"
            [kind_defaults]
            enum_member = "public"
            [parent_defaults]
            module = "internal"
            interface = "public"
        "#,
        )
    }

    #[test]
    fn keywords_win_and_unknown_modifiers_are_ignored() {
        let rules = rules();
        let class = SymbolKind::Class;
        assert_eq!(
            rules.of(class, "a", &["static", "public", "sealed"], None),
            Some(Visibility::Public)
        );
        assert_eq!(
            rules.of(class, "a", &["static"], None),
            Some(Visibility::Private)
        );
    }

    #[test]
    fn combined_keywords_match_in_either_order() {
        let rules = rules();
        let method = SymbolKind::Method;
        for words in [["protected", "internal"], ["internal", "protected"]] {
            assert_eq!(
                rules.of(method, "a", &words, None),
                Some(Visibility::Protected)
            );
        }
    }

    #[test]
    fn without_keyword_the_parent_then_the_pack_default_applies() {
        let rules = rules();
        let method = SymbolKind::Method;
        let module = Some(SymbolKind::Module);
        assert_eq!(
            rules.of(method, "a", &[], module),
            Some(Visibility::Internal)
        );
        assert_eq!(
            rules.of(method, "a", &[], Some(SymbolKind::Interface)),
            Some(Visibility::Public)
        );
        assert_eq!(
            rules.of(method, "a", &[], Some(SymbolKind::Class)),
            Some(Visibility::Private)
        );
        assert_eq!(rules.of(method, "a", &[], None), Some(Visibility::Private));
    }

    #[test]
    fn the_default_of_the_kind_wins_over_the_one_of_the_parent() {
        let rules = rules();
        let parent = Some(SymbolKind::Enum);
        assert_eq!(
            rules.of(SymbolKind::EnumMember, "A", &[], parent),
            Some(Visibility::Public)
        );
        assert_eq!(
            rules.of(SymbolKind::Method, "a", &[], parent),
            Some(Visibility::Private)
        );
    }

    #[test]
    fn unrated_kinds_have_no_visibility() {
        assert_eq!(
            rules().of(SymbolKind::Namespace, "a", &["public"], None),
            None
        );
    }

    fn by_name_rules() -> Visibilities {
        from_toml(
            r#"
            default = "public"
            [[name_rules]]
            prefix = "__"
            suffix = "__"
            visibility = "public"
            [[name_rules]]
            prefix = "__"
            visibility = "private"
            [[name_rules]]
            prefix = "_"
            visibility = "internal"
        "#,
        )
    }

    #[test]
    fn the_first_name_rule_that_fits_counts() {
        let rules = by_name_rules();
        let of = |name| rules.of(SymbolKind::Method, name, &[], None);
        assert_eq!(of("run"), Some(Visibility::Public));
        assert_eq!(of("_run"), Some(Visibility::Internal));
        assert_eq!(of("__run"), Some(Visibility::Private));
        assert_eq!(of("__init__"), Some(Visibility::Public));
    }

    #[test]
    fn a_capital_letter_can_make_a_name_public() {
        let rules = from_toml(
            r#"
            default = "internal"
            [[name_rules]]
            capitalised = true
            visibility = "public"
        "#,
        );
        let of = |name| rules.of(SymbolKind::Function, name, &[], None);
        assert_eq!(of("Run"), Some(Visibility::Public));
        assert_eq!(of("run"), Some(Visibility::Internal));
        assert_eq!(of("_Run"), Some(Visibility::Internal));
    }

    #[test]
    fn a_keyword_wins_over_a_name_rule() {
        let toml = r#"
            [keywords]
            open = "public"
            [[name_rules]]
            prefix = "_"
            visibility = "private"
        "#;
        let rules = Visibilities::resolve(toml::from_str(toml).expect("rules")).expect("labels");
        let of = |words: &[&str]| rules.of(SymbolKind::Method, "_x", words, None);
        assert_eq!(of(&["open"]), Some(Visibility::Public));
        assert_eq!(of(&[]), Some(Visibility::Private));
    }
}
