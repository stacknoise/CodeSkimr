//! What the bridge rules of a main project link across its sub projects, as a report for the doors
//! (ADR 0256, point 5): every rule with the number of its links and a few of them as a sample, and
//! every sub project with the snapshot the links were worked out from.

use std::collections::BTreeMap;

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{Project, SnapshotId};
use serde::Serialize;

use crate::bridge_shapes::{LinkedSymbol, RuleReport, linked_symbol, rule_report};
use crate::bridges_main::{
    MainEnd, MainLink, MainOutcome, SubSymbols, check_sides, link_main, links_of,
};
use crate::config::{BridgeKind, BridgeRule, Bridges};
use crate::consts::{BRIDGE_SAMPLE_LINKS, SECONDS_PER_DAY};
use crate::error::CodedError;
use crate::ports::{BridgeSymbols, CodeIndex, ProjectGroups, ProjectRepository};

/// A symbol at one end of a link, with the sub project it lies in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MainSymbol {
    /// The name of the sub project.
    pub project: String,
    /// The id of the sub project, to open the symbol in its explorer.
    pub project_id: u64,
    /// The symbol in the newest snapshot of that sub project.
    #[serde(flatten)]
    pub symbol: LinkedSymbol,
}

/// One link: the consumer `from` uses the provider `to`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MainLinkReport {
    /// The consumer.
    pub from: MainSymbol,
    /// The provider.
    pub to: MainSymbol,
}

/// One rule with what it linked; `waiting` names the sub projects it names that have no scan.
pub type MainRuleReport = RuleReport<MainLinkReport>;

/// A sub project and the snapshot the links were worked out from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SubScanReport {
    /// Id of the sub project.
    pub project: u64,
    /// Its name.
    pub name: String,
    /// Its folder in the main project, which the sides of a rule name it by.
    pub path: String,
    /// Its newest snapshot, `None` before its first scan.
    pub snapshot: Option<u64>,
    /// When that snapshot was taken, in seconds since the Unix epoch.
    pub scanned_at: Option<i64>,
}

/// How many links one rule makes from the consumer sub project to the provider sub project: one
/// arrow of the diagram (mock 109 B). Links inside one sub project are not counted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MainFlow {
    /// The name of the rule.
    pub rule: String,
    /// What the contract is made of.
    pub kind: BridgeKind,
    /// The id of the sub project that uses.
    pub consumer: u64,
    /// The id of the sub project that is used.
    pub provider: u64,
    /// The number of links.
    pub count: u64,
}

/// The bridges of a main project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MainBridgeReport {
    /// The most links one rule may make.
    pub max_links: u32,
    /// The sub projects with the snapshots the links come from, in the order of registration.
    pub subs: Vec<SubScanReport>,
    /// Whether the newest scans of the sub projects the rules name are further apart than
    /// `projects.stale_hint`: one of them is older than the other.
    pub stale: bool,
    /// The sub project with the oldest of those scans, if `stale`: the one to scan again.
    pub oldest: Option<String>,
    /// The rules, in the order of the project file.
    pub rules: Vec<MainRuleReport>,
    /// The arrows of the diagram: the links of every rule counted by the two sub projects.
    pub flows: Vec<MainFlow>,
}

/// The ports the report reads from.
pub struct MainPorts<'a> {
    /// The registered projects.
    pub projects: &'a dyn ProjectRepository,
    /// The sub projects of a main project.
    pub groups: &'a dyn ProjectGroups,
    /// The snapshots and their symbols.
    pub index: &'a dyn CodeIndex,
    /// The symbols the rules match on.
    pub symbols: &'a dyn BridgeSymbols,
}

/// The newest snapshot of every sub project of `main`, with its symbols when a rule names it.
pub(crate) fn read_subs(
    ports: &MainPorts<'_>,
    main: &Project,
    bridges: &Bridges,
) -> Result<(Vec<SubSymbols>, Vec<Option<i64>>), CodedError> {
    let mut subs = Vec::new();
    let mut times = Vec::new();
    for (id, folder) in ports.groups.sub_projects(main.id)? {
        let name = ports.projects.project(id)?.name.as_str().to_owned();
        let path = folder.as_str().to_owned();
        let newest = ports.index.latest_snapshot(id)?;
        let named = bridges
            .rule
            .iter()
            .any(|rule| rule.provider.names_project(&path) || rule.consumer.names_project(&path));
        let symbols = match (&newest, named) {
            (Some(snapshot), true) => ports.symbols.bridge_symbols(snapshot.id)?,
            _ => Vec::new(),
        };
        times.push(newest.as_ref().map(|snapshot| snapshot.created.0));
        subs.push(SubSymbols {
            project: id,
            name,
            path,
            snapshot: newest.map(|snapshot| snapshot.id),
            symbols,
        });
    }
    Ok((subs, times))
}

fn symbol_of(
    ports: &MainPorts<'_>,
    subs: &[SubSymbols],
    end: MainEnd,
) -> Result<Option<MainSymbol>, CodedError> {
    let Some(sub) = subs.iter().find(|sub| sub.project == end.project) else {
        return Ok(None);
    };
    let Some(snapshot) = sub.snapshot else {
        return Ok(None);
    };
    Ok(
        linked_symbol(ports.index, snapshot, end.symbol)?.map(|symbol| MainSymbol {
            project: sub.name.clone(),
            project_id: sub.project.get(),
            symbol,
        }),
    )
}

/// The first `limit` links of every pair of sub projects, in the order they come. The diagram fills
/// its table from the sample of the arrow, so every pair gets its own few links, not only the
/// first ones of the rule.
fn capped_per_pair(links: &[MainLink], limit: usize) -> Vec<&MainLink> {
    let mut per_pair: BTreeMap<(u64, u64), usize> = BTreeMap::new();
    links
        .iter()
        .filter(|link| {
            let taken = per_pair
                .entry((link.from.project.get(), link.to.project.get()))
                .or_default();
            *taken += 1;
            *taken <= limit
        })
        .collect()
}

fn sample(
    ports: &MainPorts<'_>,
    subs: &[SubSymbols],
    links: &[MainLink],
) -> Result<Vec<MainLinkReport>, CodedError> {
    let mut found = Vec::new();
    for link in capped_per_pair(links, BRIDGE_SAMPLE_LINKS) {
        if let (Some(from), Some(to)) = (
            symbol_of(ports, subs, link.from)?,
            symbol_of(ports, subs, link.to)?,
        ) {
            found.push(MainLinkReport { from, to });
        }
    }
    Ok(found)
}

/// The sub projects `rule` names that have no snapshot.
fn waiting_for(rule: &BridgeRule, subs: &[SubSymbols]) -> Vec<String> {
    subs.iter()
        .filter(|sub| {
            sub.snapshot.is_none()
                && (rule.provider.names_project(&sub.path)
                    || rule.consumer.names_project(&sub.path))
        })
        .map(|sub| sub.name.clone())
        .collect()
}

/// The sub project with the oldest scan among those the rules name, when its scan is more than
/// `stale_days` older than the newest of them.
#[must_use]
pub fn oldest_when_stale(
    subs: &[SubSymbols],
    times: &[Option<i64>],
    (bridges, stale_days): (&Bridges, u32),
) -> Option<String> {
    let named: Vec<(&str, i64)> = subs
        .iter()
        .zip(times)
        .filter(|(sub, _)| {
            bridges.rule.iter().any(|rule| {
                rule.provider.names_project(&sub.path) || rule.consumer.names_project(&sub.path)
            })
        })
        .filter_map(|(sub, time)| time.map(|seen| (sub.name.as_str(), seen)))
        .collect();
    let newest = named.iter().map(|(_, seen)| *seen).max()?;
    let (name, oldest) = named.iter().min_by_key(|(_, seen)| *seen)?;
    (newest - oldest > i64::from(stale_days) * SECONDS_PER_DAY).then(|| (*name).to_owned())
}

/// The report of the bridges of `main` over its sub projects, or `None` if it has none (it is a
/// project like any other then). The newest snapshot of each sub project is read, nothing is
/// written.
///
/// # Errors
/// `CFG-114` for a rule that names no sub project of `main`, otherwise a coded failure of the
/// `STO` group.
pub fn main_bridge_report(
    ports: &MainPorts<'_>,
    main: &Project,
    (bridges, stale_days): (&Bridges, u32),
) -> Result<Option<MainBridgeReport>, CodedError> {
    if ports.groups.sub_projects(main.id)?.is_empty() {
        return Ok(None);
    }
    let (subs, times) = read_subs(ports, main, bridges)?;
    let paths: Vec<&str> = subs.iter().map(|sub| sub.path.as_str()).collect();
    check_sides(bridges, &paths)?;
    let outcomes = link_main(bridges, &subs);
    let mut rules = Vec::new();
    for (rule, outcome) in bridges.rule.iter().zip(&outcomes) {
        let shown = match outcome {
            MainOutcome::Linked(links) => sample(ports, &subs, links)?,
            MainOutcome::TooWide(_) => Vec::new(),
        };
        let counted = (links_of(outcome), outcome.code().map(ErrorCode::id));
        rules.push(rule_report(
            rule,
            counted,
            (waiting_for(rule, &subs), shown),
        ));
    }
    let oldest = oldest_when_stale(&subs, &times, (bridges, stale_days));
    Ok(Some(MainBridgeReport {
        max_links: bridges.max_links,
        subs: scan_reports(&subs, &times),
        stale: oldest.is_some(),
        oldest,
        rules,
        flows: flows_of(bridges, &outcomes),
    }))
}

/// The report of `main` with its rules but no links, for a main project whose rules cannot be
/// linked (`CFG-114`): the page lists the sub projects and the rules so that the rules can be
/// corrected. `None` if `main` has no sub project. No symbol is read.
///
/// # Errors
/// A coded failure of the `STO` group.
pub fn main_rules_report(
    ports: &MainPorts<'_>,
    main: &Project,
    bridges: &Bridges,
) -> Result<Option<MainBridgeReport>, CodedError> {
    if ports.groups.sub_projects(main.id)?.is_empty() {
        return Ok(None);
    }
    let unread = Bridges {
        max_links: bridges.max_links,
        rule: Vec::new(),
    };
    let (subs, times) = read_subs(ports, main, &unread)?;
    Ok(Some(MainBridgeReport {
        max_links: bridges.max_links,
        subs: scan_reports(&subs, &times),
        stale: false,
        oldest: None,
        rules: bridges
            .rule
            .iter()
            .map(|rule| rule_report(rule, (0, None), (waiting_for(rule, &subs), Vec::new())))
            .collect(),
        flows: Vec::new(),
    }))
}

/// The links of every rule that reach from one sub project into another, counted by the pair.
#[must_use]
pub fn flows_of(bridges: &Bridges, outcomes: &[MainOutcome]) -> Vec<MainFlow> {
    let mut found = Vec::new();
    for (rule, outcome) in bridges.rule.iter().zip(outcomes) {
        let MainOutcome::Linked(links) = outcome else {
            continue;
        };
        let mut pairs: BTreeMap<(u64, u64), u64> = BTreeMap::new();
        for link in links
            .iter()
            .filter(|link| link.from.project != link.to.project)
        {
            *pairs
                .entry((link.from.project.get(), link.to.project.get()))
                .or_default() += 1;
        }
        found.extend(
            pairs
                .into_iter()
                .map(|((consumer, provider), count)| MainFlow {
                    rule: rule.name.clone(),
                    kind: rule.kind,
                    consumer,
                    provider,
                    count,
                }),
        );
    }
    found
}

/// The scans of all sub projects, with the time of each newest snapshot.
fn scan_reports(subs: &[SubSymbols], times: &[Option<i64>]) -> Vec<SubScanReport> {
    subs.iter()
        .zip(times)
        .map(|(sub, time)| scan_report(sub, *time))
        .collect()
}

fn scan_report(sub: &SubSymbols, scanned_at: Option<i64>) -> SubScanReport {
    SubScanReport {
        project: sub.project.get(),
        name: sub.name.clone(),
        path: sub.path.clone(),
        snapshot: sub.snapshot.map(SnapshotId::get),
        scanned_at,
    }
}

#[cfg(test)]
mod tests {
    use codeskimr_domain::{ProjectId, SymbolId};

    use super::*;

    fn link(from: u64, to: u64, symbol: u64) -> MainLink {
        let end = |project: u64| MainEnd {
            project: ProjectId::new(project),
            symbol: SymbolId::new(symbol),
        };
        MainLink {
            from: end(from),
            to: end(to),
        }
    }

    #[test]
    fn every_pair_of_sub_projects_keeps_its_own_first_links() {
        let links = [link(2, 1, 1), link(2, 1, 2), link(2, 1, 3), link(3, 1, 1)];
        let kept = capped_per_pair(&links, 2);
        let pairs: Vec<(u64, u64, u64)> = kept
            .iter()
            .map(|one| {
                (
                    one.from.project.get(),
                    one.to.project.get(),
                    one.from.symbol.get(),
                )
            })
            .collect();
        assert_eq!(pairs, [(2, 1, 1), (2, 1, 2), (3, 1, 1)]);
    }
}
