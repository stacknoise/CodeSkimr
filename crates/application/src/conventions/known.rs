//! What the check takes from the store instead of analysing a file (ADR 0303): the check data of
//! the files whose content is the one the newest snapshot holds, and the fingerprints that
//! snapshot stored for their functions.

use std::collections::HashMap;
use std::sync::Arc;

use codeskimr_domain::{ContentHash, Fingerprints, ProjectId, RelativePath, Span, SymbolId};

use super::data_store::{CheckDataStore, HashedFile};
use super::file_data::FileCheckData;
use super::length::Callable;
use crate::error::CodedError;
use crate::ports::{DiscoveredFile, ProjectRepository, SimilarityIndex, SymbolFingerprints};

/// The functions of one file as the rules see them, taken from the store.
pub(super) struct KnownFile {
    pub callables: Vec<Callable>,
    pub prints: Vec<SymbolFingerprints>,
}

/// The files of a check that need no analysis.
#[derive(Default)]
pub struct KnownFiles {
    data: HashMap<RelativePath, FileCheckData>,
    prints: HashMap<(RelativePath, Span), (SymbolId, Fingerprints)>,
}

impl KnownFiles {
    /// The functions of `file` from the store; `None` if the file has to be analysed.
    pub(super) fn of(&self, file: &DiscoveredFile) -> Option<KnownFile> {
        let data = self.data.get(&file.path)?;
        let mut callables = Vec::with_capacity(data.callables.len());
        let mut prints = Vec::new();
        for callable in &data.callables {
            let found = self.prints.get(&(file.path.clone(), callable.span));
            let id = found.map_or(SymbolId::new(0), |(symbol, _)| *symbol);
            if let Some((symbol, fingerprints)) = found {
                prints.push(SymbolFingerprints {
                    symbol: *symbol,
                    fingerprints: fingerprints.clone(),
                });
            }
            callables.push(callable.to_callable(&file.path, id));
        }
        Some(KnownFile { callables, prints })
    }
}

/// Finds out which of the discovered files need no analysis.
pub trait KnownSource: Send + Sync {
    /// The files among `files` whose functions the store holds.
    ///
    /// # Errors
    /// A coded failure of the store.
    fn known(&self, files: &[&DiscoveredFile]) -> Result<KnownFiles, CodedError>;
}

/// The store of a project as the source of known files.
pub struct StoredKnownFiles {
    project: ProjectId,
    key: String,
    projects: Arc<dyn ProjectRepository>,
    data: Arc<dyn CheckDataStore>,
    index: Arc<dyn SimilarityIndex>,
}

impl StoredKnownFiles {
    /// Reads rows of `key` and the fingerprints of the newest snapshot of `project`.
    #[must_use]
    pub fn new(
        (projects, data, index): (
            Arc<dyn ProjectRepository>,
            Arc<dyn CheckDataStore>,
            Arc<dyn SimilarityIndex>,
        ),
        project: ProjectId,
        key: String,
    ) -> Self {
        Self {
            project,
            key,
            projects,
            data,
            index,
        }
    }
}

impl KnownSource for StoredKnownFiles {
    fn known(&self, files: &[&DiscoveredFile]) -> Result<KnownFiles, CodedError> {
        let stored = self.projects.latest_files(self.project)?;
        let Some(snapshot) = stored.first().map(|file| file.snapshot) else {
            return Ok(KnownFiles::default());
        };
        let held: HashMap<&RelativePath, &ContentHash> = stored
            .iter()
            .map(|file| (&file.path, &file.content_hash))
            .collect();
        // Only a file that is the same as in the snapshot can take its fingerprints from it.
        let same: Vec<HashedFile> = files
            .iter()
            .filter(|file| held.get(&file.path) == Some(&&file.content_hash))
            .map(|file| (file.path.clone(), file.content_hash.clone()))
            .collect();
        let data = self.data.load_check_data(self.project, &self.key, &same)?;
        let Some(placed) = self.index.snapshot_fingerprints(snapshot)? else {
            return Ok(KnownFiles::default());
        };
        let prints = placed
            .into_iter()
            .filter(|found| data.contains_key(&found.path))
            .map(|found| ((found.path, found.span), (found.symbol, found.fingerprints)))
            .collect();
        Ok(KnownFiles { data, prints })
    }
}
