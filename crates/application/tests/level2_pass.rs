//! The second pass of a scan: who runs, what is replaced, and what stays level 1 (ADR 0033).

#[cfg(test)]
mod common;

#[cfg(test)]
mod cases {
    use super::common::InMemoryConsent;
    use std::sync::{Arc, Mutex, PoisonError, RwLock};

    use codeskimr_application::cancel::CancelToken;
    use codeskimr_application::config::{Config, ConfigLayer, LayerSource};
    use codeskimr_application::error::CodedError;
    use codeskimr_application::ids::ProjectIds;
    use codeskimr_application::level2::{
        LanguageReport, Level2Outcome, Level2Pass, Level2Result, Skipped, confirm,
    };
    use codeskimr_application::ports::{
        ConsentRecord, DiscoveredFile, FileDiscovery, ImportRequest, Imported, IndexArtifact,
        IndexJob, IndexRunner, IndexerSpec, IndexerStatus, Level2Replacement, PendingReference,
        PreviousIndex, ProjectRepository, ReferenceImporter, SnapshotData, SnapshotStore,
        StoredNames, ToolSpec, ToolVersion,
    };
    use codeskimr_codes::ErrorCode;
    use codeskimr_domain::{
        ContentHash, FileId, FolderPath, LanguageId, Loc, Permission, PermissionSet, Position,
        Principal, Project, ProjectId, ProjectName, ProjectSource, QualifiedName, Reference,
        ReferenceId, ReferenceKind, RelativePath, ScanMode, Snapshot, SnapshotId, SnapshotStats,
        SourceFile, Span, SymbolId, Timestamp,
    };

    const PROJECT: ProjectId = ProjectId::new(7);
    const SNAPSHOT: SnapshotId = SnapshotId::new(5);

    fn language(name: &str) -> LanguageId {
        LanguageId::new(name).unwrap()
    }

    fn file(id: u64, path: &str, lang: &str) -> SourceFile {
        SourceFile {
            id: FileId::new(id),
            snapshot: SNAPSHOT,
            path: RelativePath::new(path).unwrap(),
            language: language(lang),
            content_hash: ContentHash::new("h").unwrap(),
            loc: Loc(3),
            syntax_problems: Vec::new(),
            legacy_text: false,
        }
    }

    fn snapshot() -> Snapshot {
        Snapshot {
            id: SNAPSHOT,
            project: PROJECT,
            commit: None,
            created: Timestamp(1),
            mode: ScanMode::Full,
            stats: SnapshotStats {
                files: 2,
                symbols: 2,
                references: 1,
            },
        }
    }

    fn spec(name: &str) -> IndexerSpec {
        IndexerSpec {
            name: name.to_owned(),
            indexer: ToolSpec {
                program: name.to_owned(),
                version_args: Vec::new(),
                min_version: ToolVersion::parse("1.0").unwrap(),
                tested_version: None,
                npm_package: String::new(),
            },
            ..IndexerSpec::default()
        }
    }

    /// The repository, the disk and the store in one.
    struct World {
        files: Vec<SourceFile>,
        changed: Vec<&'static str>,
        replaced: Mutex<Vec<Level2Replacement>>,
        extended: Mutex<Vec<Level2Replacement>>,
        /// The paths the pass asked to read again, one list per question.
        asked: Mutex<Vec<Vec<String>>>,
        files_fail: bool,
        /// The names of imports the store holds, and the failure it reports instead.
        import_names: Vec<PendingReference>,
        names_fail: Option<ErrorCode>,
    }

    impl ProjectRepository for World {
        fn project(&self, _: ProjectId) -> Result<Project, CodedError> {
            Ok(Project {
                id: PROJECT,
                name: ProjectName::new("demo").unwrap(),
                source: ProjectSource::Folder(FolderPath::new("/work").unwrap()),
                layers: Vec::new(),
            })
        }

        fn latest_files(&self, _: ProjectId) -> Result<Vec<SourceFile>, CodedError> {
            if self.files_fail {
                return Err(CodedError::new(ErrorCode::ProjectNotFound));
            }
            Ok(self.files.clone())
        }

        fn latest_index(&self, _: ProjectId) -> Result<PreviousIndex, CodedError> {
            Ok(PreviousIndex::default())
        }

        fn stored_names(
            &self,
            _: SnapshotId,
            _: StoredNames<'_>,
        ) -> Result<Vec<PendingReference>, CodedError> {
            self.names_fail.map_or_else(
                || Ok(self.import_names.clone()),
                |code| Err(CodedError::new(code)),
            )
        }
    }

    impl FileDiscovery for World {
        fn discover(
            &self,
            _: &FolderPath,
            previous: &[SourceFile],
            _: &CancelToken,
        ) -> Result<Vec<DiscoveredFile>, CodedError> {
            Ok(previous
                .iter()
                .map(|file| DiscoveredFile {
                    path: file.path.clone(),
                    language: file.language.clone(),
                    content_hash: file.content_hash.clone(),
                    changed: self.changed.contains(&file.path.as_str()),
                })
                .collect())
        }

        fn unchanged_files(
            &self,
            _: &FolderPath,
            files: &[SourceFile],
            _: &CancelToken,
        ) -> Result<Vec<RelativePath>, CodedError> {
            self.asked
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(files.iter().map(|file| file.path.to_string()).collect());
            Ok(files
                .iter()
                .filter(|file| !self.changed.contains(&file.path.as_str()))
                .map(|file| file.path.clone())
                .collect())
        }
    }

    impl SnapshotStore for World {
        fn persist(&self, _: SnapshotData) -> Result<Snapshot, CodedError> {
            Err(CodedError::new(ErrorCode::UnexpectedInternalError))
        }

        fn next_free_ids(&self, _project: ProjectId) -> Result<(u64, u64), CodedError> {
            Ok((1000, 0))
        }

        fn confirm(
            &self,
            _: &codeskimr_application::ports::Confirmation,
        ) -> Result<Option<codeskimr_application::ports::Confirmed>, CodedError> {
            Ok(None)
        }

        fn extend_level2(&self, replacement: Level2Replacement) -> Result<Snapshot, CodedError> {
            self.extended
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(replacement);
            Ok(snapshot())
        }

        fn replace_level2(&self, replacement: Level2Replacement) -> Result<Snapshot, CodedError> {
            self.replaced
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(replacement);
            Ok(Snapshot {
                stats: SnapshotStats {
                    references: 99,
                    ..snapshot().stats
                },
                ..snapshot()
            })
        }
    }

    /// An indexer that writes nothing and counts its runs; `fails` is what `run` reports.
    struct Runner {
        runs: Mutex<u32>,
        /// The memory limit of each run, in bytes.
        memory: Mutex<Vec<u64>>,
        status: IndexerStatus,
        fails: Option<ErrorCode>,
        has_project_file: bool,
        /// The workspaces the runner names; empty: the project root alone, if it has the file.
        workspaces: Vec<&'static str>,
        /// The consent store whose confirmation the user withdraws while the first run is on.
        withdraw: Option<Arc<InMemoryConsent>>,
    }

    impl IndexRunner for Runner {
        fn check(&self, _: &IndexerSpec) -> IndexerStatus {
            self.status.clone()
        }

        fn has_project_file(&self, _: &IndexerSpec, _: &std::path::Path) -> bool {
            self.has_project_file
        }

        fn workspaces(
            &self,
            _: &IndexerSpec,
            _: &std::path::Path,
            _: &[&RelativePath],
        ) -> Vec<Option<RelativePath>> {
            if !self.workspaces.is_empty() {
                return self
                    .workspaces
                    .iter()
                    .map(|folder| RelativePath::new(*folder).ok())
                    .collect();
            }
            if self.has_project_file {
                vec![None]
            } else {
                Vec::new()
            }
        }

        fn run(&self, job: &IndexJob<'_>, _: &CancelToken) -> Result<IndexArtifact, CodedError> {
            job.permit.recheck()?;
            if let Some(store) = &self.withdraw {
                store.set(ConsentRecord {
                    enabled: true,
                    confirmed: false,
                });
            }
            self.memory
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(job.limits.max_memory_bytes);
            *self.runs.lock().unwrap_or_else(PoisonError::into_inner) += 1;
            self.fails.map_or_else(
                || Ok(IndexArtifact::new("index.scip".into(), Box::new(()))),
                |code| Err(CodedError::new(code)),
            )
        }
    }

    /// An importer that remembers which files it was given and covers all of them.
    struct Importer {
        seen: Mutex<Vec<Vec<String>>>,
        /// The import sites of the requests.
        sites: Mutex<Vec<(FileId, Span)>>,
        fails: Option<ErrorCode>,
        /// The folder of each request, in order.
        places: Mutex<Vec<Option<String>>>,
        /// The cancel token and the number of the import after which it fires.
        cancels: Option<(CancelToken, usize)>,
        /// The ids (of the importer's own numbering) of the symbols the import creates, each the
        /// child of the one before, and a use of the last.
        creates: Vec<u64>,
    }

    /// The symbol an import creates, numbered by the importer from 500.
    fn created(id: u64, file: FileId, parent: Option<u64>) -> codeskimr_domain::Symbol {
        codeskimr_domain::Symbol {
            is_test: false,
            is_entry: false,
            min_arguments: None,
            max_arguments: None,
            form: codeskimr_domain::CallForm::Member,
            return_type: None,
            type_parameters: None,
            id: SymbolId::new(id),
            file,
            kind: codeskimr_domain::SymbolKind::Enum,
            name: codeskimr_domain::SymbolName::new("Gen").unwrap(),
            qualified_name: codeskimr_domain::QualifiedName::new("app::Gen").unwrap(),
            parent: parent.map(SymbolId::new),
            visibility: None,
            is_static: false,
            span: codeskimr_domain::Span::new(
                codeskimr_domain::Position { line: 1, column: 0 },
                codeskimr_domain::Position { line: 2, column: 0 },
            )
            .unwrap(),
            signature: None,
            doc: None,
            origin: codeskimr_domain::SymbolOrigin::Index,
        }
    }

    impl Importer {
        /// Remembers the files and the import sites of a request.
        fn remember(&self, request: &ImportRequest<'_>) {
            self.places
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(request.workspace.map(|folder| folder.as_str().to_owned()));
            let paths = request
                .files
                .iter()
                .map(|f| f.path.as_str().to_owned())
                .collect();
            self.seen
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(paths);
            self.sites
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .extend_from_slice(request.import_sites);
        }
    }

    impl ReferenceImporter for Importer {
        fn import(&self, request: &ImportRequest<'_>) -> Result<Imported, CodedError> {
            self.remember(request);
            let imports = self.seen.lock().unwrap().len();
            if let Some((token, _)) = self.cancels.as_ref().filter(|(_, n)| imports >= *n) {
                token.cancel();
            }
            if let Some(code) = self.fails {
                return Err(CodedError::new(code));
            }
            let first = request.files.first().map(|file| file.id);
            let symbols = first.map_or_else(Vec::new, |file| {
                let parents = std::iter::once(1).chain(self.creates.iter().copied());
                let pairs = self.creates.iter().copied().zip(parents);
                pairs
                    .map(|(id, parent)| created(id, file, Some(parent)))
                    .collect()
            });
            let target = self.creates.last().copied().unwrap_or(2);
            Ok(Imported {
                files: request.files.iter().map(|file| file.id).collect(),
                symbols,
                references: first.map_or_else(Vec::new, |file| {
                    vec![Reference {
                        to: SymbolId::new(target),
                        ..level_two(file)
                    }]
                }),
                disowned: Vec::new(),
                mapped: 4,
                dropped: 3,
                outside_scan: 2,
            })
        }
    }

    fn level_two(file: FileId) -> Reference {
        Reference {
            id: ReferenceId::new(0),
            from: SymbolId::new(1),
            to: SymbolId::new(2),
            file,
            span: codeskimr_domain::Span::new(
                codeskimr_domain::Position { line: 1, column: 1 },
                codeskimr_domain::Position { line: 1, column: 2 },
            )
            .unwrap(),
            kind: ReferenceKind::Call,
            confidence: codeskimr_domain::Confidence::Certain,
            verified: true,
        }
    }

    /// Whether the folder holds the file the indexer needs.
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum ProjectFile {
        Present,
        Missing,
    }

    /// Everything a case may change.
    struct Setup {
        files: Vec<SourceFile>,
        changed: Vec<&'static str>,
        indexers: Vec<(&'static str, &'static str)>,
        /// Further runs of an indexer for the code of other systems (ADR 0266).
        second: Vec<(&'static str, &'static str)>,
        /// Runs for the files that no other run covered (ADR 0298).
        rest: Vec<(&'static str, &'static str)>,
        /// The user withdraws the confirmation while the first run is on.
        withdraw_in_first_run: bool,
        status: IndexerStatus,
        run_fails: Option<ErrorCode>,
        project_file: ProjectFile,
        import_fails: Option<ErrorCode>,
        /// The number of the import that cancels the scan.
        cancel_in_import: Option<usize>,
        files_fail: bool,
        confirmed: bool,
        creates: Vec<u64>,
        import_names: Vec<PendingReference>,
        names_fail: Option<ErrorCode>,
        workspaces: Vec<&'static str>,
    }

    impl Default for Setup {
        fn default() -> Self {
            Self {
                files: vec![file(1, "a.cs", "csharp")],
                changed: Vec::new(),
                indexers: vec![("csharp", "scip-dotnet")],
                second: Vec::new(),
                rest: Vec::new(),
                withdraw_in_first_run: false,
                status: IndexerStatus::ready(),
                run_fails: None,
                project_file: ProjectFile::Present,
                import_fails: None,
                cancel_in_import: None,
                files_fail: false,
                confirmed: true,
                creates: Vec::new(),
                import_names: Vec::new(),
                names_fail: None,
                workspaces: Vec::new(),
            }
        }
    }

    struct Outcome {
        result: Level2Result,
        runs: u32,
        imports: Vec<Vec<String>>,
        replaced: Vec<Level2Replacement>,
        extended: Vec<Level2Replacement>,
        asked: Vec<Vec<String>>,
        sites: Vec<(FileId, Span)>,
    }

    /// The ports of a case, kept to read what the pass did to them.
    struct Fakes {
        world: Arc<World>,
        runner: Arc<Runner>,
        importer: Arc<Importer>,
    }

    fn consent(confirmed: bool) -> Arc<InMemoryConsent> {
        let consent = Arc::new(InMemoryConsent::default());
        if confirmed {
            confirm(&Principal::local_owner(), consent.as_ref(), PROJECT).unwrap();
        }
        consent
    }

    fn fakes_for(
        setup: &mut Setup,
        cancel: &CancelToken,
        withdraw: Option<Arc<InMemoryConsent>>,
    ) -> Fakes {
        Fakes {
            world: Arc::new(World {
                files: std::mem::take(&mut setup.files),
                changed: std::mem::take(&mut setup.changed),
                replaced: Mutex::default(),
                extended: Mutex::default(),
                asked: Mutex::default(),
                files_fail: setup.files_fail,
                import_names: std::mem::take(&mut setup.import_names),
                names_fail: setup.names_fail,
            }),
            runner: Arc::new(Runner {
                runs: Mutex::default(),
                memory: Mutex::default(),
                status: setup.status.clone(),
                fails: setup.run_fails,
                has_project_file: setup.project_file == ProjectFile::Present,
                workspaces: setup.workspaces.clone(),
                withdraw,
            }),
            importer: Arc::new(Importer {
                seen: Mutex::default(),
                sites: Mutex::default(),
                places: Mutex::default(),
                fails: setup.import_fails,
                cancels: setup
                    .cancel_in_import
                    .map(|number| (cancel.clone(), number)),
                creates: setup.creates.clone(),
            }),
        }
    }

    /// The settings of an owner who switched level 2 on in the user configuration (ADR 0076).
    fn switched_on() -> codeskimr_application::config::Level2 {
        let layer = ConfigLayer::parse(LayerSource::User, "[level2]\nenabled = true\n").unwrap();
        Config::resolve(&[layer]).unwrap().level2
    }

    fn pass_for(mut setup: Setup, cancel: &CancelToken) -> (Level2Pass, Fakes) {
        let consent = consent(setup.confirmed);
        let withdraw = setup.withdraw_in_first_run.then(|| consent.clone());
        let fakes = fakes_for(&mut setup, cancel, withdraw);
        let (world, runner, importer) = (&fakes.world, &fakes.runner, &fakes.importer);
        let indexers = setup
            .indexers
            .iter()
            .map(|(lang, name)| (language(lang), spec(name)))
            .collect();
        let pass = Level2Pass {
            runner: runner.clone(),
            importer: importer.clone(),
            consent,
            discovery: world.clone(),
            projects: world.clone(),
            store: world.clone(),
            ids: Arc::new(ProjectIds::default()),
            max_file_bytes: 1 << 20,
            settings: switched_on(),
            limits: None,
            indexers,
            second_runs: setup
                .second
                .iter()
                .map(|(lang, name)| (language(lang), spec(name)))
                .chain(setup.rest.iter().map(|(lang, name)| {
                    let rest = IndexerSpec {
                        rest_run: true,
                        ..spec(name)
                    };
                    (language(lang), rest)
                }))
                .collect(),
            events: codeskimr_application::events::EventBus::new(),
        };
        (pass, fakes)
    }

    /// Every run holds it shared; the test that reads the log holds it alone. A log event that a
    /// parallel test fires without a subscriber would otherwise be cached as "nobody listens"
    /// while the subscriber of the log test is being installed, and the line would be lost.
    static LOG_GATE: RwLock<()> = RwLock::new(());

    fn run_with(setup: Setup, principal: Principal, cancel: &CancelToken) -> Outcome {
        let _shared = LOG_GATE.read().unwrap_or_else(PoisonError::into_inner);
        let (pass, fakes) = pass_for(setup, cancel);
        let root = FolderPath::new("/work").unwrap();
        let result = pass.run(&principal, &snapshot(), &root, cancel);
        let runs = *fakes.runner.runs.lock().unwrap();
        let imports = fakes.importer.seen.lock().unwrap().clone();
        let replaced = fakes.world.replaced.lock().unwrap().clone();
        let extended = fakes.world.extended.lock().unwrap().clone();
        let asked = fakes.world.asked.lock().unwrap().clone();
        let sites = fakes.importer.sites.lock().unwrap().clone();
        Outcome {
            result,
            runs,
            imports,
            replaced,
            extended,
            asked,
            sites,
        }
    }

    fn run(setup: Setup) -> Outcome {
        run_with(setup, Principal::local_owner(), &CancelToken::new())
    }

    fn skipped(outcome: &Outcome) -> Vec<&Skipped> {
        outcome
            .result
            .reports
            .iter()
            .filter_map(|report| match &report.outcome {
                Level2Outcome::Skipped(reason) => Some(reason),
                Level2Outcome::Checked { .. } => None,
            })
            .collect()
    }

    fn assert_level_one_stays(outcome: &Outcome, reason: &Skipped) {
        assert_eq!(skipped(outcome), vec![reason]);
        assert_eq!(outcome.replaced, Vec::new());
        assert_eq!(outcome.result.snapshot, snapshot());
    }

    #[test]
    fn a_confirmed_run_replaces_the_references_with_fresh_ids() {
        let outcome = run(Setup::default());
        assert_eq!(outcome.runs, 1);
        assert_eq!(
            outcome.result.reports,
            vec![LanguageReport {
                language: language("csharp"),
                outcome: Level2Outcome::Checked {
                    files: 1,
                    stale: 0,
                    mapped: 4,
                    dropped: 3,
                    outside_scan: 2,
                    failed_workspaces: 0,
                },
            }]
        );
        let [replacement] = outcome.replaced.as_slice() else {
            panic!("expected one replacement");
        };
        assert_eq!(replacement.snapshot, SNAPSHOT);
        assert_eq!(replacement.files, vec![FileId::new(1)]);
        assert_eq!(
            replacement
                .references
                .iter()
                .map(|r| r.id)
                .collect::<Vec<_>>(),
            vec![ReferenceId::new(1000)]
        );
        assert_eq!(outcome.result.snapshot.stats.references, 99);
    }

    #[test]
    fn created_symbols_get_ids_from_the_shared_sequence_and_everything_that_points_at_them_follows()
    {
        let outcome = run(Setup {
            creates: vec![500, 501],
            ..Setup::default()
        });
        let [replacement] = outcome.replaced.as_slice() else {
            panic!("expected one replacement");
        };
        // The references are numbered first (1000), then the two symbols (1001 and 1002).
        let ids: Vec<(u64, Option<u64>)> = replacement
            .symbols
            .iter()
            .map(|s| (s.id.get(), s.parent.map(SymbolId::get)))
            .collect();
        // The first symbol keeps its parent 1, a symbol of level 1, and the second follows the first.
        assert_eq!(ids, [(1001, Some(1)), (1002, Some(1001))]);
        let reference = replacement.references.first().expect("one reference");
        assert_eq!(
            (reference.id.get(), reference.from.get(), reference.to.get()),
            (1000, 1, 1002)
        );
    }

    #[test]
    fn a_further_run_adds_to_the_first_without_symbols_and_leaves_its_outcome() {
        let outcome = run(Setup {
            creates: vec![5],
            second: vec![("csharp", "scip-dotnet")],
            ..Setup::default()
        });
        assert_eq!(outcome.runs, 2);
        assert_eq!(outcome.replaced.len(), 1);
        assert_eq!(outcome.extended.len(), 1);
        let first = &outcome.replaced[0];
        assert_eq!(first.symbols.len(), 1);
        let further = &outcome.extended[0];
        assert_eq!(further.symbols.len(), 0);
        assert_eq!(further.references.len(), 0);
        assert_eq!(further.files, first.files);
        assert_eq!(skipped(&outcome), Vec::<&Skipped>::new());
    }

    #[test]
    fn a_run_for_the_files_that_no_run_covered_replaces_like_the_first_and_follows_it() {
        let outcome = run(Setup {
            rest: vec![("csharp", "scip-dotnet")],
            ..Setup::default()
        });
        // The store of the test reports no verified file, so the file is left over after run one.
        assert_eq!(outcome.runs, 2);
        assert_eq!((outcome.replaced.len(), outcome.extended.len()), (2, 0));
        assert_eq!(skipped(&outcome), Vec::<&Skipped>::new());
    }

    #[test]
    fn no_run_for_the_rest_follows_a_first_run_that_failed() {
        let outcome = run(Setup {
            run_fails: Some(ErrorCode::IndexerFailed),
            rest: vec![("csharp", "scip-dotnet")],
            ..Setup::default()
        });
        assert_eq!(outcome.runs, 1);
    }

    #[test]
    fn a_further_run_does_not_start_once_the_confirmation_is_withdrawn() {
        let outcome = run(Setup {
            second: vec![("csharp", "scip-dotnet")],
            withdraw_in_first_run: true,
            ..Setup::default()
        });
        assert_eq!((outcome.runs, outcome.extended.len()), (1, 0));
    }

    #[test]
    fn a_further_run_for_another_language_is_not_started() {
        let outcome = run(Setup {
            second: vec![("rust", "rust-analyzer")],
            ..Setup::default()
        });
        assert_eq!((outcome.runs, outcome.extended.len()), (1, 0));
    }

    #[test]
    fn no_further_run_follows_a_first_run_that_failed() {
        let outcome = run(Setup {
            run_fails: Some(ErrorCode::IndexerFailed),
            second: vec![("csharp", "scip-dotnet")],
            ..Setup::default()
        });
        assert_eq!((outcome.runs, outcome.extended.len()), (1, 0));
    }

    #[test]
    fn without_a_confirmation_nothing_runs() {
        let outcome = run(Setup {
            confirmed: false,
            ..Setup::default()
        });
        assert_eq!(outcome.runs, 0);
        assert_level_one_stays(&outcome, &Skipped::NotConfirmed);
    }

    #[test]
    fn a_principal_without_the_right_does_not_start_anything() {
        let reader = Principal::limited(PermissionSet::from_iter([Permission::Scan]));
        let outcome = run_with(Setup::default(), reader, &CancelToken::new());
        assert_eq!(outcome.runs, 0);
        assert_level_one_stays(&outcome, &Skipped::NotPermitted);
    }

    #[test]
    fn a_folder_without_the_project_file_starts_nothing() {
        let outcome = run(Setup {
            project_file: ProjectFile::Missing,
            ..Setup::default()
        });
        assert_eq!(outcome.runs, 0);
        assert_level_one_stays(&outcome, &Skipped::NoProjectFile);
    }

    #[test]
    fn every_workspace_gets_its_own_run_and_import() {
        let (pass, fakes) = pass_for(
            Setup {
                files: vec![
                    file(1, "cli/a.rs", "csharp"),
                    file(2, "ext/x/b.rs", "csharp"),
                    file(3, "loose.rs", "csharp"),
                ],
                workspaces: vec!["cli", "ext/x"],
                ..Setup::default()
            },
            &CancelToken::new(),
        );
        let root = FolderPath::new("/work").unwrap();
        let result = pass.run(
            &Principal::local_owner(),
            &snapshot(),
            &root,
            &CancelToken::new(),
        );
        assert_eq!(*fakes.runner.runs.lock().unwrap(), 2);
        assert_eq!(
            *fakes.importer.places.lock().unwrap(),
            vec![Some("cli".to_owned()), Some("ext/x".to_owned())]
        );
        assert_eq!(
            *fakes.importer.seen.lock().unwrap(),
            vec![vec!["cli/a.rs".to_owned()], vec!["ext/x/b.rs".to_owned()]]
        );
        assert_eq!(counted(&result), Some((2, 0, 8, 6, 4, 0)));
    }

    /// Files, stale, mapped, dropped, outside the scan, failed workspaces.
    type Counts = (u64, u64, u64, u64, u64, u64);

    /// The numbers of the one checked language of a result.
    fn counted(result: &Level2Result) -> Option<Counts> {
        match result.reports.as_slice() {
            [
                LanguageReport {
                    outcome:
                        Level2Outcome::Checked {
                            files,
                            stale,
                            mapped,
                            dropped,
                            outside_scan,
                            failed_workspaces,
                        },
                    ..
                },
            ] => Some((
                *files,
                *stale,
                *mapped,
                *dropped,
                *outside_scan,
                *failed_workspaces,
            )),
            _ => None,
        }
    }

    #[test]
    fn a_workspace_that_fails_does_not_take_the_others_down() {
        let outcome = run(Setup {
            files: vec![
                file(1, "cli/a.rs", "csharp"),
                file(2, "ext/x/b.rs", "csharp"),
            ],
            changed: vec!["ext/x/b.rs"],
            workspaces: vec!["cli", "ext/x"],
            ..Setup::default()
        });
        assert_eq!(outcome.runs, 2);
        assert_eq!(outcome.imports, vec![vec!["cli/a.rs".to_owned()]]);
        assert_eq!(counted(&outcome.result), Some((1, 0, 4, 3, 2, 1)));
    }

    #[test]
    fn a_cancel_counts_the_workspaces_that_did_not_run_through() {
        let outcome = run(Setup {
            files: vec![
                file(1, "a/a.rs", "csharp"),
                file(2, "b/b.rs", "csharp"),
                file(3, "c/c.rs", "csharp"),
            ],
            workspaces: vec!["a", "b", "c"],
            cancel_in_import: Some(2),
            ..Setup::default()
        });
        assert_eq!(outcome.runs, 2);
        assert_eq!(counted(&outcome.result), Some((1, 0, 4, 3, 2, 2)));
    }

    /// A source whose limit changes between two runs, as a value saved in the app does.
    struct Moving(Mutex<u64>);

    impl codeskimr_application::level2::LimitSource for Moving {
        fn limits_of(&self, _: &str) -> codeskimr_application::ports::IndexLimits {
            let mut bytes = self.0.lock().unwrap();
            *bytes += 1;
            codeskimr_application::ports::IndexLimits {
                timeout: std::time::Duration::from_secs(1),
                max_memory_bytes: *bytes,
                max_output_bytes: 1,
            }
        }

        fn import_limits(&self) -> codeskimr_application::ports::ImportLimits {
            switched_on().import_limits()
        }
    }

    #[test]
    fn a_limit_source_is_asked_for_every_run() {
        let cancel = CancelToken::new();
        let (mut pass, fakes) = pass_for(
            Setup {
                files: vec![file(1, "a/a.rs", "csharp"), file(2, "b/b.rs", "csharp")],
                workspaces: vec!["a", "b"],
                ..Setup::default()
            },
            &cancel,
        );
        pass.limits = Some(Arc::new(Moving(Mutex::new(100))));
        let root = FolderPath::new("/work").unwrap();
        let _ = pass.run(&Principal::local_owner(), &snapshot(), &root, &cancel);
        assert_eq!(*fakes.runner.memory.lock().unwrap(), vec![101, 102]);
    }

    #[test]
    fn when_every_workspace_fails_the_first_reason_is_reported() {
        let outcome = run(Setup {
            files: vec![
                file(1, "cli/a.rs", "csharp"),
                file(2, "ext/x/b.rs", "csharp"),
            ],
            run_fails: Some(ErrorCode::IndexerFailed),
            workspaces: vec!["cli", "ext/x"],
            ..Setup::default()
        });
        assert_eq!(outcome.runs, 2);
        assert_level_one_stays(&outcome, &Skipped::Failed(ErrorCode::IndexerFailed));
    }

    #[test]
    fn a_missing_tool_keeps_level_one() {
        let outcome = run(Setup {
            status: IndexerStatus::unavailable(Vec::new()),
            ..Setup::default()
        });
        assert_eq!(outcome.runs, 0);
        assert_level_one_stays(&outcome, &Skipped::Unavailable(Vec::new()));
    }

    #[test]
    fn languages_with_the_same_indexer_share_one_run() {
        let outcome = run(Setup {
            files: vec![file(1, "a.ts", "typescript"), file(2, "b.js", "javascript")],
            indexers: vec![
                ("typescript", "scip-typescript"),
                ("javascript", "scip-typescript"),
            ],
            ..Setup::default()
        });
        assert_eq!(outcome.runs, 1);
        assert_eq!(outcome.result.reports.len(), 2);
        assert_eq!(
            outcome.imports,
            vec![vec!["a.ts".to_owned(), "b.js".to_owned()]]
        );
    }

    #[test]
    fn a_shared_run_counts_its_files_for_each_language_apart() {
        let outcome = run(Setup {
            files: vec![
                file(1, "a.ts", "typescript"),
                file(2, "b.ts", "typescript"),
                file(3, "c.js", "javascript"),
                file(4, "d.tsx", "tsx"),
            ],
            indexers: vec![
                ("typescript", "scip-typescript"),
                ("javascript", "scip-typescript"),
                ("tsx", "scip-typescript"),
            ],
            ..Setup::default()
        });
        let files: Vec<(String, u64)> = outcome
            .result
            .reports
            .iter()
            .filter_map(|report| match report.outcome {
                Level2Outcome::Checked { files, .. } => Some((report.language.to_string(), files)),
                Level2Outcome::Skipped(_) => None,
            })
            .collect();
        assert_eq!(
            files,
            vec![
                ("typescript".to_owned(), 2),
                ("javascript".to_owned(), 1),
                ("tsx".to_owned(), 1),
            ]
        );
    }

    #[test]
    fn after_a_run_only_the_files_of_its_group_are_read_again() {
        let outcome = run(Setup {
            files: vec![file(1, "a.ts", "typescript"), file(2, "b.py", "python")],
            indexers: vec![("typescript", "scip-typescript"), ("python", "scip-python")],
            ..Setup::default()
        });
        assert_eq!(outcome.runs, 2);
        let mut asked = outcome.asked.clone();
        asked.sort();
        assert_eq!(
            asked,
            vec![vec!["a.ts".to_owned()], vec!["b.py".to_owned()]]
        );
    }

    #[test]
    fn a_language_without_files_is_not_run() {
        let outcome = run(Setup {
            indexers: vec![("csharp", "scip-dotnet"), ("java", "scip-java")],
            ..Setup::default()
        });
        assert_eq!(outcome.runs, 1);
        assert_eq!(outcome.result.reports.len(), 1);
    }

    /// A pass over `files`, with these (language, indexer) pairs.
    fn pass_over(
        files: Vec<SourceFile>,
        indexers: Vec<(&'static str, &'static str)>,
    ) -> (Level2Pass, Fakes) {
        let setup = Setup {
            files,
            indexers,
            ..Setup::default()
        };
        pass_for(setup, &CancelToken::new())
    }

    #[test]
    fn the_languages_to_report_are_those_with_files() {
        let (pass, _) = pass_over(
            vec![file(1, "a.c", "c")],
            vec![("c", "scip-clang"), ("java", "scip-java")],
        );
        let found: Vec<String> = pass
            .languages_in(snapshot().project, None)
            .into_iter()
            .map(|language| language.as_str().to_owned())
            .collect();
        assert_eq!(found, vec!["c".to_owned()]);
    }

    #[test]
    fn a_run_for_one_language_leaves_the_others_alone() {
        let (pass, fakes) = pass_over(
            vec![file(1, "a.ts", "typescript"), file(2, "b.py", "python")],
            vec![("typescript", "scip-typescript"), ("python", "scip-python")],
        );
        let root = FolderPath::new("/work").unwrap();
        let only = LanguageId::new("python").unwrap();
        let result = pass.run_only(
            &Principal::local_owner(),
            (&snapshot(), &root),
            &CancelToken::new(),
            Some(&only),
        );
        assert_eq!(*fakes.runner.runs.lock().unwrap(), 1);
        assert_eq!(result.reports.len(), 1);
        assert_eq!(result.reports[0].language, only);
    }

    #[test]
    fn a_file_that_changed_since_the_scan_keeps_level_one() {
        let outcome = run(Setup {
            files: vec![file(1, "a.cs", "csharp"), file(2, "b.cs", "csharp")],
            changed: vec!["b.cs"],
            ..Setup::default()
        });
        assert_eq!(outcome.imports, vec![vec!["a.cs".to_owned()]]);
        assert_eq!(counted(&outcome.result), Some((1, 1, 4, 3, 2, 0)));
    }

    #[test]
    fn a_changed_file_is_stale_for_its_own_language_only_in_a_shared_run() {
        let outcome = run(Setup {
            files: vec![
                file(1, "a.ts", "typescript"),
                file(2, "b.js", "javascript"),
                file(3, "c.js", "javascript"),
            ],
            changed: vec!["c.js"],
            indexers: vec![
                ("typescript", "scip-typescript"),
                ("javascript", "scip-typescript"),
            ],
            ..Setup::default()
        });
        let counts: Vec<(String, u64, u64)> = outcome
            .result
            .reports
            .iter()
            .filter_map(|report| match report.outcome {
                Level2Outcome::Checked { files, stale, .. } => {
                    Some((report.language.to_string(), files, stale))
                }
                Level2Outcome::Skipped(_) => None,
            })
            .collect();
        assert_eq!(
            counts,
            vec![
                ("typescript".to_owned(), 1, 0),
                ("javascript".to_owned(), 1, 1),
            ]
        );
    }

    #[test]
    fn when_every_file_changed_nothing_is_imported() {
        let outcome = run(Setup {
            changed: vec!["a.cs"],
            ..Setup::default()
        });
        assert_eq!(outcome.runs, 1);
        assert_eq!(outcome.imports, Vec::<Vec<String>>::new());
        assert_level_one_stays(&outcome, &Skipped::Stale);
    }

    #[test]
    fn a_cancel_during_the_run_keeps_level_one() {
        let outcome = run(Setup {
            run_fails: Some(ErrorCode::ScanCancelled),
            ..Setup::default()
        });
        assert_level_one_stays(&outcome, &Skipped::Cancelled);
    }

    #[test]
    fn a_cancel_before_the_start_runs_nothing() {
        let cancel = CancelToken::new();
        cancel.cancel();
        let outcome = run_with(Setup::default(), Principal::local_owner(), &cancel);
        assert_eq!(outcome.runs, 0);
        assert_level_one_stays(&outcome, &Skipped::Cancelled);
    }

    #[test]
    fn a_failed_run_or_import_keeps_level_one_and_names_the_code() {
        let run_failed = run(Setup {
            run_fails: Some(ErrorCode::UnexpectedInternalError),
            ..Setup::default()
        });
        assert_level_one_stays(
            &run_failed,
            &Skipped::Failed(ErrorCode::UnexpectedInternalError),
        );
        let import_failed = run(Setup {
            import_fails: Some(ErrorCode::ScipMappingTooLow),
            ..Setup::default()
        });
        assert_level_one_stays(
            &import_failed,
            &Skipped::Failed(ErrorCode::ScipMappingTooLow),
        );
    }

    #[derive(Clone, Default)]
    struct Captured(Arc<Mutex<Vec<u8>>>);

    impl std::io::Write for Captured {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0
                .lock()
                .map_err(|_| std::io::Error::other("poisoned"))?
                .extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for Captured {
        type Writer = Self;

        fn make_writer(&'a self) -> Self {
            self.clone()
        }
    }

    #[test]
    fn a_failed_import_writes_one_warning_line_with_its_code() {
        let _alone = LOG_GATE.write().unwrap_or_else(PoisonError::into_inner);
        let captured = Captured::default();
        let subscriber = tracing_subscriber::fmt()
            .with_writer(captured.clone())
            .with_ansi(false)
            .finish();
        tracing::subscriber::with_default(subscriber, || {
            tracing::callsite::rebuild_interest_cache();
            let (pass, _fakes) = pass_for(
                Setup {
                    import_fails: Some(ErrorCode::ScipMappingTooLow),
                    ..Setup::default()
                },
                &CancelToken::new(),
            );
            let root = FolderPath::new("/work").unwrap();
            pass.run(
                &Principal::local_owner(),
                &snapshot(),
                &root,
                &CancelToken::new(),
            )
        });
        let bytes = captured.0.lock().expect("log lock").clone();
        let text = String::from_utf8(bytes).expect("log is text");
        assert!(text.contains("level2_import_failed"), "{text}");
        assert!(text.contains("RES-302"), "{text}");
    }

    fn with_loc(mut file: SourceFile, lines: u32) -> SourceFile {
        file.loc = Loc(lines);
        file
    }

    #[test]
    fn a_failed_mapping_of_a_tiny_language_is_a_hint() {
        let outcome = run(Setup {
            files: vec![
                file(1, "a/a.cs", "csharp"),
                with_loc(file(2, "b/b.rs", "rust"), 1000),
            ],
            import_fails: Some(ErrorCode::ScipMappingTooLow),
            ..Setup::default()
        });
        assert_level_one_stays(&outcome, &Skipped::TooLittleMaterial);
    }

    #[test]
    fn a_failed_mapping_of_a_big_language_stays_an_error() {
        let outcome = run(Setup {
            files: vec![
                with_loc(file(1, "a/a.cs", "csharp"), 1000),
                file(2, "b/b.rs", "rust"),
            ],
            import_fails: Some(ErrorCode::ScipMappingTooLow),
            ..Setup::default()
        });
        assert_level_one_stays(&outcome, &Skipped::Failed(ErrorCode::ScipMappingTooLow));
    }

    #[test]
    fn too_little_material_is_a_hint_and_no_failure() {
        let outcome = run(Setup {
            import_fails: Some(ErrorCode::ScipTooLittleMaterial),
            ..Setup::default()
        });
        assert_level_one_stays(&outcome, &Skipped::TooLittleMaterial);
        assert_eq!(
            Skipped::TooLittleMaterial.reason(),
            Some(codeskimr_domain::SkipReason::TooLittleMaterial)
        );
    }

    fn import_name(file: u64) -> PendingReference {
        let span = Span::new(
            Position { line: 0, column: 7 },
            Position {
                line: 0,
                column: 12,
            },
        )
        .unwrap();
        PendingReference {
            arguments: None,
            type_arguments: None,
            from: SymbolId::new(1),
            file: FileId::new(file),
            span,
            kind: ReferenceKind::Import,
            target: QualifiedName::new("a.b").unwrap(),
            receiver: None,
        }
    }

    #[test]
    fn the_import_gets_the_places_of_the_import_names_of_level_one() {
        let outcome = run(Setup {
            import_names: vec![import_name(1)],
            ..Setup::default()
        });
        assert_eq!(outcome.sites, [(FileId::new(1), import_name(1).span)]);
        assert_eq!(outcome.replaced.len(), 1);
    }

    #[test]
    fn a_store_that_cannot_give_the_import_names_keeps_level_one_and_names_the_code() {
        let outcome = run(Setup {
            names_fail: Some(ErrorCode::ProjectNotFound),
            ..Setup::default()
        });
        assert_level_one_stays(&outcome, &Skipped::Failed(ErrorCode::ProjectNotFound));
        assert_eq!(outcome.sites, Vec::<(FileId, Span)>::new());
    }

    #[test]
    fn a_cancel_after_the_import_replaces_nothing() {
        let outcome = run(Setup {
            cancel_in_import: Some(1),
            ..Setup::default()
        });
        assert_eq!(outcome.imports.len(), 1);
        assert_level_one_stays(&outcome, &Skipped::Cancelled);
    }

    #[test]
    fn when_the_snapshot_cannot_be_read_every_indexer_language_is_reported_failed() {
        let outcome = run(Setup {
            files_fail: true,
            indexers: vec![("csharp", "scip-dotnet"), ("java", "scip-java")],
            ..Setup::default()
        });
        assert_eq!(outcome.runs, 0);
        let failed = Skipped::Failed(ErrorCode::ProjectNotFound);
        assert_eq!(skipped(&outcome), vec![&failed, &failed]);
    }
}
