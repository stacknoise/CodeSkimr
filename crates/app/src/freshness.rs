//! Whether the files of a project folder changed since its newest scan (ADR 0099, ADR 0232): the
//! one check behind `stale` of the query commands and of every answer of the MCP tools.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use codeskimr_application::cancel::CancelToken;
use codeskimr_application::ports::{
    DiscoveredFile, FileDiscovery, Freshness, PreviousState, ProjectFreshness, ProjectRepository,
    SkippedFile,
};
use codeskimr_domain::{ContentHash, LanguageId, ProjectId, ProjectSource, RelativePath};
use codeskimr_storage::SqliteStore;

use crate::consts::FRESHNESS_REUSE_SECONDS;

/// How long a reading of a folder may be handed out again.
const FRESHNESS_REUSE: Duration = Duration::from_secs(FRESHNESS_REUSE_SECONDS);

/// The paths that differ from the snapshot: files that changed or are new, and files of the
/// snapshot that the folder no longer has. A file the scan left out for good is not among the
/// files of the snapshot, so the adapter takes it for new; it is unchanged if its hash and
/// language are as the scan stored them (ADR 0214).
pub(crate) fn changed_paths(found: &[DiscoveredFile], state: &PreviousState) -> Vec<String> {
    let left_out: HashMap<&RelativePath, (&ContentHash, &LanguageId)> = state
        .skipped
        .iter()
        .map(|file: &SkippedFile| (&file.path, (&file.content_hash, &file.language)))
        .collect();
    let present: HashSet<&RelativePath> = found.iter().map(|file| &file.path).collect();
    let mut paths: Vec<String> = found
        .iter()
        .filter(|file| match left_out.get(&file.path) {
            Some(stored) => *stored != (&file.content_hash, &file.language),
            None => file.changed,
        })
        .map(|file| file.path.as_str().to_owned())
        .collect();
    let gone = state
        .files
        .iter()
        .map(|file| &file.path)
        .chain(left_out.keys().copied())
        .filter(|path| !present.contains(*path))
        .map(|path| path.as_str().to_owned());
    paths.extend(gone);
    paths.sort();
    paths.dedup();
    paths
}

/// Compares the folder of `id` with its newest snapshot. Only a folder can be looked at; a Git
/// source is a copy that only a scan updates. The files are hashed as a scan hashes them, but not
/// parsed, and only the files of the scope of the project count (ADR 0102). Every path that
/// differs is returned, sorted; `None` if that cannot be told.
pub(crate) fn changed_in_folder(
    store: &SqliteStore,
    discovery: &dyn FileDiscovery,
    id: ProjectId,
) -> Option<Vec<String>> {
    let ProjectSource::Folder(root) = store.project(id).ok()?.source else {
        return None;
    };
    let state = store.latest_head(id).ok()?;
    let scope = store.scope(id).ok()?;
    let found = discovery
        .discover_scoped(&root, &state.files, &scope, &CancelToken::new())
        .ok()?;
    Some(changed_paths(&found, &state))
}

/// The paths that differ from the snapshot; `None` if that could not be told.
type Changed = Option<Vec<String>>;

/// What one reading of a folder found, and when.
struct Reading {
    at: Instant,
    changed: Changed,
}

/// The freshness of the folders of the registered projects, for the MCP tools.
pub struct FolderFreshness {
    store: Arc<SqliteStore>,
    discovery: Arc<dyn FileDiscovery>,
    last: Mutex<HashMap<ProjectId, Reading>>,
    /// One gate per project: whoever reads the folder keeps it, the others wait and take the
    /// reading that was made meanwhile.
    gates: Mutex<HashMap<ProjectId, Arc<Mutex<()>>>>,
}

impl FolderFreshness {
    /// Reads the folders through `discovery` and the snapshots from `store`.
    #[must_use]
    pub fn new(store: Arc<SqliteStore>, discovery: Arc<dyn FileDiscovery>) -> Self {
        Self {
            store,
            discovery,
            last: Mutex::new(HashMap::new()),
            gates: Mutex::new(HashMap::new()),
        }
    }

    /// Like [`Self::new`], shared as the port of the tools.
    #[must_use]
    pub fn shared(
        store: &Arc<SqliteStore>,
        discovery: &Arc<dyn FileDiscovery>,
    ) -> Arc<dyn ProjectFreshness> {
        Arc::new(Self::new(Arc::clone(store), Arc::clone(discovery)))
    }

    /// The reading of the project that `accept` takes, if there is one.
    fn remembered(&self, project: ProjectId, accept: &dyn Fn(&Reading) -> bool) -> Option<Changed> {
        let last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        last.get(&project)
            .filter(|reading| accept(reading))
            .map(|reading| reading.changed.clone())
    }

    /// The gate of the project.
    fn gate(&self, project: ProjectId) -> Arc<Mutex<()>> {
        let mut gates = self.gates.lock().unwrap_or_else(PoisonError::into_inner);
        Arc::clone(gates.entry(project).or_default())
    }

    /// Reads the folder and keeps the reading.
    fn read(&self, project: ProjectId) -> Changed {
        let changed = changed_in_folder(&self.store, self.discovery.as_ref(), project);
        let mut last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        last.insert(
            project,
            Reading {
                at: Instant::now(),
                changed: changed.clone(),
            },
        );
        changed
    }
}

impl ProjectFreshness for FolderFreshness {
    fn freshness(&self, project: ProjectId, listed: usize, reuse: bool) -> Freshness {
        let arrived = Instant::now();
        // A caller who reuses takes a reading of the last moments; one who does not takes any
        // reading that was made after the call arrived, which a read that began meanwhile gives.
        let accept = move |reading: &Reading| {
            if reuse {
                reading.at.elapsed() < FRESHNESS_REUSE
            } else {
                reading.at >= arrived
            }
        };
        let changed = self.remembered(project, &accept).unwrap_or_else(|| {
            let gate = self.gate(project);
            let _reading = gate.lock().unwrap_or_else(PoisonError::into_inner);
            // Another call may have read the folder while this one waited for the gate.
            self.remembered(project, &accept)
                .unwrap_or_else(|| self.read(project))
        });
        changed.map_or_else(Freshness::unknown, |paths| Freshness {
            stale: Some(!paths.is_empty()),
            changed_more: u64::try_from(paths.len().saturating_sub(listed)).unwrap_or(u64::MAX),
            changed: paths.into_iter().take(listed).collect(),
        })
    }
}
