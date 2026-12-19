//! What the bridge rules of a main project link across its sub projects, as a report for the doors
//! (ADR 0256, point 5): every rule with the number of its links and a few of them as a sample, and
//! every sub project with the snapshot the links were worked out from.

use codeskimr_domain::{Project, SnapshotId};
use serde::Serialize;

use crate::bridges_main::{
    MainEnd, MainLink, MainOutcome, SubSymbols, check_sides, link_main, links_of,
};
use crate::config::{BridgeKind, BridgeRule, BridgeSide, Bridges};
use crate::consts::{BRIDGE_SAMPLE_LINKS, SECONDS_PER_DAY};
use crate::error::CodedError;
use crate::ports::{BridgeSymbols, CodeIndex, ProjectGroups, ProjectRepository, SymbolKey};

/// A symbol at one end of a link, with the sub project it lies in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MainSymbol {
    /// The name of the sub project.
    pub project: String,
    /// Id of the symbol in the newest snapshot of that sub project.
    pub id: u64,
    /// Its qualified name.
    pub qualified_name: String,
    /// Its kind.
    pub kind: &'static str,
    /// The relative path of its file.
    pub path: String,
}

/// One link: the consumer `from` uses the provider `to`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MainLinkReport {
    /// The consumer.
    pub from: MainSymbol,
    /// The provider.
    pub to: MainSymbol,
}

/// One rule with what it linked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MainRuleReport {
    /// Name of the rule.
    pub name: String,
    /// What the contract is made of.
    pub kind: BridgeKind,
    /// The contract in words.
    pub contract: String,
    /// Why the rule exists, if it says.
    pub reason: Option<String>,
    /// The symbols that offer the contract.
    pub provider: BridgeSide,
    /// The symbols that use it.
    pub consumer: BridgeSide,
    /// How many links the rule made; for a rule that was too wide, how many it would have made.
    pub links: u64,
    /// The code `CFG-107` for a rule that was too wide and so linked nothing.
    pub code: Option<&'static str>,
    /// The sub projects the rule names that have no scan yet, so nothing of them is linked.
    pub waiting: Vec<String>,
    /// The first links, at most `BRIDGE_SAMPLE_LINKS`.
    pub sample: Vec<MainLinkReport>,
}

/// A sub project and the snapshot the links were worked out from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SubScanReport {
    /// Id of the sub project.
    pub project: u64,
    /// Its name.
    pub name: String,
    /// Its newest snapshot, `None` before its first scan.
    pub snapshot: Option<u64>,
    /// When that snapshot was taken, in seconds since the Unix epoch.
    pub scanned_at: Option<i64>,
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
fn read_subs(
    ports: &MainPorts<'_>,
    main: &Project,
    bridges: &Bridges,
) -> Result<(Vec<SubSymbols>, Vec<Option<i64>>), CodedError> {
    let mut subs = Vec::new();
    let mut times = Vec::new();
    for (id, _) in ports.groups.sub_projects(main.id)? {
        let name = ports.projects.project(id)?.name.as_str().to_owned();
        let newest = ports.index.latest_snapshot(id)?;
        let named = bridges
            .rule
            .iter()
            .any(|rule| rule.provider.names_project(&name) || rule.consumer.names_project(&name));
        let symbols = match (&newest, named) {
            (Some(snapshot), true) => ports.symbols.bridge_symbols(snapshot.id)?,
            _ => Vec::new(),
        };
        times.push(newest.as_ref().map(|snapshot| snapshot.created.0));
        subs.push(SubSymbols {
            project: id,
            name,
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
    Ok(ports
        .index
        .symbol(snapshot, &SymbolKey::Id(end.symbol))?
        .map(|found| MainSymbol {
            project: sub.name.clone(),
            id: found.symbol.id.get(),
            qualified_name: found.symbol.qualified_name.as_str().to_owned(),
            kind: found.symbol.kind.label(),
            path: found.path.as_str().to_owned(),
        }))
}

fn sample(
    ports: &MainPorts<'_>,
    subs: &[SubSymbols],
    links: &[MainLink],
) -> Result<Vec<MainLinkReport>, CodedError> {
    let mut found = Vec::new();
    for link in links.iter().take(BRIDGE_SAMPLE_LINKS) {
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
                && (rule.provider.names_project(&sub.name)
                    || rule.consumer.names_project(&sub.name))
        })
        .map(|sub| sub.name.clone())
        .collect()
}

fn rule_report(
    rule: &BridgeRule,
    outcome: &MainOutcome,
    (waiting, sample): (Vec<String>, Vec<MainLinkReport>),
) -> MainRuleReport {
    MainRuleReport {
        name: rule.name.clone(),
        kind: rule.kind,
        contract: rule.contract.clone(),
        reason: rule.reason.clone(),
        provider: rule.provider.clone(),
        consumer: rule.consumer.clone(),
        links: links_of(outcome),
        code: outcome.code().map(codeskimr_codes::ErrorCode::id),
        waiting,
        sample,
    }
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
                rule.provider.names_project(&sub.name) || rule.consumer.names_project(&sub.name)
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
    let names: Vec<&str> = subs.iter().map(|sub| sub.name.as_str()).collect();
    check_sides(bridges, &names)?;
    let outcomes = link_main(bridges, &subs);
    let mut rules = Vec::new();
    for (rule, outcome) in bridges.rule.iter().zip(&outcomes) {
        let shown = match outcome {
            MainOutcome::Linked(links) => sample(ports, &subs, links)?,
            MainOutcome::TooWide(_) => Vec::new(),
        };
        rules.push(rule_report(
            rule,
            outcome,
            (waiting_for(rule, &subs), shown),
        ));
    }
    let oldest = oldest_when_stale(&subs, &times, (bridges, stale_days));
    Ok(Some(MainBridgeReport {
        max_links: bridges.max_links,
        subs: subs
            .iter()
            .zip(&times)
            .map(|(sub, time)| scan_report(sub, *time))
            .collect(),
        stale: oldest.is_some(),
        oldest,
        rules,
    }))
}

fn scan_report(sub: &SubSymbols, scanned_at: Option<i64>) -> SubScanReport {
    SubScanReport {
        project: sub.project.get(),
        name: sub.name.clone(),
        snapshot: sub.snapshot.map(SnapshotId::get),
        scanned_at,
    }
}
