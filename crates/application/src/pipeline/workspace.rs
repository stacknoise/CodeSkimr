//! The packages of a workspace in a scan (ADR 0136): which package each file belongs to, which
//! packages a package may use, and the dependencies that an import states without naming a symbol.

use std::collections::{HashMap, HashSet};

use codeskimr_domain::{
    Confidence, FileId, LanguageId, Reference, ReferenceKind, SourceFile, Span, Symbol, SymbolId,
    SymbolKind,
};

use crate::consts::{PATH_SEPARATOR, PROJECT_ROOT_FOLDER};
use crate::ids::IdSequence;
use crate::ports::{CrateRoot, PendingReference, Reach, Receiver, WorkspaceCrate};

/// The packages of the project and the files they hold.
pub struct Workspace {
    crates: Vec<WorkspaceCrate>,
    by_name: HashMap<String, usize>,
    by_folder: HashMap<String, usize>,
}

impl Workspace {
    /// The packages `crates`.
    pub fn new(crates: Vec<WorkspaceCrate>) -> Self {
        let by_name = crates
            .iter()
            .enumerate()
            .map(|(index, package)| (package.name.clone(), index))
            .collect();
        let by_folder = crates
            .iter()
            .enumerate()
            .map(|(index, package)| (package.folder.clone(), index))
            .collect();
        Self {
            crates,
            by_name,
            by_folder,
        }
    }

    /// The package that holds `path`: the one with the longest folder around it.
    fn package_of(&self, path: &str) -> Option<usize> {
        let mut folder = path;
        while let Some((parent, _)) = folder.rsplit_once(PATH_SEPARATOR) {
            if let Some(index) = self.by_folder.get(parent) {
                return Some(*index);
            }
            folder = parent;
        }
        self.by_folder.get(PROJECT_ROOT_FOLDER).copied()
    }

    /// Adds to `reach` the package of each of `files` and what each package may use: itself, the
    /// packages it lists as dependencies and theirs.
    pub fn reach<'f>(
        &self,
        files: impl Iterator<Item = &'f SourceFile> + Clone,
        reach: &mut Reach,
    ) {
        reach.package_names = self.by_name.keys().cloned().collect();
        reach.package_names.extend(
            self.crates
                .iter()
                .flat_map(|package| package.aliases.iter())
                .filter(|(_, real)| self.by_name.contains_key(real))
                .map(|(written, _)| written.clone()),
        );
        let languages = self.languages(files.clone());
        reach.package_of = files
            .filter_map(|file| {
                let package = self.package_of(file.path.as_str())?;
                (languages.get(package).copied().flatten() == Some(&file.language))
                    .then_some((file.id, package))
            })
            .collect();
        reach.units = (0..self.crates.len()).map(|at| self.closure(at)).collect();
    }

    /// The language of the root file of each package, by position: only files of that language
    /// belong to the package (a TypeScript file in the folder of a cargo package does not).
    fn languages<'f>(
        &self,
        files: impl Iterator<Item = &'f SourceFile>,
    ) -> Vec<Option<&'f LanguageId>> {
        let mut found = vec![None; self.crates.len()];
        let roots: HashMap<&str, usize> = self
            .crates
            .iter()
            .enumerate()
            .map(|(at, package)| (package.root_file.as_str(), at))
            .collect();
        for file in files {
            if let Some(&at) = roots.get(file.path.as_str())
                && let Some(slot) = found.get_mut(at)
            {
                *slot = Some(&file.language);
            }
        }
        found
    }

    /// The package `at` and every package that it uses, directly or through others.
    fn closure(&self, at: usize) -> HashSet<usize> {
        let mut seen = HashSet::from([at]);
        let mut open = vec![at];
        while let Some(current) = open.pop() {
            let used = self.crates.get(current).map_or(&[][..], |c| &c.uses[..]);
            for index in used.iter().filter_map(|name| self.by_name.get(name)) {
                if seen.insert(*index) {
                    open.push(*index);
                }
            }
        }
        seen
    }

    /// The module symbol of the root file of each package that has one.
    pub fn roots(&self, files: &[&SourceFile], symbols: &[Symbol]) -> Vec<CrateRoot> {
        let root_of: HashMap<FileId, &WorkspaceCrate> = files
            .iter()
            .filter_map(|file| {
                let package = self.crates.iter().find(|c| c.root_file == file.path)?;
                Some((file.id, package))
            })
            .collect();
        let mut roots: HashMap<&str, SymbolId> = HashMap::new();
        for symbol in symbols.iter().filter(|s| s.kind == SymbolKind::Module) {
            if let Some(package) = root_of.get(&symbol.file) {
                let known = roots.entry(package.name.as_str()).or_insert(symbol.id);
                *known = (*known).min(symbol.id);
            }
        }
        let mut found: Vec<CrateRoot> = roots
            .into_iter()
            .map(|(name, module)| CrateRoot {
                name: name.to_owned(),
                module,
            })
            .collect();
        found.sort_by(|a, b| a.name.cmp(&b.name));
        found
    }

    /// The imports of `names` that name another package of the workspace and that `resolved` did
    /// not map onto a symbol (it is generated by the build, or a macro makes it): a dependency on
    /// the root module of that package. The dependency is certain, only the symbol is not known.
    pub fn imports(
        &self,
        names: &[PendingReference],
        (resolved, roots): (&[Reference], &[CrateRoot]),
        (package_of, ids): (&HashMap<FileId, usize>, &IdSequence),
    ) -> Vec<Reference> {
        let mapped: HashSet<(SymbolId, FileId, Span)> = resolved
            .iter()
            .filter(|reference| reference.kind == ReferenceKind::Import)
            .map(|reference| (reference.from, reference.file, reference.span))
            .collect();
        let modules: HashMap<&str, SymbolId> = roots
            .iter()
            .map(|root| (root.name.as_str(), root.module))
            .collect();
        names
            .iter()
            .filter(|name| name.kind == ReferenceKind::Import)
            .filter(|name| !mapped.contains(&(name.from, name.file, name.span)))
            .filter_map(|name| {
                let Some(Receiver::Root(root)) = &name.receiver else {
                    return None;
                };
                let index = *self.by_name.get(root.as_str())?;
                let package = self.crates.get(index)?;
                let own = package_of.get(&name.file) == Some(&index);
                let to = modules.get(package.name.as_str()).filter(|_| !own)?;
                Some(Reference {
                    id: ids.reference(),
                    from: name.from,
                    to: *to,
                    file: name.file,
                    span: name.span,
                    kind: ReferenceKind::Import,
                    confidence: Confidence::Certain,
                    verified: false,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use codeskimr_domain::{ContentHash, Loc, RelativePath, SnapshotId};

    use super::*;

    fn file(id: u64, path: &str, language: &str) -> SourceFile {
        SourceFile {
            id: FileId::new(id),
            snapshot: SnapshotId::new(1),
            path: RelativePath::new(path).unwrap(),
            language: LanguageId::new(language).unwrap(),
            content_hash: ContentHash::new("h").unwrap(),
            loc: Loc(1),
            syntax_problems: Vec::new(),
            legacy_text: false,
        }
    }

    fn package(name: &str, folder: &str, uses: &[&str]) -> WorkspaceCrate {
        WorkspaceCrate {
            name: name.to_owned(),
            folder: folder.to_owned(),
            root_file: RelativePath::new(format!("{folder}/src/lib.rs")).unwrap(),
            uses: uses.iter().map(|used| (*used).to_owned()).collect(),
            aliases: Vec::new(),
        }
    }

    #[test]
    fn a_renamed_dependency_on_a_package_of_the_workspace_is_a_package_name() {
        let mut user = package("user", "user", &["core_lib", "serde"]);
        user.aliases = vec![
            ("core".to_owned(), "core_lib".to_owned()),
            ("json".to_owned(), "serde_json".to_owned()),
        ];
        let workspace = Workspace::new(vec![user, package("core_lib", "core_lib", &[])]);
        let mut reach = Reach::default();
        workspace.reach(std::iter::empty(), &mut reach);
        assert!(reach.package_names.contains("core"));
        assert!(reach.package_names.contains("core_lib"));
        assert!(!reach.package_names.contains("json"));
    }

    #[test]
    fn only_files_of_the_language_of_the_package_belong_to_it() {
        let workspace = Workspace::new(vec![package("a", "a", &["b"]), package("b", "b", &[])]);
        let files = [
            file(1, "a/src/lib.rs", "rust"),
            file(2, "a/web/page.ts", "typescript"),
            file(3, "b/src/lib.rs", "rust"),
            file(4, "b/web/page.ts", "typescript"),
        ];
        let mut reach = Reach::default();
        workspace.reach(files.iter(), &mut reach);
        assert_eq!(reach.package_of.get(&FileId::new(1)), Some(&0));
        assert_eq!(reach.package_of.get(&FileId::new(3)), Some(&1));
        assert!(!reach.package_of.contains_key(&FileId::new(2)));
        assert!(!reach.package_of.contains_key(&FileId::new(4)));
        assert_eq!(reach.units[0], HashSet::from([0, 1]));
        assert_eq!(reach.units[1], HashSet::from([1]));
    }
}
