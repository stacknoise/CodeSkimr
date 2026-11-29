//! Links between symbols that the bridge rules of a project declare (ADR 0126). The pass is pure:
//! it takes the rules and the symbols of a scan and says which symbol uses which, nothing else.

use codeskimr_domain::SymbolId;

use crate::config::{BridgeRule, Bridges};

/// The facts of one symbol that a bridge rule asks about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BridgeSymbol<'a> {
    /// The symbol.
    pub id: SymbolId,
    /// The language of its file, as the language pack names it.
    pub language: &'a str,
    /// The relative path of its file.
    pub path: &'a str,
    /// Its qualified name.
    pub qualified_name: &'a str,
}

/// One link a rule makes: the symbol `from` (a consumer of the contract) uses the symbol `to` (a
/// provider of it). It is never `certain`: it follows from what the project declared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BridgeLink {
    /// The name of the rule that made the link.
    pub rule: String,
    /// The consumer.
    pub from: SymbolId,
    /// The provider.
    pub to: SymbolId,
}

/// What one rule made of the symbols of a scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleOutcome {
    /// The rule linked these symbols; no link when one of its sides holds no symbol.
    Linked(Vec<BridgeLink>),
    /// The rule would link more places than `bridges.max_links` allows, so it links none.
    TooWide {
        /// The name of the rule.
        rule: String,
        /// How many links it would make.
        links: u64,
    },
}

/// The outcome of every rule of `bridges`, in the order of the rules. A symbol never links to
/// itself, also when it belongs to both sides.
#[must_use]
pub fn link_bridges(bridges: &Bridges, symbols: &[BridgeSymbol<'_>]) -> Vec<RuleOutcome> {
    bridges
        .rule
        .iter()
        .map(|rule| link_rule(rule, bridges.max_links, symbols))
        .collect()
}

fn link_rule(rule: &BridgeRule, max_links: u32, symbols: &[BridgeSymbol<'_>]) -> RuleOutcome {
    let side_of = |covers: &dyn Fn(&BridgeSymbol<'_>) -> bool| -> Vec<SymbolId> {
        symbols
            .iter()
            .filter(|symbol| covers(symbol))
            .map(|symbol| symbol.id)
            .collect()
    };
    let providers = side_of(&|symbol| {
        rule.provider
            .covers(symbol.language, symbol.path, symbol.qualified_name)
    });
    let consumers = side_of(&|symbol| {
        rule.consumer
            .covers(symbol.language, symbol.path, symbol.qualified_name)
    });
    let links = (providers.len() as u64) * (consumers.len() as u64);
    if links > u64::from(max_links) {
        return RuleOutcome::TooWide {
            rule: rule.name.clone(),
            links,
        };
    }
    let made = consumers
        .iter()
        .flat_map(|from| providers.iter().map(move |to| (*from, *to)))
        .filter(|(from, to)| from != to)
        .map(|(from, to)| BridgeLink {
            rule: rule.name.clone(),
            from,
            to,
        })
        .collect();
    RuleOutcome::Linked(made)
}
