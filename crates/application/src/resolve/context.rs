//! What the resolver knows while it runs: the symbol table, the imports of every file and the
//! type hierarchy found so far.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use codeskimr_domain::{FileId, ReferenceKind, Symbol, SymbolId, SymbolKind};

use super::hierarchy::Hierarchy;
use super::kinds::is_type;
use super::lookup::Hit;
use super::table::SymbolTable;
use crate::ports::PendingReference;

/// The state of one resolution run.
pub struct Context<'a> {
    pub(super) table: SymbolTable<'a>,
    /// Qualified names of the namespaces each file imports.
    pub(super) imports: HashMap<FileId, HashSet<String>>,
    pub(super) hierarchy: Hierarchy,
    /// The members that replace a member, by that member; valid for the hierarchy as it is now.
    pub(super) replacements: RefCell<HashMap<SymbolId, Vec<&'a Symbol>>>,
    /// Most candidates a place may reach through the bare name.
    pub(super) max_candidates: usize,
    /// The members that stand in no type but in a module (a Rust `impl` of a type of another module):
    /// only these can belong to a type by their qualified name.
    pub(super) apart: HashSet<SymbolId>,
    /// The language family of each file as a number; names reach only symbols of their own family.
    families: HashMap<FileId, u32>,
}

impl<'a> Context<'a> {
    /// Starts with an empty state over `table`.
    pub fn new(
        table: SymbolTable<'a>,
        max_candidates: usize,
        families: &HashMap<FileId, String>,
    ) -> Self {
        let apart = apart_members(&table);
        Self {
            table,
            apart,
            imports: HashMap::new(),
            hierarchy: Hierarchy::default(),
            replacements: RefCell::default(),
            max_candidates,
            families: numbered(families),
        }
    }

    /// Whether a name written in `from` may mean a symbol declared in `to`: both files are of one
    /// language family, or the family of one of them is unknown.
    pub fn is_reachable(&self, from: FileId, to: FileId) -> bool {
        self.is_in_family(self.families.get(&from), to)
    }

    /// Whether a symbol of file `to` is of the family `own` (`None`: unknown, reaches all).
    pub fn is_in_family(&self, own: Option<&u32>, to: FileId) -> bool {
        match (own, self.families.get(&to)) {
            (Some(own), Some(other)) => own == other,
            _ => true,
        }
    }

    /// The number of the family of a file, `None` if it has none.
    pub fn family_of(&self, file: FileId) -> Option<&u32> {
        self.families.get(&file)
    }

    /// Takes in what a resolved occurrence tells: an import widens what its file sees, a base
    /// type widens what its type inherits.
    pub fn learn(&mut self, occurrence: &PendingReference, hits: &[Hit]) {
        match occurrence.kind {
            ReferenceKind::Import => self.learn_imports(occurrence, hits),
            ReferenceKind::Inherit | ReferenceKind::Implement => {
                self.learn_bases(occurrence, hits);
            }
            _ => {}
        }
    }

    fn learn_imports(&mut self, occurrence: &PendingReference, hits: &[Hit]) {
        let names = hits
            .iter()
            .filter_map(|hit| self.table.get(hit.to))
            .map(|symbol| symbol.qualified_name.as_str().to_owned());
        self.imports
            .entry(occurrence.file)
            .or_default()
            .extend(names);
    }

    fn learn_bases(&mut self, occurrence: &PendingReference, hits: &[Hit]) {
        let from_is_type = self
            .table
            .get(occurrence.from)
            .is_some_and(|symbol| is_type(symbol.kind));
        if from_is_type {
            self.replacements.get_mut().clear();
            for hit in hits {
                self.hierarchy.add(occurrence.from, hit.to);
            }
        }
    }
}

/// The families as numbers, so that a lookup compares integers instead of texts.
fn numbered(families: &HashMap<FileId, String>) -> HashMap<FileId, u32> {
    let mut numbers: HashMap<&str, u32> = HashMap::new();
    families
        .iter()
        .map(|(file, family)| {
            let next = u32::try_from(numbers.len()).unwrap_or(u32::MAX);
            (*file, *numbers.entry(family.as_str()).or_insert(next))
        })
        .collect()
}

/// The methods and properties whose parent is no type.
fn apart_members(table: &SymbolTable<'_>) -> HashSet<SymbolId> {
    table
        .symbols()
        .filter(|symbol| matches!(symbol.kind, SymbolKind::Method | SymbolKind::Property))
        .filter(|symbol| {
            symbol
                .parent
                .and_then(|parent| table.get(parent))
                .is_some_and(|parent| !is_type(parent.kind))
        })
        .map(|symbol| symbol.id)
        .collect()
}
