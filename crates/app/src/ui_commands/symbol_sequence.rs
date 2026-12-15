//! The command behind the view "Sequence" of the explorer (ADR 0197): the calls that a function,
//! method or constructor makes, in the order of its code, and the calls those make in turn, down
//! to a depth. It reads the index only: the references of kind call with their place in the file.

use std::collections::BTreeMap;
use std::sync::Arc;

use codeskimr_application::access;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{SymbolKey, SymbolLabel, UsageEntry};
use codeskimr_application::registry::{Command, CommandDescriptor, CommandId, Request};
use codeskimr_application::root_lookup::Layering;
use codeskimr_codes::ErrorCode;
use codeskimr_domain::{
    Confidence, Direction, MODULE_NAME_SEPARATOR, NAME_SEPARATOR, Permission, ProjectId,
    ReferenceKind, SnapshotId, SymbolId, UsageQuery,
};
use serde::{Deserialize, Serialize};

use super::consts::{
    DIRECT_DEPTH, LINE_OFFSET, SEQUENCE_DEFAULT_DEPTH, SEQUENCE_MAX_CALLS, SEQUENCE_MAX_DEPTH,
    SYMBOLS_SEQUENCE, SYMBOLS_SEQUENCE_DESCRIPTION, SYMBOLS_SEQUENCE_TITLE, USAGES_LIMIT,
};
use super::usages::{Place, UsagesPorts, place};

/// The input of `symbols.sequence`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct SequenceInput {
    /// Id of the project.
    pub project: u64,
    /// Id of the symbol the sequence starts at.
    pub symbol: u64,
    /// Steps deep; zero or absent means the default, never more than the maximum.
    #[serde(default)]
    pub depth: u32,
    /// Whether presumed calls are listed too; they are by default.
    #[serde(default = "yes")]
    pub presumed: bool,
}

const fn yes() -> bool {
    true
}

/// A column of the diagram: the class or module that owns called symbols.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Participant {
    /// Qualified name of the owner, the key of the column.
    pub key: String,
    /// Short name of the owner.
    pub name: String,
    /// The namespace in front of it; empty if there is none.
    pub module: String,
}

/// One call, an arrow of the diagram.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Call {
    /// Number of the call in the order of the diagram, from 1.
    pub number: u32,
    /// Steps below the start: 1 for a call the start makes.
    pub depth: u32,
    /// Index in `participants` of the column the arrow leaves.
    pub from: usize,
    /// Index in `participants` of the column the arrow enters.
    pub to: usize,
    /// The symbol that makes the call.
    pub caller: Place,
    /// The symbol that is called; for a presumed call the first of the candidates.
    pub callee: Place,
    /// File of the call.
    pub path: String,
    /// Line of the call, from 1.
    pub line: u32,
    /// `certain` or `probable`.
    pub confidence: &'static str,
    /// Whether level 2 produced the reference.
    pub verified: bool,
    /// For a presumed call, every symbol it may reach; empty for a certain one.
    pub candidates: Vec<Place>,
}

/// The answer of `symbols.sequence`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SequenceOut {
    /// Id of the snapshot the answer is from.
    pub snapshot: u64,
    /// The symbol the sequence starts at; its owner is the first column.
    pub start: Place,
    /// Steps deep that were walked.
    pub depth: u32,
    /// The columns, in the order of their first appearance.
    pub participants: Vec<Participant>,
    /// The calls in the order of the code.
    pub calls: Vec<Call>,
    /// How many calls the limit left out.
    pub cut: u32,
}

/// The calls of one place in a file: the best reference, and for a presumed one every candidate.
struct Site {
    entry: UsageEntry,
    candidates: Vec<SymbolLabel>,
}

/// The owner of a qualified name: everything before its last separator, or the name itself.
fn owner_of(name: &str) -> &str {
    let dot = name.rfind(NAME_SEPARATOR);
    let colons = name.rfind(MODULE_NAME_SEPARATOR);
    match dot.into_iter().chain(colons).max() {
        Some(at) => name.get(..at).unwrap_or(name),
        None => name,
    }
}

/// The short name and the namespace of an owner.
fn split_owner(owner: &str) -> (&str, &str) {
    let rest = owner_of(owner);
    if rest.len() == owner.len() {
        return (owner, <&str>::default());
    }
    let name = owner.get(rest.len()..).unwrap_or(owner);
    (
        name.trim_start_matches(NAME_SEPARATOR)
            .trim_start_matches(MODULE_NAME_SEPARATOR),
        rest,
    )
}

/// The calls among `entries`, grouped by the place of the reference and in the order of the code.
/// A place with a certain reference is certain; a place with only probable ones lists them all.
fn sites(entries: Vec<UsageEntry>) -> Vec<Site> {
    let mut by_place: BTreeMap<(String, u32, u32), Vec<UsageEntry>> = BTreeMap::new();
    for entry in entries
        .into_iter()
        .filter(|one| one.reference.kind == ReferenceKind::Call)
    {
        let start = entry.reference.span.start();
        by_place
            .entry((entry.path.to_string(), start.line, start.column))
            .or_default()
            .push(entry);
    }
    by_place
        .into_values()
        .filter_map(|mut group| {
            group.sort_by(|a, b| a.to.qualified_name.cmp(&b.to.qualified_name));
            let at = group
                .iter()
                .position(|one| one.reference.confidence == Confidence::Certain);
            if let Some(at) = at {
                return Some(Site {
                    entry: group.swap_remove(at),
                    candidates: Vec::new(),
                });
            }
            let candidates = group.iter().map(|one| one.to.clone()).collect();
            group
                .into_iter()
                .next()
                .map(|entry| Site { entry, candidates })
        })
        .collect()
}

/// The state of one walk.
struct Walker<'a> {
    ports: &'a UsagesPorts,
    project: &'a Layering,
    snapshot: SnapshotId,
    input: SequenceInput,
    depth: u32,
    participants: Vec<Participant>,
    calls: Vec<Call>,
    cut: u32,
}

impl Walker<'_> {
    /// The index of the column of a symbol, added at its first appearance.
    fn column(&mut self, qualified_name: &str) -> usize {
        let owner = owner_of(qualified_name);
        if let Some(at) = self.participants.iter().position(|one| one.key == owner) {
            return at;
        }
        let (name, module) = split_owner(owner);
        self.participants.push(Participant {
            key: owner.to_owned(),
            name: name.to_owned(),
            module: module.to_owned(),
        });
        self.participants.len() - 1
    }

    fn site_call(&mut self, caller: &SymbolLabel, level: u32, site: &Site) -> Call {
        let reference = &site.entry.reference;
        Call {
            number: u32::try_from(self.calls.len() + 1).unwrap_or(u32::MAX),
            depth: level,
            from: self.column(caller.qualified_name.as_str()),
            to: self.column(site.entry.to.qualified_name.as_str()),
            caller: place(self.project, caller),
            callee: place(self.project, &site.entry.to),
            path: site.entry.path.to_string(),
            line: reference.span.start().line + LINE_OFFSET,
            confidence: reference.confidence.label(),
            verified: reference.verified,
            candidates: site
                .candidates
                .iter()
                .map(|one| place(self.project, one))
                .collect(),
        }
    }

    /// Lists the calls of `caller` and, for each certain one, the calls of its callee.
    fn walk(
        &mut self,
        caller: &SymbolLabel,
        level: u32,
        path: &mut Vec<SymbolId>,
    ) -> Result<(), CodedError> {
        let query = UsageQuery {
            symbol: caller.id,
            direction: Direction::Outgoing,
            depth: DIRECT_DEPTH,
            include_tests: false,
        };
        let page = self
            .ports
            .usages
            .usages(self.snapshot, &query, USAGES_LIMIT)?;
        let unseen = page.total.saturating_sub(page.entries.len());
        self.cut = self
            .cut
            .saturating_add(u32::try_from(unseen).unwrap_or(u32::MAX));
        path.push(caller.id);
        for site in sites(page.entries) {
            let presumed = !site.candidates.is_empty();
            if presumed && !self.input.presumed {
                continue;
            }
            if self.calls.len() >= SEQUENCE_MAX_CALLS {
                self.cut += 1;
                continue;
            }
            let call = self.site_call(caller, level, &site);
            self.calls.push(call);
            if !presumed && level < self.depth && !path.contains(&site.entry.to.id) {
                self.walk(&site.entry.to, level + 1, path)?;
            }
        }
        path.pop();
        Ok(())
    }
}

/// The depth of the diagram: the default for 0, never more than the largest depth.
fn depth_of(requested: u32) -> u32 {
    if requested == 0 {
        SEQUENCE_DEFAULT_DEPTH
    } else {
        requested
    }
    .min(SEQUENCE_MAX_DEPTH)
}

/// The calls of a symbol in the order of the code.
pub struct SymbolSequence {
    pub(super) ports: Arc<UsagesPorts>,
}

impl SymbolSequence {
    fn sequence(&self, input: SequenceInput) -> Result<SequenceOut, CodedError> {
        let ports = &self.ports;
        let (project, snapshot) = ports.current(ProjectId::new(input.project))?;
        let project = Layering::load(project, ports.index.as_ref(), snapshot)?;
        let detail = ports
            .index
            .symbol(snapshot, &SymbolKey::Id(SymbolId::new(input.symbol)))?
            .ok_or_else(|| CodedError::new(ErrorCode::SymbolNotFound))?;
        if !detail.symbol.kind.is_callable() {
            return Err(CodedError::new(ErrorCode::SymbolHasNoBody));
        }
        let start = SymbolLabel {
            id: detail.symbol.id,
            qualified_name: detail.symbol.qualified_name.clone(),
            kind: detail.symbol.kind,
        };
        let depth = depth_of(input.depth);
        let mut walker = Walker {
            ports,
            project: &project,
            snapshot,
            input,
            depth,
            participants: Vec::new(),
            calls: Vec::new(),
            cut: 0,
        };
        walker.column(start.qualified_name.as_str());
        walker.walk(&start, 1, &mut Vec::new())?;
        Ok(SequenceOut {
            snapshot: snapshot.get(),
            start: place(&project, &start),
            depth,
            participants: walker.participants,
            calls: walker.calls,
            cut: walker.cut,
        })
    }
}

impl Command for SymbolSequence {
    type Input = SequenceInput;
    type Output = SequenceOut;

    const DESCRIPTOR: CommandDescriptor = CommandDescriptor {
        id: CommandId::new(SYMBOLS_SEQUENCE),
        title_key: SYMBOLS_SEQUENCE_TITLE,
        description_key: SYMBOLS_SEQUENCE_DESCRIPTION,
        shortcut: None,
        read_only: true,
        permission: Permission::Read,
    };

    fn execute(&self, request: Request<'_, Self>) -> Result<SequenceOut, CodedError> {
        access::require(request.principal, Permission::Read)?;
        self.sequence(request.input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use codeskimr_application::ports::SymbolLabel;
    use codeskimr_domain::RelativePath;
    use codeskimr_domain::{
        Confidence, FileId, Position, QualifiedName, Reference, ReferenceId, Span, SymbolKind,
    };

    fn entry(id: u64, to: &str, confidence: Confidence, line: u32) -> UsageEntry {
        let at = |column| Position { line, column };
        let label = |id: u64, name: &str| SymbolLabel {
            id: SymbolId::new(id),
            qualified_name: QualifiedName::new(name).unwrap(),
            kind: SymbolKind::Method,
        };
        UsageEntry {
            depth: 1,
            reference: Reference {
                id: ReferenceId::new(id),
                from: SymbolId::new(1),
                to: SymbolId::new(id),
                file: FileId::new(1),
                span: Span::new(at(4), at(9)).unwrap(),
                kind: ReferenceKind::Call,
                confidence,
                verified: false,
            },
            path: RelativePath::new("a.cs").unwrap(),
            from: label(1, "Demo.Driver.Go"),
            to: label(id, to),
        }
    }

    #[test]
    fn a_place_with_only_probable_references_is_presumed_and_lists_its_candidates() {
        let found = sites(vec![
            entry(10, "Demo.Left.Run", Confidence::Probable, 7),
            entry(11, "Demo.Right.Run", Confidence::Probable, 7),
            entry(12, "Demo.Left.Stop", Confidence::Certain, 9),
        ]);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].candidates.len(), 2);
        assert_eq!(found[1].candidates.len(), 0);
    }

    #[test]
    fn a_certain_reference_makes_its_place_certain() {
        let found = sites(vec![
            entry(10, "Demo.Left.Run", Confidence::Probable, 7),
            entry(11, "Demo.Right.Run", Confidence::Certain, 7),
        ]);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].candidates.len(), 0);
    }

    #[test]
    fn the_owner_of_a_name_is_everything_before_its_last_separator() {
        let cases = [
            ("Shop.Orders.OrderService.Place", "Shop.Orders.OrderService"),
            ("crate::orders::place", "crate::orders"),
            ("place", "place"),
        ];
        for (name, owner) in cases {
            assert_eq!(owner_of(name), owner, "{name}");
        }
    }

    #[test]
    fn an_owner_is_split_into_its_short_name_and_its_namespace() {
        assert_eq!(
            split_owner("Shop.Orders.OrderService"),
            ("OrderService", "Shop.Orders")
        );
        assert_eq!(split_owner("OrderService"), ("OrderService", ""));
    }
}
