//! The links of a main project in the view of one sub project (ADR 0256, point 5, mock 109 C): the
//! usages of a symbol list the bridge links that reach into other sub projects. The links are
//! worked out from the newest snapshot of each sub project and kept in memory until one of them
//! has a newer one or the rules change.

use std::sync::{Arc, Mutex, PoisonError};

use codeskimr_domain::{Direction, Project, ProjectId, RelativePath, SnapshotId, SymbolId};

use crate::bridge_main_report::{MainPorts, read_subs};
use crate::bridges_main::{MainOutcome, check_sides, link_main};
use crate::config::{BridgeKind, Bridges};
use crate::consts::BRIDGE_CACHE_SNAPSHOTS;
use crate::error::CodedError;
use crate::ports::{SymbolKey, SymbolLabel};

/// One sub project of the view with the snapshot its links come from.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ViewSub {
    project: ProjectId,
    name: String,
    snapshot: Option<SnapshotId>,
}

/// The links of the rules of a main project, without the symbols they were worked out from.
#[derive(Debug)]
pub struct MainView {
    subs: Vec<ViewSub>,
    rules: Vec<(String, BridgeKind, String)>,
    outcomes: Vec<MainOutcome>,
}

/// The symbol at the other end of a link that reaches into another sub project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrossNeighbour {
    /// The name of the rule.
    pub rule: String,
    /// What the contract is made of.
    pub kind: BridgeKind,
    /// The contract in words.
    pub contract: String,
    /// The sub project the symbol lies in.
    pub project: ProjectId,
    /// Its name.
    pub project_name: String,
    /// The symbol at the other end.
    pub symbol: SymbolLabel,
    /// The file of that symbol.
    pub path: RelativePath,
}

impl MainView {
    /// The links that end at `symbol` of the sub project `project` (`Incoming`: its consumers) or
    /// start at it (`Outgoing`: its providers), as the rule and the other end `(sub project,
    /// symbol)`, in the order of the rules. Links inside the sub project are not listed: its own
    /// page has them.
    #[must_use]
    pub fn uses_of(
        &self,
        (project, symbol): (ProjectId, SymbolId),
        direction: Direction,
    ) -> Vec<(usize, ProjectId, SymbolId)> {
        let mut found = Vec::new();
        for (at, outcome) in self.outcomes.iter().enumerate() {
            let MainOutcome::Linked(links) = outcome else {
                continue;
            };
            for link in links {
                let (mine, other) = match direction {
                    Direction::Incoming => (link.to, link.from),
                    Direction::Outgoing => (link.from, link.to),
                };
                if mine.project == project && mine.symbol == symbol && other.project != project {
                    found.push((at, other.project, other.symbol));
                }
            }
        }
        found
    }

    /// The neighbours of `symbol` in other sub projects, their symbols read from `ports`; one whose
    /// symbol its snapshot no longer holds is left out.
    ///
    /// # Errors
    /// A coded failure of the `STO` group.
    pub fn neighbours(
        &self,
        ports: &MainPorts<'_>,
        at: (ProjectId, SymbolId),
        direction: Direction,
    ) -> Result<Vec<CrossNeighbour>, CodedError> {
        let mut found = Vec::new();
        for (rule, project, symbol) in self.uses_of(at, direction) {
            let Some(sub) = self.subs.iter().find(|sub| sub.project == project) else {
                continue;
            };
            let Some(snapshot) = sub.snapshot else {
                continue;
            };
            let Some(other) = ports.index.symbol(snapshot, &SymbolKey::Id(symbol))? else {
                continue;
            };
            let Some((name, kind, contract)) = self.rules.get(rule).cloned() else {
                continue;
            };
            found.push(CrossNeighbour {
                rule: name,
                kind,
                contract,
                project,
                project_name: sub.name.clone(),
                symbol: SymbolLabel {
                    id: other.symbol.id,
                    qualified_name: other.symbol.qualified_name.clone(),
                    kind: other.symbol.kind,
                },
                path: other.path,
            });
        }
        Ok(found)
    }
}

/// One sub project in the key of a view: its name too, so that a rename shows without a new scan.
#[derive(Debug, Clone, PartialEq, Eq)]
struct KeySub {
    project: ProjectId,
    name: String,
    snapshot: Option<SnapshotId>,
}

/// The name and newest snapshot of each sub project and the rules: what a view was worked out for.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Key {
    main: ProjectId,
    snapshots: Vec<KeySub>,
    bridges: Bridges,
}

/// Works out the views of main projects when they are asked for and keeps the newest few in
/// memory. Like [`crate::bridges::BridgeIndex`] it keeps only the links, not the symbols.
#[derive(Default)]
pub struct MainViews {
    cache: Mutex<Vec<(Key, Arc<MainView>)>>,
}

/// What a view of `main` is worked out for: the name and newest snapshot of each sub project and
/// the rules.
fn key_of(ports: &MainPorts<'_>, main: &Project, bridges: &Bridges) -> Result<Key, CodedError> {
    let mut snapshots = Vec::new();
    for (id, _) in ports.groups.sub_projects(main.id)? {
        snapshots.push(KeySub {
            project: id,
            name: ports.projects.project(id)?.name.as_str().to_owned(),
            snapshot: ports.index.latest_snapshot(id)?.map(|found| found.id),
        });
    }
    Ok(Key {
        main: main.id,
        snapshots,
        bridges: bridges.clone(),
    })
}

impl MainViews {
    /// The view of `main` for the newest snapshots of its sub projects and the rules `bridges`.
    ///
    /// # Errors
    /// `CFG-114` for a rule that names no sub project of `main`, otherwise a coded failure of the
    /// `STO` group.
    pub fn view(
        &self,
        ports: &MainPorts<'_>,
        main: &Project,
        bridges: &Bridges,
    ) -> Result<Arc<MainView>, CodedError> {
        let key = key_of(ports, main, bridges)?;
        if let Some(found) = self.cached(&key) {
            return Ok(found);
        }
        let (subs, _) = read_subs(ports, main, bridges)?;
        let paths: Vec<&str> = subs.iter().map(|sub| sub.path.as_str()).collect();
        check_sides(bridges, &paths)?;
        let view = Arc::new(MainView {
            outcomes: link_main(bridges, &subs),
            rules: bridges
                .rule
                .iter()
                .map(|rule| (rule.name.clone(), rule.kind, rule.contract.clone()))
                .collect(),
            subs: subs
                .iter()
                .map(|sub| ViewSub {
                    project: sub.project,
                    name: sub.name.clone(),
                    snapshot: sub.snapshot,
                })
                .collect(),
        });
        self.keep(key, &view);
        Ok(view)
    }

    fn cached(&self, key: &Key) -> Option<Arc<MainView>> {
        let cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
        cache
            .iter()
            .find(|(known, _)| known == key)
            .map(|(_, view)| Arc::clone(view))
    }

    fn keep(&self, key: Key, view: &Arc<MainView>) {
        let mut cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
        cache.retain(|(known, _)| known.main != key.main);
        cache.push((key, Arc::clone(view)));
        let surplus = cache.len().saturating_sub(BRIDGE_CACHE_SNAPSHOTS);
        cache.drain(..surplus);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bridges_main::{MainEnd, MainLink};

    fn end(project: u64, symbol: u64) -> MainEnd {
        MainEnd {
            project: ProjectId::new(project),
            symbol: SymbolId::new(symbol),
        }
    }

    fn view_of(links: Vec<MainLink>) -> MainView {
        MainView {
            subs: Vec::new(),
            rules: vec![("orders".to_owned(), BridgeKind::Route, "GET /".to_owned())],
            outcomes: vec![MainOutcome::Linked(links)],
        }
    }

    #[test]
    fn a_link_inside_the_sub_project_is_left_to_its_own_page() {
        let view = view_of(vec![
            MainLink {
                from: end(2, 1),
                to: end(1, 1),
            },
            MainLink {
                from: end(1, 2),
                to: end(1, 1),
            },
        ]);
        let at = (ProjectId::new(1), SymbolId::new(1));
        assert_eq!(
            view.uses_of(at, Direction::Incoming),
            [(0, ProjectId::new(2), SymbolId::new(1))]
        );
        assert_eq!(view.uses_of(at, Direction::Outgoing), []);
    }

    #[test]
    fn the_same_symbol_id_in_another_sub_project_is_another_symbol() {
        let view = view_of(vec![MainLink {
            from: end(2, 1),
            to: end(1, 1),
        }]);
        let other = (ProjectId::new(3), SymbolId::new(1));
        assert_eq!(view.uses_of(other, Direction::Incoming), []);
    }
}
