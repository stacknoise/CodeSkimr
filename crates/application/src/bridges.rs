//! Links between symbols that the bridge rules of a project declare (ADR 0126). The pass is pure:
//! it takes the rules and the symbols of a scan and says which symbol uses which, nothing else.

use std::sync::{Arc, Mutex, PoisonError};

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Direction, Project, ProjectId, SnapshotId, SymbolId};

use crate::bridge_main_report::MainBridgeReport;
use crate::bridge_main_view::CrossNeighbour;
use crate::config::{BridgeKind, BridgeRule, Bridges};
use crate::consts::BRIDGE_CACHE_SNAPSHOTS;
use crate::error::CodedError;
use crate::ports::BridgeSymbols;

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

impl RuleOutcome {
    /// The warning that says a rule links nothing because it is too wide (`CFG-107`); a rule that
    /// linked has none.
    #[must_use]
    pub const fn code(&self) -> Option<ErrorCode> {
        match self {
            Self::Linked(_) => None,
            Self::TooWide { .. } => Some(ErrorCode::BridgeRuleTooWide),
        }
    }
}

/// The outcomes of the rules for one snapshot, kept with the rules they were worked out for.
struct Cached {
    snapshot: SnapshotId,
    bridges: Bridges,
    outcomes: Arc<Vec<RuleOutcome>>,
}

/// Works out the bridges of a snapshot when they are asked for and keeps the links in memory
/// (ADR 0126, point 3): only the links, not the symbols they were worked out from. The links of the
/// newest few snapshots are kept (`BRIDGE_CACHE_SNAPSHOTS`); a change of the rules or a new snapshot
/// works them out again.
///
/// The oldest entry in order of insertion is dropped first, not the one asked for least recently.
/// There is no single flight: two first questions for the same snapshot at the same moment both
/// work the links out (the result is the same, the last one is kept), which costs time but never a
/// wrong answer.
pub struct BridgeIndex {
    source: Arc<dyn BridgeSymbols>,
    cache: Mutex<Vec<Cached>>,
}

impl BridgeIndex {
    /// An index that reads the symbols of a snapshot from `source`.
    #[must_use]
    pub fn new(source: Arc<dyn BridgeSymbols>) -> Self {
        Self {
            source,
            cache: Mutex::new(Vec::new()),
        }
    }

    /// What every rule of `bridges` links in `snapshot`, in the order of the rules.
    ///
    /// # Errors
    /// A coded failure of the `STO` group from reading the symbols.
    pub fn outcomes(
        &self,
        snapshot: SnapshotId,
        bridges: &Bridges,
    ) -> Result<Arc<Vec<RuleOutcome>>, CodedError> {
        if bridges.rule.is_empty() {
            return Ok(Arc::new(Vec::new()));
        }
        if let Some(found) = self.cached(snapshot, bridges) {
            return Ok(found);
        }
        let stored = self.source.bridge_symbols(snapshot)?;
        let symbols: Vec<BridgeSymbol<'_>> = stored
            .iter()
            .map(|symbol| BridgeSymbol {
                id: symbol.id,
                language: &symbol.language,
                path: &symbol.path,
                qualified_name: &symbol.qualified_name,
            })
            .collect();
        let outcomes = Arc::new(link_bridges(bridges, &symbols));
        self.keep(snapshot, bridges, &outcomes);
        Ok(outcomes)
    }

    fn cached(&self, snapshot: SnapshotId, bridges: &Bridges) -> Option<Arc<Vec<RuleOutcome>>> {
        let cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
        cache
            .iter()
            .find(|entry| entry.snapshot == snapshot && &entry.bridges == bridges)
            .map(|entry| Arc::clone(&entry.outcomes))
    }

    fn keep(&self, snapshot: SnapshotId, bridges: &Bridges, outcomes: &Arc<Vec<RuleOutcome>>) {
        let mut cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
        cache.retain(|entry| entry.snapshot != snapshot);
        cache.push(Cached {
            snapshot,
            bridges: bridges.clone(),
            outcomes: Arc::clone(outcomes),
        });
        let surplus = cache.len().saturating_sub(BRIDGE_CACHE_SNAPSHOTS);
        cache.drain(..surplus);
    }
}

/// One link of a bridge as it concerns one symbol: the rule that made it and the symbol on the
/// other end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BridgeUse {
    /// The name of the rule.
    pub rule: String,
    /// What the contract is made of.
    pub kind: BridgeKind,
    /// The contract in words, as the rule gives it.
    pub contract: String,
    /// The symbol on the other end of the link.
    pub other: SymbolId,
}

impl BridgeView {
    /// The links that end at `symbol` (`Incoming`: its consumers) or start at it (`Outgoing`: its
    /// providers), in the order of the rules.
    #[must_use]
    pub fn uses_of(&self, symbol: SymbolId, direction: Direction) -> Vec<BridgeUse> {
        let mut found = Vec::new();
        for (rule, outcome) in self.bridges.rule.iter().zip(self.outcomes.iter()) {
            let RuleOutcome::Linked(links) = outcome else {
                continue;
            };
            for link in links {
                let other = match direction {
                    Direction::Incoming if link.to == symbol => link.from,
                    Direction::Outgoing if link.from == symbol => link.to,
                    _ => continue,
                };
                found.push(BridgeUse {
                    rule: rule.name.clone(),
                    kind: rule.kind,
                    contract: rule.contract.clone(),
                    other,
                });
            }
        }
        found
    }

    /// The rules that were too wide to link anything, with the number of links they would make.
    #[must_use]
    pub fn too_wide(&self) -> Vec<(&str, u64)> {
        self.outcomes
            .iter()
            .filter_map(|outcome| match outcome {
                RuleOutcome::TooWide { rule, links } => Some((rule.as_str(), *links)),
                RuleOutcome::Linked(_) => None,
            })
            .collect()
    }
}

/// The bridge rules of a project and what they link in one snapshot.
#[derive(Debug, Clone)]
pub struct BridgeView {
    /// The rules, as the project file declares them.
    pub bridges: Bridges,
    /// What each rule linked, in the order of the rules.
    pub outcomes: Arc<Vec<RuleOutcome>>,
}

/// The bridges of a project for one snapshot, worked out when asked for (ADR 0126, point 3).
pub trait BridgeLinks: Send + Sync {
    /// The rules of `project` as the project file declares them, without working out any link.
    ///
    /// # Errors
    /// `CFG-101` / `CFG-102` if the project file cannot be read or holds an invalid value.
    fn rules(&self, project: &Project) -> Result<Bridges, CodedError>;

    /// The rules of `project` with their links in `snapshot`. A project without rules, or one that
    /// has no project file (a Git project), has an empty view.
    ///
    /// # Errors
    /// `CFG-101` / `CFG-102` if the project file cannot be read or holds an invalid value, or a
    /// coded failure of the `STO` group.
    fn view(&self, project: &Project, snapshot: SnapshotId) -> Result<BridgeView, CodedError>;

    /// What the wanted `bridges` would link in `snapshot`, whatever the project file says; nothing
    /// is written. This is how rules are tried before they are saved.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn judged(&self, bridges: &Bridges, snapshot: SnapshotId) -> Result<BridgeView, CodedError>;

    /// The bridges of `project` over its sub projects, if it is a main project (ADR 0256): the
    /// newest snapshot of each sub project is read, nothing is stored. `None` for any other project.
    ///
    /// # Errors
    /// `CFG-101` / `CFG-102` if the project file cannot be read or holds an invalid value, `CFG-114`
    /// for a rule that names no sub project of the main project, otherwise a coded failure of the
    /// `STO` group.
    fn main_report(&self, project: &Project) -> Result<Option<MainBridgeReport>, CodedError> {
        let _ = project;
        Ok(None)
    }

    /// Like `main_report`, but with the rules of the main project listed without links and without
    /// the check of their sides: what the page shows when `main_report` fails with `CFG-114`, so
    /// that the rules can be corrected. `None` for a project that is no main project.
    ///
    /// # Errors
    /// `CFG-101` / `CFG-102` if the project file cannot be read or holds an invalid value,
    /// otherwise a coded failure of the `STO` group.
    fn main_rules_report(&self, project: &Project) -> Result<Option<MainBridgeReport>, CodedError> {
        let _ = project;
        Ok(None)
    }

    /// The links that reach from the symbol `symbol` of the sub project `project` into other sub
    /// projects, or from them into it, over the bridge rules of its main project (ADR 0256,
    /// mock 109 C). Empty for a project that is no sub project, and for one whose main project has
    /// rules that cannot be read or are not valid: the usages of the scan must not fail with it.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    fn sub_uses(
        &self,
        project: ProjectId,
        symbol: SymbolId,
        direction: Direction,
    ) -> Result<Vec<CrossNeighbour>, CodedError> {
        let _ = (project, symbol, direction);
        Ok(Vec::new())
    }

    /// Whether `rules` may be saved as the bridge rules of `project`: for a main project every side
    /// must name a sub project of it (ADR 0256); any other project accepts any rules.
    ///
    /// # Errors
    /// `CFG-114` for a side of a main project that names no sub project of it, otherwise a coded
    /// failure of the `STO` group.
    fn check_main_rules(&self, project: ProjectId, rules: &[BridgeRule]) -> Result<(), CodedError> {
        let _ = (project, rules);
        Ok(())
    }
}
