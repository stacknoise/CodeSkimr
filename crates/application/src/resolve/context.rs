//! What the resolver knows while it runs: the symbol table, the imports of every file and the
//! type hierarchy found so far.

use std::collections::{HashMap, HashSet};
use std::sync::{PoisonError, RwLock};

use codeskimr_domain::{
    FileId, GENERATED_FIELD_SIGNATURE, ReferenceKind, Symbol, SymbolId, SymbolKind,
};

use super::hierarchy::Hierarchy;
use super::kinds::is_type;
use super::lookup::Hit;
use super::table::SymbolTable;
use crate::ports::{PendingReference, Reach, Receiver};

/// The state of one resolution run.
pub struct Context<'a> {
    pub(super) table: SymbolTable<'a>,
    /// Qualified names of the namespaces each file imports.
    pub(super) imports: HashMap<FileId, HashSet<String>>,
    /// The bare names each file imports from outside the project (`Node` in `use tree_sitter::Node`):
    /// an import with a root that reaches no symbol. Such a name is no type of the project.
    pub(super) outside: HashMap<FileId, HashSet<String>>,
    pub(super) hierarchy: Hierarchy,
    /// The members that replace a member, by that member; valid for the hierarchy as it is now.
    pub(super) replacements: RwLock<HashMap<SymbolId, Vec<&'a Symbol>>>,
    /// Most candidates a place may reach through the bare name.
    pub(super) max_candidates: usize,
    /// The members that stand in no type but in a module (a Rust `impl` of a type of another module):
    /// only these can belong to a type by their qualified name.
    pub(super) apart: HashSet<SymbolId>,
    /// The fields that the build generates from names in markup (ADR 0294): they belong to every
    /// type of the name that their qualified name starts with.
    pub(super) generated: HashSet<SymbolId>,
    /// The language family of each file as a number; names reach only symbols of their own family.
    families: HashMap<FileId, u32>,
    /// The files whose top-level names are visible from every file of the project (ADR 0178).
    global_files: HashSet<FileId>,
    /// Files whose members of unknown receivers go by reach first (ADR 0309).
    reached_member_files: HashSet<FileId>,
    /// The tests, test data and examples (ADR 0301).
    example_files: HashSet<FileId>,
    /// The package of each file and what each package reaches (ADR 0136).
    packages: PackageReach,
    /// The names of the packages of the project: an import that starts with another name is a library's.
    package_names: HashSet<String>,
    /// The files whose packages are unknown because the scan holds no manifest: their imports are never a library's.
    unmanifested_files: HashSet<FileId>,
}

/// What a name written in one file sees of the other files: the family and the package of the
/// file, taken once for all the symbols of a lookup.
#[derive(Clone, Copy)]
pub struct Viewpoint<'c> {
    family: Option<&'c u32>,
    reachable_packages: Option<&'c HashSet<usize>>,
}

/// The packages of the files and the packages that each package may use.
struct PackageReach {
    package_of: HashMap<FileId, usize>,
    units: Vec<HashSet<usize>>,
}

impl<'a> Context<'a> {
    /// Starts with an empty state over `table`.
    pub fn new(table: SymbolTable<'a>, max_candidates: usize, reach: &Reach) -> Self {
        let apart = apart_members(&table);
        Self {
            generated: generated_fields(&table),
            table,
            apart,
            imports: HashMap::new(),
            outside: HashMap::new(),
            hierarchy: Hierarchy::default(),
            replacements: RwLock::default(),
            max_candidates,
            families: numbered(&reach.families),
            global_files: reach.global_files.clone(),
            reached_member_files: reach.reached_member_files.clone(),
            example_files: reach.example_files.clone(),
            package_names: reach.package_names.clone(),
            unmanifested_files: reach.unmanifested_files.clone(),
            packages: PackageReach {
                package_of: reach.package_of.clone(),
                units: reach.units.clone(),
            },
        }
    }

    /// Whether `name` is the name of a package of the project.
    pub(super) fn is_package(&self, name: &str) -> bool {
        self.package_names.contains(name)
    }

    /// Whether a name written in `from` may mean a symbol declared in `to`: both files are of one
    /// language family (or one has none) and the package of `to` is one that the package of `from`
    /// may use (or one of them has no package).
    pub fn is_reachable(&self, from: FileId, to: FileId) -> bool {
        self.sees(self.viewpoint(from), to)
    }

    /// What a name written in `file` sees, to ask for many symbols of `sees`.
    pub fn viewpoint(&self, file: FileId) -> Viewpoint<'_> {
        Viewpoint {
            family: self.families.get(&file),
            reachable_packages: self
                .packages
                .package_of
                .get(&file)
                .and_then(|package| self.packages.units.get(*package)),
        }
    }

    /// Whether a viewpoint sees the symbols of file `to`.
    pub fn sees(&self, from: Viewpoint<'_>, to: FileId) -> bool {
        let same_family = match (from.family, self.families.get(&to)) {
            (Some(own), Some(other)) => own == other,
            _ => true,
        };
        same_family && self.is_in_reach(from.reachable_packages, to)
    }

    /// Whether the package of `to` is among the `reachable` ones (`None`: no limit).
    fn is_in_reach(&self, reachable: Option<&HashSet<usize>>, to: FileId) -> bool {
        match (reachable, self.packages.package_of.get(&to)) {
            (Some(reachable), Some(package)) => reachable.contains(package),
            _ => true,
        }
    }

    /// Whether a member of unknown receiver type in `from` may mean a symbol of file `to`: code
    /// never means a symbol of a test or an example by the bare name of a member (ADR 0301).
    pub fn may_mean(&self, from: FileId, to: FileId) -> bool {
        self.example_files.contains(&from) || !self.example_files.contains(&to)
    }

    /// Whether a member of an unknown receiver in `file` is looked for among the symbols that the
    /// file reaches first (ADR 0309).
    pub fn has_reached_members(&self, file: FileId) -> bool {
        self.reached_member_files.contains(&file)
    }

    /// Whether the file writes its names in a flat namespace of the project (ADR 0178): a name
    /// that a single top-level declaration of the project bears is then reached without import.
    pub fn has_global_names(&self, file: FileId) -> bool {
        self.global_files.contains(&file)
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
        if hits.is_empty() && self.is_library_import(occurrence) {
            let bare = occurrence
                .target
                .split_last()
                .map_or(occurrence.target.as_str(), |(_, _, last)| last);
            self.outside
                .entry(occurrence.file)
                .or_default()
                .insert(bare.to_owned());
        }
        let names = hits
            .iter()
            .filter_map(|hit| self.table.get(hit.to))
            .map(|symbol| symbol.qualified_name.as_str().to_owned());
        self.imports
            .entry(occurrence.file)
            .or_default()
            .extend(names);
    }

    /// Whether the import starts with a name that is no package of the project and no module or
    /// namespace of it (`tree_sitter`, but not `common` in `use common::Call` next to `mod common`).
    fn is_library_import(&self, occurrence: &PendingReference) -> bool {
        let Some(Receiver::Root(root)) = &occurrence.receiver else {
            return false;
        };
        !self.unmanifested_files.contains(&occurrence.file)
            && !self.package_names.contains(root.as_str())
            && !Self::has_qualifier(self.table.named(root.as_str()))
    }

    fn learn_bases(&mut self, occurrence: &PendingReference, hits: &[Hit]) {
        let from_is_type = self
            .table
            .get(occurrence.from)
            .is_some_and(|symbol| is_type(symbol.kind));
        if from_is_type {
            self.replacements
                .get_mut()
                .unwrap_or_else(PoisonError::into_inner)
                .clear();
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

/// The fields that the build generates from names in markup (ADR 0294).
fn generated_fields(table: &SymbolTable<'_>) -> HashSet<SymbolId> {
    table
        .symbols()
        .filter(|symbol| {
            symbol.kind == SymbolKind::Field
                && symbol.signature.as_deref() == Some(GENERATED_FIELD_SIGNATURE)
        })
        .map(|symbol| symbol.id)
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
