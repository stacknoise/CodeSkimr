//! How the packs write default values in signatures (ADR 0262).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use codeskimr_application::ports::{SignatureLanguages, SignatureRules};

use crate::manifest::{ColonRule, PackManifest};
use crate::packs::pack_dirs;

/// Reads `[signature]` and `[arguments].defaults` of every `language.toml` below one folder, once.
/// A folder that cannot be read gives the default rules and is tried again at the next call.
pub struct PackSignatureLanguages {
    root: PathBuf,
    found: OnceLock<HashMap<String, SignatureRules>>,
}

impl PackSignatureLanguages {
    /// The signature rules of the packs below `root`.
    #[must_use]
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            found: OnceLock::new(),
        }
    }
}

impl PackSignatureLanguages {
    /// The same, ready to share as the port.
    #[must_use]
    pub fn shared(root: &Path) -> Arc<dyn SignatureLanguages> {
        Arc::new(Self::new(root))
    }
}

/// The rules of one pack: its `[signature]` table and the start marks of `[arguments].defaults`
/// (trimmed); a pack without `[arguments]` keeps the default start mark.
fn rules_of(manifest: &PackManifest) -> SignatureRules {
    let mut rules = SignatureRules::default();
    if let Some(table) = &manifest.signature {
        rules.colon_value = table.colon == ColonRule::Value;
        rules.stop_marks.clone_from(&table.stop_marks);
    }
    if let Some(arguments) = &manifest.arguments {
        let marks: Vec<String> = arguments
            .defaults
            .iter()
            .map(|mark| mark.trim().to_owned())
            .filter(|mark| !mark.is_empty())
            .collect();
        if !marks.is_empty() {
            rules.start_marks = marks;
        }
    }
    rules
}

/// The rules of every readable pack below `root`, by language id.
fn read_all(root: &Path) -> Result<HashMap<String, SignatureRules>, crate::ParsingError> {
    Ok(pack_dirs(root)?
        .iter()
        .filter_map(|dir| PackManifest::read(dir).ok())
        .map(|manifest| (manifest.id.clone(), rules_of(&manifest)))
        .collect())
}

impl SignatureLanguages for PackSignatureLanguages {
    fn rules(&self, language: &str) -> SignatureRules {
        if let Some(found) = self.found.get() {
            return found.get(language).cloned().unwrap_or_default();
        }
        match read_all(&self.root) {
            Ok(all) => self
                .found
                .get_or_init(|| all)
                .get(language)
                .cloned()
                .unwrap_or_default(),
            Err(_) => SignatureRules::default(),
        }
    }
}
