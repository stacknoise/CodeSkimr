//! The bridge rules of a project (ADR 0126): the contract that links symbols of two languages,
//! written in `.codeskimr.toml` as `[[bridges.rule]]` tables.

use codeskimr_domain::glob_matches;
use serde::{Deserialize, Serialize};

use super::consts::BRIDGE_ALL_PROJECTS;

/// The table `bridges` of `.codeskimr.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bridges {
    /// The most places one rule may link; a rule that reaches more is refused (ADR 0126, point 6).
    pub max_links: u32,
    /// `[[bridges.rule]]`: the declared bridges.
    pub rule: Vec<BridgeRule>,
}

/// What a contract is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BridgeKind {
    /// A route of an interface, such as `GET /api/orders/{id}`.
    Route,
    /// A key of a configuration or translation file.
    Key,
    /// A name that one side sends and the other handles, such as an event.
    Name,
    /// A command line that one side starts and the other implements.
    Command,
}

/// One side of a bridge: the symbols that provide or use the contract. Every list a side has must
/// hold a match; a side without any list would match everything and is refused.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BridgeSide {
    /// In the rules of a main project: the name of the sub project whose symbols this side means,
    /// or `*` for all of them (ADR 0256). Without it the rule is a rule inside one project.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    /// The language of the symbols, as the language pack names it (`csharp`, `typescript`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Globs on the relative path of the file.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paths: Vec<String>,
    /// Globs on the qualified name of the symbol.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub symbols: Vec<String>,
}

impl BridgeSide {
    /// Whether the side is well formed: at least one condition, none of them empty.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let lists = [&self.paths, &self.symbols];
        let language = self.language.as_deref();
        (language.is_some() || lists.iter().any(|list| !list.is_empty()))
            && language.is_none_or(|text| !text.trim().is_empty())
            && lists
                .iter()
                .all(|list| list.iter().all(|pattern| !pattern.trim().is_empty()))
    }

    /// Whether the side means the symbols of the sub project in the folder `path`: it names that
    /// folder or all sub projects. The folder, not the name, because a sub project can be renamed
    /// and its folder cannot (ADR 0268). The case does not matter. A side that names none means no
    /// sub project.
    #[must_use]
    pub fn names_project(&self, path: &str) -> bool {
        self.project.as_deref().is_some_and(|wanted| {
            wanted.eq_ignore_ascii_case(path) || wanted == BRIDGE_ALL_PROJECTS
        })
    }

    /// Whether a symbol of `language` in the file `path` with the qualified name `qualified_name`
    /// belongs to the side: every condition the side has must hold.
    #[must_use]
    pub fn covers(&self, language: &str, path: &str, qualified_name: &str) -> bool {
        let hit = |globs: &[String], text: &str| {
            globs.is_empty() || globs.iter().any(|glob| glob_matches(glob, text))
        };
        self.language
            .as_deref()
            .is_none_or(|wanted| wanted == language)
            && hit(&self.paths, path)
            && hit(&self.symbols, qualified_name)
    }
}

/// One entry of `[[bridges.rule]]`: the symbols of `provider` offer a contract that the symbols
/// of `consumer` use.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BridgeRule {
    /// The name of the rule; it is unique in the project and shown with every bridge reference.
    pub name: String,
    /// What the contract is made of.
    pub kind: BridgeKind,
    /// The contract in words, such as the route; shown on the screen.
    pub contract: String,
    /// The symbols that offer the contract.
    pub provider: BridgeSide,
    /// The symbols that use the contract.
    pub consumer: BridgeSide,
    /// Why, shown on the screen; optional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl BridgeRule {
    /// Whether the entry is well formed: a name and a contract, and two valid sides.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        !self.name.trim().is_empty()
            && !self.contract.trim().is_empty()
            && self.provider.is_valid()
            && self.consumer.is_valid()
    }
}

impl Bridges {
    /// Whether the rules are valid and no two of them have the same name.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let mut names = std::collections::HashSet::new();
        self.rule
            .iter()
            .all(|rule| rule.is_valid() && names.insert(rule.name.as_str()))
    }
}
