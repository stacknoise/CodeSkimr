//! Links between the symbols of several sub projects that the bridge rules of a main project
//! declare (ADR 0256, point 5). Like the pass of one project (ADR 0126) it is pure: it takes the
//! rules and the symbols of the newest snapshot of each sub project.

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{ProjectId, SnapshotId, SymbolId};

use crate::config::{BRIDGE_ALL_PROJECTS, BridgeRule, BridgeSide, Bridges};
use crate::error::CodedError;
use crate::ports::StoredSymbol;

/// A sub project with the symbols of its newest snapshot; a sub project that was not scanned has
/// no snapshot and no symbols.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubSymbols {
    /// The sub project.
    pub project: ProjectId,
    /// Its name, as it is shown.
    pub name: String,
    /// Its folder in the main project, which the sides of a rule name it by (ADR 0268).
    pub path: String,
    /// Its newest snapshot, `None` before its first scan.
    pub snapshot: Option<SnapshotId>,
    /// The symbols of that snapshot.
    pub symbols: Vec<StoredSymbol>,
}

/// One end of a link: a symbol of one sub project. Symbol ids are only unique inside one project.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MainEnd {
    /// The sub project.
    pub project: ProjectId,
    /// The symbol in its newest snapshot.
    pub symbol: SymbolId,
}

/// One link a rule makes: the symbol `from` (a consumer) uses the symbol `to` (a provider), in the
/// same sub project or in another. It is never `certain`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MainLink {
    /// The consumer.
    pub from: MainEnd,
    /// The provider.
    pub to: MainEnd,
}

/// What one rule made of the symbols of the sub projects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MainOutcome {
    /// The rule linked these symbols; none when one of its sides holds no symbol.
    Linked(Vec<MainLink>),
    /// The rule would link more places than `bridges.max_links` allows, so it links none.
    TooWide(u64),
}

impl MainOutcome {
    /// The warning `CFG-107` of a rule that was too wide; a rule that linked has none.
    #[must_use]
    pub const fn code(&self) -> Option<ErrorCode> {
        match self {
            Self::Linked(_) => None,
            Self::TooWide(_) => Some(ErrorCode::BridgeRuleTooWide),
        }
    }
}

/// Refuses a rule that has a side without a `project`, or one that names something other than `*`
/// or a sub project of the main project. The folder is looked up only among `paths`, the sub
/// projects of this main project, never among the projects of the program (ADR 0256, B1).
///
/// # Errors
/// `CFG-114` for the first side that does not hold.
pub fn check_sides(bridges: &Bridges, paths: &[&str]) -> Result<(), CodedError> {
    let sides = bridges
        .rule
        .iter()
        .flat_map(|rule| [&rule.provider, &rule.consumer]);
    for side in sides {
        let known = side.project.as_deref().is_some_and(|wanted| {
            wanted == BRIDGE_ALL_PROJECTS
                || paths.iter().any(|path| path.eq_ignore_ascii_case(wanted))
        });
        if !known {
            return Err(CodedError::new(ErrorCode::BridgeProjectUnknown));
        }
    }
    Ok(())
}

/// The ends that `side` covers, over all sub projects it names.
fn ends_of(side: &BridgeSide, subs: &[SubSymbols]) -> Vec<MainEnd> {
    subs.iter()
        .filter(|sub| side.names_project(&sub.path))
        .flat_map(|sub| {
            sub.symbols
                .iter()
                .filter(|symbol| {
                    side.covers(&symbol.language, &symbol.path, &symbol.qualified_name)
                })
                .map(|symbol| MainEnd {
                    project: sub.project,
                    symbol: symbol.id,
                })
        })
        .collect()
}

fn link_rule(rule: &BridgeRule, max_links: u32, subs: &[SubSymbols]) -> MainOutcome {
    let providers = ends_of(&rule.provider, subs);
    let consumers = ends_of(&rule.consumer, subs);
    let links = (providers.len() as u64) * (consumers.len() as u64);
    if links > u64::from(max_links) {
        return MainOutcome::TooWide(links);
    }
    MainOutcome::Linked(
        consumers
            .iter()
            .flat_map(|from| providers.iter().map(move |to| (*from, *to)))
            .filter(|(from, to)| from != to)
            .map(|(from, to)| MainLink { from, to })
            .collect(),
    )
}

/// The outcome of every rule of `bridges` over the sub projects, in the order of the rules. A
/// symbol never links to itself, also when it belongs to both sides. The sides must have passed
/// [`check_sides`].
#[must_use]
pub fn link_main(bridges: &Bridges, subs: &[SubSymbols]) -> Vec<MainOutcome> {
    bridges
        .rule
        .iter()
        .map(|rule| link_rule(rule, bridges.max_links, subs))
        .collect()
}

/// The number of links of an outcome; for a rule that was too wide, how many it would have made.
#[must_use]
pub fn links_of(outcome: &MainOutcome) -> u64 {
    match outcome {
        MainOutcome::Linked(links) => links.len() as u64,
        MainOutcome::TooWide(links) => *links,
    }
}
