//! The wiring: creates the adapters and hands them to the application layer as ports.
//!
//! This is the only place that knows concrete adapter types (blueprint 4.1).

use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::Duration;

use crate::convention_figures::ScanConventions;
use crate::rules_check::DriftRules;
use crate::starting_folders::AbapGitStartingFolders;
use codeskimr_application::alerts::AlertStep;
use codeskimr_application::config::{Config, Level2, Runtime};
use codeskimr_application::conventions::{CheckDataSink, ConventionStep};
use codeskimr_application::drift::DriftStep;
use codeskimr_application::error::CodedError;
use codeskimr_application::events::EventBus;
use codeskimr_application::ids::ProjectIds;
use codeskimr_application::level2::{Level2Pass, LimitSource};
use codeskimr_application::metrics::StandardMetrics;
use codeskimr_application::pipeline::{ReportStep, analyze_workers};
use codeskimr_application::pipeline::{Scanner, ScannerPorts};
use codeskimr_application::ports::{AuthError, ContentDigest, Credential, CredentialStore};
use codeskimr_application::ports::{
    FileAnalyzer, FileDiscovery, FolderBrowser, FolderLister, GitBrowser, IndexRunner, IndexerSpec,
    SnippetFingerprinter, SourceProvider,
};
use codeskimr_application::resolve::ScopedResolver;
use codeskimr_application::tools::{IndexerCheck, IndexerOverview, ToolCheckPorts, ToolChecker};
use codeskimr_codes::ErrorCode;
use codeskimr_container::{CliEngines, ContainerIndexRunner};
use codeskimr_domain::{CredentialId, LanguageId};
use codeskimr_indexer::ProcessIndexRunner;
use codeskimr_parsing::{Blake3Digest, LanguagePacks, PackTools, TreeSitterAnalyzer};
use codeskimr_scip::ScipImporter;
use codeskimr_secrets::{KeystoreCredentials, OsKeystore};
use codeskimr_source::{
    DiscoveryConfig, FolderText, GitCache, GitProbe, LanguageMap, ProbeBrowser,
    ProjectRequirements, SourceFetcher, WalkBrowser, WalkDiscovery, WalkLister,
};
use codeskimr_storage::{SqliteStore, StoreOptions};

use crate::clock::SystemClock;
use crate::consts::{
    BYTES_PER_MB, CHECK_KEY_LIST_SEPARATOR, HEADER_EXTENSION, HEADER_LANGUAGE_AUTO,
    LOG_HEADER_LANGUAGE_IGNORED, PATH_VARIABLE, PROGRAM_VERSION, REQUIREMENT_MAX_BYTES,
    SUB_PROJECT_MARKERS, is_reserved_credential,
};
use crate::locations::Locations;
use crate::project_roots::ProjectRoots;
use crate::redact::redact;
use crate::redacted_refs::RedactedRefs;
use crate::refresh::{Refresher, RefreshingSource};
use crate::scan_lock::FileScanLocks;
pub use crate::shared_keystore::{Secrets, SharedKeystore};

/// What the fetcher of Git sources sees of the secrets: everything except the installation
/// token. A project row that names `installation-token` (written by hand or by an older version)
/// must not make a clone send the token of this installation to a remote.
pub struct ForRemotes(Arc<Secrets>);

impl CredentialStore for ForRemotes {
    fn with_credential<T>(
        &self,
        id: &CredentialId,
        action: impl FnOnce(&Credential) -> Result<T, AuthError>,
    ) -> Result<T, AuthError> {
        if is_reserved_credential(id.as_str()) {
            return Err(AuthError::NotFound);
        }
        self.0.with_credential(id, action)
    }

    fn exists(&self, id: &CredentialId) -> Result<bool, AuthError> {
        if is_reserved_credential(id.as_str()) {
            return Ok(false);
        }
        self.0.exists(id)
    }

    fn store(&self, id: &CredentialId, credential: &Credential) -> Result<(), AuthError> {
        self.0.store(id, credential)
    }

    fn delete(&self, id: &CredentialId) -> Result<(), AuthError> {
        self.0.delete(id)
    }
}

/// The credential store of the operating system.
#[must_use]
pub fn os_secrets() -> Arc<Secrets> {
    Arc::new(KeystoreCredentials::new(SharedKeystore::new(OsKeystore)))
}

/// Opens (and creates, if needed) the database of the data folder.
///
/// # Errors
/// `STO` failures of the database, `APP-901` if the number of last scans is zero (the
/// configuration forbids it).
pub fn open_store(locations: &Locations, config: &Config) -> Result<Arc<SqliteStore>, CodedError> {
    // No number limits the snapshots: only the user deletes them (ADR 0272).
    let retention = NonZeroU32::MAX;
    let recent = NonZeroU32::new(config.scans.recent_count)
        .ok_or_else(|| CodedError::new(ErrorCode::UnexpectedInternalError))?;
    let options = StoreOptions {
        recent_scans: recent,
        ..StoreOptions::default()
    };
    SqliteStore::open_with(&locations.database(), retention, options).map(Arc::new)
}

/// Builds the scanner with every port wired to its adapter, over an [`Analysis`] that was built
/// already, so a caller that needs the analysis for something else too (the session reads the
/// pack load time, the MCP server searches) loads the language packs once. Git logins read from
/// `secrets`.
#[must_use]
pub fn scanner_over(
    analysis: &Analysis,
    (store, config, locations): (&Arc<SqliteStore>, &Config, &Locations),
    (events, secrets): (EventBus, &Arc<Secrets>),
    limits: Option<Arc<dyn LimitSource>>,
) -> Scanner {
    let discovery = Arc::clone(&analysis.discovery);
    let analyzer = Arc::clone(&analysis.analyzer);
    let indexers = analysis.indexers.clone();
    let second_runs = analysis.second_runs.clone();
    // One registry per scanner: the scan lock lets one scan of a project run at a time, and each
    // scan moves the sequence up to the project file when it starts, so nothing is shared.
    let ids = Arc::new(ProjectIds::default());
    let pass = Level2Pass {
        runner: index_runner(locations, &config.level2),
        importer: Arc::new(ScipImporter::new(Arc::new(FolderText))),
        consent: store.clone(),
        discovery: Arc::clone(&discovery),
        projects: store.clone(),
        store: store.clone(),
        ids: Arc::clone(&ids),
        max_file_bytes: u64::from(config.scan.max_source_mb).saturating_mul(BYTES_PER_MB),
        settings: config.level2.clone(),
        limits,
        indexers,
        second_runs,
        events: events.clone(),
    };
    let ports = ScannerPorts {
        source: Arc::new(scan_source(locations, secrets)),
        discovery,
        analyzer,
        resolver: Arc::new(resolver_of(config)),
        metrics: Arc::new(StandardMetrics),
        projects: store.clone(),
        store: store.clone(),
        clock: Arc::new(SystemClock),
        folders: Arc::new(AbapGitStartingFolders),
        groups: Some(store.clone()),
        max_workers: config.scan.max_workers,
        max_left_out_listed: config.scan.max_left_out_listed,
    };
    new_scanner(ports, (&ids, &events), analysis, (store, locations))
        .with_locks(Arc::new(FileScanLocks::new(locations)))
        .with_memory(crate::memory_limit::scan_limit(config))
        .with_level2(pass)
        .with_alerts(alert_step(store, events))
        .with_reports(ReportStep::new(store.clone(), Arc::new(SystemClock)))
}

/// The resolver of references with the limits of the settings.
fn resolver_of(config: &Config) -> ScopedResolver {
    ScopedResolver::new(usize::try_from(config.scan.max_candidates).unwrap_or(usize::MAX))
        .with_workers(analyze_workers(config.scan.max_workers))
}

/// The source of a scan: the git cache, with the credentials of the remotes and the refresh of an
/// expired token.
fn scan_source(locations: &Locations, secrets: &Arc<Secrets>) -> impl SourceProvider + 'static {
    RedactedRefs::new(RefreshingSource::new(
        SourceFetcher::new(
            GitCache::new(locations.git_cache()),
            Arc::new(ForRemotes(Arc::clone(secrets))),
        ),
        Refresher::new(Arc::clone(secrets)),
    ))
}

/// The fetcher of the commit of a base that the clone lacks (ADR 0305): the git cache with the
/// credentials of the remotes, without the refresh of a token.
pub(crate) fn base_fetcher(
    locations: &Locations,
    secrets: &Arc<Secrets>,
) -> SourceFetcher<ForRemotes> {
    SourceFetcher::new(
        GitCache::new(locations.git_cache()),
        Arc::new(ForRemotes(Arc::clone(secrets))),
    )
}

/// A scanner with the steps that write to the point of the scan in `trend_points`: the drift
/// (ADR 0219) and the convention check (issue #1457).
fn new_scanner(
    ports: ScannerPorts,
    (ids, events): (&Arc<ProjectIds>, &EventBus),
    analysis: &Analysis,
    (store, locations): (&Arc<SqliteStore>, &Locations),
) -> Scanner {
    Scanner::new(ports, ids, events.clone())
        .with_drift(drift_step(store, locations))
        .with_conventions(convention_step(analysis, store, locations))
        .with_check_data(CheckDataSink::new(
            store.clone(),
            Arc::new(FolderText),
            analysis.check_data_key.clone(),
        ))
}

/// The drift step of ADR 0219 over the store: the rules judge over its references.
fn drift_step(store: &Arc<SqliteStore>, locations: &Locations) -> DriftStep {
    DriftStep::new(
        Arc::new(DriftRules::new(
            store.clone(),
            Arc::new(Blake3Digest),
            ProjectRoots::new(locations).with_groups(store.clone()),
        )),
        store.clone(),
    )
}

/// The convention step of issue #1457: the files of a project folder are checked over the language
/// packs of `analysis`, and the counts are written to the store.
fn convention_step(
    analysis: &Analysis,
    store: &Arc<SqliteStore>,
    locations: &Locations,
) -> ConventionStep {
    ConventionStep::new(
        Arc::new(
            ScanConventions::new(
                Arc::clone(&analysis.discovery),
                Arc::clone(&analysis.analyzer),
                locations.clone(),
            )
            .with_kept(Arc::clone(store), analysis.check_data_key.clone())
            .with_groups(store.clone()),
        ),
        store.clone(),
    )
    .with_sweep(store.clone(), analysis.check_data_key.clone())
}

/// The alert step of ADR 0068 over the store; it publishes on `events`.
fn alert_step(store: &Arc<SqliteStore>, events: EventBus) -> AlertStep {
    AlertStep {
        annotations: store.clone(),
        states: store.clone(),
        digest: Arc::new(Blake3Digest),
        clock: Arc::new(SystemClock),
        events,
    }
}

/// The runner of level 2: the indexers as programs of the user, or in containers (ADR 0138), as
/// `level2.runtime` says. For the check of ADR 0033 it asks which tools exist: version queries
/// only, in the data folder (never in a project), with the allow-listed environment of the indexer.
#[must_use]
pub fn index_runner(locations: &Locations, level2: &Level2) -> Arc<dyn IndexRunner> {
    match level2.runtime {
        Runtime::Native => Arc::new(ProcessIndexRunner::new(locations.data_dir.clone(), redact)),
        Runtime::Container => container_runner(locations, level2.compile_commands.clone()),
    }
}

/// The runner that runs every indexer in a container. The engine and the release of a root
/// daemon come from the choice of the owner for each project, read at every run. The program is
/// searched on the `PATH` of the user and never inside the project of a run.
fn container_runner(locations: &Locations, database_places: Vec<String>) -> Arc<dyn IndexRunner> {
    let engines = CliEngines::new(
        std::env::var_os(PATH_VARIABLE).unwrap_or_default(),
        locations.data_dir.clone(),
        std::env::vars_os().collect(),
    );
    Arc::new(
        ContainerIndexRunner::with_provider(Arc::new(engines), locations.data_dir.clone())
            .with_database_places(database_places),
    )
}

/// Builds the check of the tools that level 2 needs, asking `runner` which tools exist.
///
/// # Errors
/// `PRS` failures if the language packs cannot be read.
pub fn tool_checker(
    store: &Arc<SqliteStore>,
    (locations, runner): (&Locations, Arc<dyn IndexRunner>),
) -> Result<Arc<ToolChecker>, CodedError> {
    let catalog = PackTools::load(&locations.languages_dir).map_err(CodedError::caused_by)?;
    Ok(Arc::new(ToolChecker::new(ToolCheckPorts {
        catalog: Arc::new(catalog),
        runner,
        requirements: Arc::new(ProjectRequirements::new(
            GitCache::new(locations.git_cache()),
            REQUIREMENT_MAX_BYTES,
        )),
        store: store.clone(),
        projects: store.clone(),
        overview: store.clone(),
        clock: Arc::new(SystemClock),
    })))
}

/// The check of all indexers of the language packs, for the settings; it needs no project.
///
/// # Errors
/// `PRS` failures if the language packs cannot be read.
pub fn indexer_check(
    locations: &Locations,
    runner: Arc<dyn IndexRunner>,
) -> Result<Arc<dyn IndexerCheck>, CodedError> {
    let catalog = PackTools::load(&locations.languages_dir).map_err(CodedError::caused_by)?;
    Ok(Arc::new(IndexerOverview::new(
        Arc::new(catalog),
        runner,
        Arc::new(SystemClock),
    )))
}

/// The two ports that read code: walking the files and analysing one of them. The scan and the
/// convention check use the same pair, so both see the same files.
#[derive(Clone)]
pub struct Analysis {
    /// Walks the folder.
    pub discovery: Arc<dyn FileDiscovery>,
    /// Parses one file; fingerprints are on.
    pub analyzer: Arc<dyn FileAnalyzer>,
    /// Fingerprints a snippet with the same parameters as the analyzer.
    pub snippets: Arc<dyn SnippetFingerprinter>,
    /// How level 2 runs the indexer of each language whose pack names one.
    pub indexers: Vec<(LanguageId, IndexerSpec)>,
    /// Further runs of those indexers for the code of other operating systems (ADR 0266).
    pub second_runs: Vec<(LanguageId, IndexerSpec)>,
    /// What the check data of a file depends on besides its content (ADR 0303): the version of the
    /// program and the settings that the analyzer reads.
    pub check_data_key: String,
}

/// The extensions of the installed language packs; the ones a pack shares with the owner of the
/// extension are candidates only (ADR 0174).
fn language_map(packs: &LanguagePacks, config: &Config) -> LanguageMap {
    let mut map: LanguageMap = packs
        .iter()
        .flat_map(|pack| {
            pack.extensions()
                .iter()
                .map(|extension| (extension.as_str(), pack.id().clone()))
        })
        .collect();
    for pack in packs.iter() {
        for extension in pack.shared_extensions() {
            map.insert_shared(extension, pack.id().clone());
        }
    }
    if config.scan.header_language != HEADER_LANGUAGE_AUTO
        && !LanguageId::new(&config.scan.header_language)
            .is_ok_and(|language| map.choose(HEADER_EXTENSION, &language))
    {
        tracing::warn!(
            event = LOG_HEADER_LANGUAGE_IGNORED,
            language = %config.scan.header_language
        );
    }
    map
}

/// What the scope page of a project needs besides the store: a listing of the folder and the
/// names of the files that the indexers need.
pub struct ScopeTools {
    /// Lists the files of a folder with their languages.
    pub lister: Arc<dyn FolderLister>,
    /// The file names (or `*` patterns) that the indexers of all packs need in a folder.
    pub project_files: Vec<String>,
}

/// Reads the language packs and builds what the scope page needs. It parses no source code.
///
/// # Errors
/// `PRS` failures if the language packs cannot be loaded.
pub fn scope_tools(config: &Config, locations: &Locations) -> Result<ScopeTools, CodedError> {
    let packs = LanguagePacks::load(&locations.languages_dir).map_err(CodedError::caused_by)?;
    let project_files = packs
        .iter()
        .filter_map(|summary| summary.indexer())
        .flat_map(|spec| spec.project_files.iter().cloned())
        .collect();
    let lister = WalkLister::new(discovery_config(config), language_map(&packs, config));
    Ok(ScopeTools {
        lister: Arc::new(lister),
        project_files,
    })
}

/// Reads the language packs and builds the browse of a folder for the choice of sub projects
/// (ADR 0256). It parses no source code.
///
/// # Errors
/// `PRS` failures if the language packs cannot be loaded.
pub fn folder_browser(
    config: &Config,
    locations: &Locations,
) -> Result<Arc<dyn FolderBrowser>, CodedError> {
    Ok(Arc::new(walk_browser(config, locations)?))
}

/// The browse of the tree of a Git source through a probe clone (ADR 0256). Probe clones that an
/// earlier run left behind are removed here.
///
/// # Errors
/// `PRS` failures if the language packs cannot be loaded.
pub fn git_browser(
    config: &Config,
    locations: &Locations,
    secrets: &Arc<Secrets>,
) -> Result<Arc<dyn GitBrowser>, CodedError> {
    let probe = GitProbe::new(&locations.git_cache(), walk_browser(config, locations)?);
    probe.clean_up();
    Ok(Arc::new(ProbeBrowser::new(
        probe,
        Arc::new(ForRemotes(Arc::clone(secrets))),
    )))
}

fn walk_browser(config: &Config, locations: &Locations) -> Result<WalkBrowser, CodedError> {
    let packs = LanguagePacks::load(&locations.languages_dir).map_err(CodedError::caused_by)?;
    let markers = SUB_PROJECT_MARKERS.iter().map(|name| (*name).to_owned());
    Ok(WalkBrowser::new(
        discovery_config(config),
        language_map(&packs, config),
        markers.collect(),
    ))
}

/// The settings of a walk through a project folder.
fn discovery_config(config: &Config) -> DiscoveryConfig {
    DiscoveryConfig {
        excluded_folders: config.scan.excluded_folders.clone(),
        max_total_bytes: u64::from(config.scan.max_source_mb).saturating_mul(BYTES_PER_MB),
    }
}

/// Builds the discovery and the analyzer from the installed language packs.
///
/// # Errors
/// `PRS` failures if the language packs cannot be loaded.
pub fn build_analysis(config: &Config, locations: &Locations) -> Result<Analysis, CodedError> {
    let packs = LanguagePacks::load(&locations.languages_dir).map_err(CodedError::caused_by)?;
    let languages = language_map(&packs, config);
    let indexers = packs
        .iter()
        .filter_map(|summary| Some((summary.id().clone(), summary.indexer()?.clone())))
        .collect();
    let second_runs = packs
        .iter()
        .flat_map(|summary| {
            summary
                .second_runs()
                .iter()
                .map(|spec| (summary.id().clone(), spec.clone()))
        })
        .collect();
    let timeout = Duration::from_millis(u64::from(config.scan.parse_timeout_ms));
    let analyzer = TreeSitterAnalyzer::new(packs, timeout)
        .with_fingerprints(&config.similarity)
        .map_err(CodedError::caused_by)?
        .with_signature_limit(config.scan.max_signature_chars)
        .with_extends_depth(config.scan.max_tsconfig_depth)
        .with_exempt_calls(&config.conventions.exempt_calls)
        .with_allowed_literals(
            &config.conventions.allowed_numbers,
            &config.conventions.allowed_strings,
        )
        .with_excluded_folders(&config.scan.excluded_folders);
    let discovery = WalkDiscovery::new(discovery_config(config), languages);
    let analyzer = Arc::new(analyzer);
    Ok(Analysis {
        discovery: Arc::new(discovery),
        snippets: analyzer.clone(),
        analyzer,
        indexers,
        second_runs,
        check_data_key: check_data_key(config)?,
    })
}

/// The key of the check data of the files (ADR 0303): a digest of the program version and of the
/// settings of the analyzer that the data depends on (the similarity parameters, the exempt calls
/// and the allowed literals).
fn check_data_key(config: &Config) -> Result<String, CodedError> {
    let similarity = &config.similarity;
    let numbers = [
        similarity.ngram_size,
        similarity.window_size,
        similarity.min_tokens,
    ]
    .map(|number| number.to_string());
    let lists = [
        config
            .conventions
            .exempt_calls
            .join(CHECK_KEY_LIST_SEPARATOR),
        config
            .conventions
            .allowed_numbers
            .join(CHECK_KEY_LIST_SEPARATOR),
        config
            .conventions
            .allowed_strings
            .join(CHECK_KEY_LIST_SEPARATOR),
    ];
    let parts: Vec<&str> = std::iter::once(PROGRAM_VERSION)
        .chain(numbers.iter().map(String::as_str))
        .chain(lists.iter().map(String::as_str))
        .collect();
    Ok(Blake3Digest.digest(&parts)?.as_str().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory_keystore::secrets;

    fn credential() -> Credential {
        codeskimr_secrets::credential("user", "secret").unwrap()
    }

    #[test]
    fn the_check_data_key_follows_each_setting_the_analysis_reads() {
        use crate::config_files;
        use crate::locations::Locations;
        use codeskimr_cli::GlobalOptions;
        let dir = tempfile::tempdir().unwrap();
        let locations = Locations {
            data_dir: dir.path().to_path_buf(),
            languages_dir: std::path::PathBuf::new(),
            user_config: None,
            bases: Vec::new(),
            program_dir: None,
        };
        let base = config_files::load(&locations, &GlobalOptions::default(), None).unwrap();
        let key = check_data_key(&base).unwrap();
        assert_eq!(key, check_data_key(&base.clone()).unwrap());
        let mut changed = vec![base.clone(), base.clone(), base.clone(), base.clone()];
        changed[0].similarity.ngram_size += 1;
        changed[1].conventions.exempt_calls.push("extra".to_owned());
        changed[2].conventions.allowed_numbers.push("97".to_owned());
        changed[3]
            .conventions
            .allowed_strings
            .push("extra".to_owned());
        for config in &changed {
            assert_ne!(key, check_data_key(config).unwrap());
        }
    }

    #[test]
    fn the_fetcher_never_gets_the_installation_token() {
        use crate::consts::TOKEN_CREDENTIAL_ID;
        let secrets = secrets();
        let token = CredentialId::new(TOKEN_CREDENTIAL_ID).unwrap();
        let work = CredentialId::new("work").unwrap();
        secrets.store(&token, &credential()).unwrap();
        secrets.store(&work, &credential()).unwrap();
        let remotes = ForRemotes(Arc::clone(&secrets));
        // The token exists, the fetcher still cannot see it; any other credential is lent.
        assert!(secrets.with_credential(&token, |_| Ok(())).is_ok());
        assert!(matches!(
            remotes.with_credential(&token, |_| Ok(())),
            Err(AuthError::NotFound)
        ));
        assert!(remotes.with_credential(&work, |_| Ok(())).is_ok());
        // The same for the question whether it exists.
        assert!(secrets.exists(&token).unwrap());
        assert!(!remotes.exists(&token).unwrap());
        assert!(remotes.exists(&work).unwrap());
    }

    #[test]
    fn the_fetcher_never_gets_a_refresh_entry() {
        let secrets = secrets();
        let remotes = ForRemotes(Arc::clone(&secrets));
        for name in ["work.refresh", "Work.Refresh ", " work.REFRESH"] {
            let id = CredentialId::new(name).unwrap();
            secrets.store(&id, &credential()).unwrap();
            assert!(secrets.with_credential(&id, |_| Ok(())).is_ok(), "{name:?}");
            let lent = remotes.with_credential(&id, |_| Ok(()));
            assert!(matches!(lent, Err(AuthError::NotFound)), "{name:?}");
        }
    }
}
