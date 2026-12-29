//! Mapping from file extensions to language packs.

use std::collections::HashMap;
use std::path::Path;

use codeskimr_domain::LanguageId;

use crate::consts::EXTENSION_DOT;

/// Which language a file belongs to, decided by its extension.
///
/// The map is filled by the composition root from the installed language packs, so this crate
/// knows no language by name.
#[derive(Debug, Clone, Default)]
pub struct LanguageMap {
    by_extension: HashMap<String, LanguageId>,
    /// Extensions that more than one language claims, with the languages that take them over
    /// from the one in `by_extension` (ADR 0174).
    shared: HashMap<String, Vec<LanguageId>>,
    /// Shared extensions whose language the project has fixed by a setting.
    chosen: HashMap<String, LanguageId>,
}

impl LanguageMap {
    /// An empty map: no file is recognised.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers `extension` (without the dot, case-insensitive; it may hold dots, as `module.css`,
    /// then it is the ending of the file name) for `language`. A later call for
    /// the same extension replaces the earlier one.
    pub fn insert(&mut self, extension: &str, language: LanguageId) {
        self.by_extension.insert(extension.to_lowercase(), language);
    }

    /// Registers `language` as a candidate for `extension`, which another language owns: files
    /// with it go to `language` in a project that holds files of `language` and none of the
    /// owner (see [`LanguageMap::settle`]).
    pub fn insert_shared(&mut self, extension: &str, language: LanguageId) {
        self.shared
            .entry(extension.to_lowercase())
            .or_default()
            .push(language);
    }

    /// Fixes the language of the files with the shared `extension` whatever the project holds. A
    /// language that neither owns the extension nor is a candidate for it is ignored, so the
    /// files are settled by the project as before; the result tells whether the choice counts.
    pub fn choose(&mut self, extension: &str, language: &LanguageId) -> bool {
        let key = extension.to_lowercase();
        let owner = self.by_extension.get(&key);
        let possible = owner == Some(language)
            || self
                .shared
                .get(&key)
                .is_some_and(|candidates| candidates.contains(language));
        if possible {
            self.chosen.insert(key, language.clone());
        }
        possible
    }

    /// The languages that may own the shared extension of `path`, in the order of registration;
    /// empty for any other file.
    #[must_use]
    pub fn candidates(&self, path: &Path) -> &[LanguageId] {
        path.extension()
            .and_then(|extension| extension.to_str())
            .and_then(|extension| self.shared.get(&extension.to_lowercase()))
            .map_or(&[], Vec::as_slice)
    }

    /// The language of a file with a shared extension, given the languages of the files of the
    /// project that have no shared extension: the owner if it is there, else the first
    /// candidate that is, else the owner.
    #[must_use]
    pub fn settle<'a>(&'a self, path: &Path, present: &[&LanguageId]) -> Option<&'a LanguageId> {
        let owner = self.detect(path)?;
        if let Some(chosen) = self.chosen_for(path) {
            return Some(chosen);
        }
        if present.contains(&owner) {
            return Some(owner);
        }
        let taken = self
            .candidates(path)
            .iter()
            .find(|candidate| present.contains(candidate));
        Some(taken.unwrap_or(owner))
    }

    /// The language the project fixed for the shared extension of `path`, if it did.
    fn chosen_for(&self, path: &Path) -> Option<&LanguageId> {
        let extension = path.extension()?.to_str()?;
        self.chosen.get(&extension.to_lowercase())
    }

    /// Whether the extension of `path` is claimed by more than one language.
    #[must_use]
    pub fn is_shared(&self, path: &Path) -> bool {
        !self.candidates(path).is_empty()
    }

    /// The language of the file at `path`, if its extension is registered.
    #[must_use]
    pub fn detect(&self, path: &Path) -> Option<&LanguageId> {
        let name = path.file_name()?.to_str()?.to_lowercase();
        // The longest ending of the file name that is registered: `module.css` before `css`.
        name.match_indices(EXTENSION_DOT)
            .find_map(|(dot, _)| self.by_extension.get(&name[dot + 1..]))
    }
}

impl<'a> FromIterator<(&'a str, LanguageId)> for LanguageMap {
    fn from_iter<I: IntoIterator<Item = (&'a str, LanguageId)>>(pairs: I) -> Self {
        let mut map = Self::new();
        for (extension, language) in pairs {
            map.insert(extension, language);
        }
        map
    }
}
