//! The comparison of two scans and its impact (ADR 0097) over fake ports.

#[cfg(test)]
#[path = "common/alerts.rs"]
mod fakes;

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, HashMap, HashSet};
    use std::sync::{Arc, Mutex, PoisonError};

    use codeskimr_application::bridge_uses::{BridgeSource, NoBridges};
    use codeskimr_application::bridges::{BridgeLink, BridgeView, RuleOutcome};
    use codeskimr_application::compare::{
        BaseKind, CompareLimits, ComparePorts, ComparisonRequest, CriticalOutcome, ListWindow,
        MetricRules, MetricSorts, MetricsRequest, NoFindings, NoHotFiles, NoUnreached, RiskCause,
        ScanComparer, UsageStatus, resolve_base,
    };
    use codeskimr_application::config::{BridgeKind, BridgeRule, BridgeSide, Bridges, Config};
    use codeskimr_application::error::CodedError;
    use codeskimr_application::ports::{
        CodeIndex, CodeSpan, ComparisonSource, FileHit, FindingPlace, HotFiles, NewFindings,
        ScanEntry, SearchHit, SymbolDetail, SymbolKey, SymbolLabel, TypeFocus, UnreachedSymbols,
        UsageEntry, UsageIndex, UsagePage,
    };
    use codeskimr_codes::{Coded, ErrorCode};
    use codeskimr_domain::{
        ChangeColumn, ChangeFilter, ChangeSort, CommitHash, Confidence, ContentHash, FileId,
        LayerEdge, LayerName, MetricColumn, MetricFact, MetricLevel, MetricSort, MetricValues,
        NamespaceGraph, Position, ProjectId, QualifiedName, RefLabel, Reference, ReferenceId,
        ReferenceKind, RelativePath, RiskLevel, RiskReason, RiskRules, ScanMode, ScanRefs,
        Snapshot, SnapshotId, Span, Symbol, SymbolFact, SymbolId, SymbolKind, SymbolName,
        SymbolOrigin, Timestamp, UsageQuery, Visibility,
    };

    use super::fakes::{MemoryAnnotations, PROJECT};

    const OLD: SnapshotId = SnapshotId::new(10);
    const MID: SnapshotId = SnapshotId::new(20);
    const NEW: SnapshotId = SnapshotId::new(30);

    fn entry(id: SnapshotId) -> ScanEntry {
        ScanEntry {
            scan: id.get(),
            snapshot: id,
            created: Timestamp(id.get().try_into().unwrap()),
            commit: None,
            refs: ScanRefs::default(),
            release: None,
            base_scan: false,
            mode: ScanMode::Full,
            files: 1,
            symbols: 1,
            duration_ms: None,
            files_changed: None,
            program_version: None,
            origin: None,
            steps: Vec::new(),
            wrote: true,
        }
    }

    fn fact(id: u64, name: &str, signature: &str, hash: &str) -> SymbolFact {
        SymbolFact {
            id: SymbolId::new(id),
            kind: SymbolKind::Method,
            qualified_name: QualifiedName::new(name).unwrap(),
            signature: Some(signature.to_owned()),
            visibility: Some(Visibility::Public),
            path: RelativePath::new("src/a.cs").unwrap(),
            content_hash: Some(ContentHash::new(hash).unwrap()),
        }
    }

    fn edge(from: &str, to: &str, violates: bool, cycle: bool) -> LayerEdge {
        LayerEdge {
            from: LayerName::new(from).unwrap(),
            to: LayerName::new(to).unwrap(),
            count: 3,
            violates_layering: violates,
            in_cycle: cycle,
        }
    }

    #[derive(Default, Clone)]
    struct Index {
        history: Vec<ScanEntry>,
        edges: HashMap<SnapshotId, Vec<LayerEdge>>,
        /// The history is empty once it was read this many times: retention removed the scans.
        vanish_after: Option<usize>,
        /// A scan that is written after the comparer was made: the history lists it first.
        written_later: Arc<Mutex<Option<ScanEntry>>>,
        reads: Arc<Mutex<usize>>,
        /// The symbols that `symbol` finds by id.
        details: HashMap<u64, SymbolDetail>,
        /// The ids that `layer_breakers` names, and how often it was asked.
        breakers: Vec<u64>,
        breaker_reads: Arc<Mutex<u32>>,
        /// The listed symbols each question of `layer_breakers` was about.
        breaker_asked: Arc<Mutex<Vec<Vec<u64>>>>,
    }

    impl CodeIndex for Index {
        fn scan_history(&self, _: ProjectId) -> Result<Vec<ScanEntry>, CodedError> {
            let mut reads = self.reads.lock().unwrap_or_else(PoisonError::into_inner);
            *reads += 1;
            if self.vanish_after.is_some_and(|after| *reads > after) {
                return Ok(Vec::new());
            }
            let mut history = self.history.clone();
            if let Some(later) = self
                .written_later
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone()
            {
                history.insert(0, later);
            }
            Ok(history)
        }

        fn latest_snapshot(&self, _: ProjectId) -> Result<Option<Snapshot>, CodedError> {
            Ok(None)
        }

        fn search(&self, _: SnapshotId, _: &str, _: u32) -> Result<Vec<SearchHit>, CodedError> {
            Ok(Vec::new())
        }

        fn symbol(
            &self,
            _: SnapshotId,
            key: &SymbolKey,
        ) -> Result<Option<SymbolDetail>, CodedError> {
            Ok(match key {
                SymbolKey::Id(id) => self.details.get(&id.get()).cloned(),
                SymbolKey::Qualified(_) => None,
            })
        }

        fn search_files(&self, _: SnapshotId, _: &str, _: u32) -> Result<Vec<FileHit>, CodedError> {
            Ok(Vec::new())
        }

        fn code_spans(
            &self,
            _: SnapshotId,
            _: &RelativePath,
            _: (u32, u32),
        ) -> Result<Vec<CodeSpan>, CodedError> {
            Ok(Vec::new())
        }

        fn layer_edges(&self, snapshot: SnapshotId) -> Result<Vec<LayerEdge>, CodedError> {
            Ok(self.edges.get(&snapshot).cloned().unwrap_or_default())
        }

        fn layer_breakers(
            &self,
            _: SnapshotId,
            _: &[(LayerName, LayerName)],
            candidates: &[SymbolId],
        ) -> Result<Vec<SymbolId>, CodedError> {
            self.breaker_asked
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(candidates.iter().map(|id| id.get()).collect());
            *self
                .breaker_reads
                .lock()
                .unwrap_or_else(PoisonError::into_inner) += 1;
            Ok(self.breakers.iter().map(|id| SymbolId::new(*id)).collect())
        }

        fn namespace_graph(&self, _: SnapshotId) -> Result<NamespaceGraph, CodedError> {
            Err(CodedError::new(ErrorCode::UnexpectedInternalError))
        }

        fn type_focus(&self, _: SnapshotId, _: SymbolId) -> Result<Option<TypeFocus>, CodedError> {
            Ok(None)
        }
    }

    #[derive(Default, Clone)]
    struct Source {
        facts: HashMap<SnapshotId, Vec<SymbolFact>>,
        rules: HashMap<SnapshotId, String>,
        metrics: HashMap<SnapshotId, Vec<MetricFact>>,
    }

    impl ComparisonSource for Source {
        fn comparison_facts(&self, snapshot: SnapshotId) -> Result<Vec<SymbolFact>, CodedError> {
            Ok(self.facts.get(&snapshot).cloned().unwrap_or_default())
        }

        fn metric_facts(&self, snapshot: SnapshotId) -> Result<Vec<MetricFact>, CodedError> {
            Ok(self.metrics.get(&snapshot).cloned().unwrap_or_default())
        }

        fn snapshot_naming_rules(
            &self,
            snapshot: SnapshotId,
        ) -> Result<Option<String>, CodedError> {
            Ok(self.rules.get(&snapshot).cloned())
        }
    }

    /// The usages by the id of the used symbol: (id of the symbol around it, file).
    #[derive(Default, Clone)]
    struct Usages {
        of: HashMap<u64, Vec<(u64, &'static str)>>,
        asked: Arc<Mutex<Vec<(SnapshotId, u64, u32)>>>,
        /// Ids of the symbols around a usage whose reference is only probable.
        probable: Vec<u64>,
    }

    fn label(id: u64) -> SymbolLabel {
        SymbolLabel {
            id: SymbolId::new(id),
            qualified_name: QualifiedName::new(format!("App.S{id}")).unwrap(),
            kind: SymbolKind::Method,
        }
    }

    impl UsageIndex for Usages {
        fn usages(
            &self,
            snapshot: SnapshotId,
            query: &UsageQuery,
            limit: u32,
        ) -> Result<UsagePage, CodedError> {
            let symbol = query.symbol.get();
            self.asked
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push((snapshot, symbol, query.depth));
            let all = self.of.get(&symbol).cloned().unwrap_or_default();
            let entries = all
                .iter()
                .take(limit as usize)
                .map(|(from, path)| UsageEntry {
                    depth: 1,
                    reference: Reference {
                        id: ReferenceId::new(1),
                        from: SymbolId::new(*from),
                        to: query.symbol,
                        file: FileId::new(1),
                        span: Span::new(
                            Position { line: 0, column: 0 },
                            Position { line: 0, column: 1 },
                        )
                        .unwrap(),
                        kind: ReferenceKind::Call,
                        confidence: if self.probable.contains(from) {
                            Confidence::Probable
                        } else {
                            Confidence::Certain
                        },
                        verified: false,
                    },
                    path: RelativePath::new(*path).unwrap(),
                    from: label(*from),
                    to: label(symbol),
                })
                .collect();
            Ok(UsagePage {
                total: all.len(),
                entries,
            })
        }

        fn impact(
            &self,
            _: SnapshotId,
            _: SymbolId,
            _: u32,
            _: u32,
        ) -> Result<codeskimr_application::ports::ImpactPage, CodedError> {
            Err(CodedError::new(ErrorCode::UnexpectedInternalError))
        }

        fn dependencies(
            &self,
            _: SnapshotId,
            _: &codeskimr_application::ports::DependencyQuery,
            _: u32,
        ) -> Result<codeskimr_application::ports::DependencyPage, CodedError> {
            Err(CodedError::new(ErrorCode::UnexpectedInternalError))
        }
    }

    struct World {
        index: Index,
        source: Source,
        usages: Usages,
        annotations: Arc<MemoryAnnotations>,
        bridges: Arc<dyn BridgeSource>,
        hot: Arc<dyn HotFiles>,
        reach: Arc<dyn UnreachedSymbols>,
        findings: Arc<dyn NewFindings>,
    }

    fn index() -> Index {
        let mut index = Index {
            history: vec![entry(NEW), entry(MID), entry(OLD)],
            ..Index::default()
        };
        index
            .edges
            .insert(MID, vec![edge("Ui", "Domain", false, false)]);
        index.edges.insert(
            NEW,
            vec![
                edge("Ui", "Domain", false, false),
                edge("Domain", "Ui", true, true),
            ],
        );
        index
    }

    fn source() -> Source {
        let base = vec![
            fact(1, "App.Gone", "void Gone()", "g"),
            fact(2, "App.Sig", "int Sig()", "s"),
            fact(3, "App.Body", "void Body()", "b"),
            fact(4, "App.Caller", "void Caller()", "c"),
            fact(5, "App.Adapter", "void Adapter()", "a"),
        ];
        let target = vec![
            fact(12, "App.Sig", "long Sig()", "s2"),
            fact(13, "App.Body", "void Body()", "b2"),
            fact(14, "App.Caller", "void Caller()", "c"),
            fact(15, "App.Adapter", "void Adapter()", "a2"),
            fact(16, "App.Fresh", "void Fresh()", "f"),
        ];
        let mut source = Source::default();
        source
            .facts
            .insert(OLD, vec![fact(100, "App.Old", "void Old()", "o")]);
        source.facts.insert(MID, base);
        source.facts.insert(NEW, target);
        for id in [OLD, MID, NEW] {
            source.rules.insert(id, "rules-1".to_owned());
        }
        source
    }

    /// Three retained scans. The base (20) has `Gone`, `Sig`, `Body` and the callers `Caller`
    /// (untouched) and `Adapter` (changed itself); the target (30) lost `Gone`, widened `Sig`,
    /// rewrote `Body` and `Adapter` and added `Fresh`.
    fn world() -> World {
        let mut usages = Usages::default();
        usages.of.insert(1, vec![(4, "src/c.cs"), (5, "src/d.cs")]);
        usages
            .of
            .insert(2, vec![(4, "src/c.cs"), (5, "src/d.cs"), (4, "src/e.cs")]);
        World {
            index: index(),
            source: source(),
            usages,
            annotations: Arc::new(MemoryAnnotations::default()),
            bridges: Arc::new(NoBridges),
            hot: Arc::new(NoHotFiles),
            reach: Arc::new(NoUnreached),
            findings: Arc::new(NoFindings),
        }
    }

    fn comparer(world: &World, limits: CompareLimits) -> ScanComparer {
        let ports = ComparePorts {
            index: Arc::new(Index {
                reads: Arc::default(),
                ..world.index.clone()
            }),
            source: Arc::new(world.source.clone()),
            usages: Arc::new(world.usages.clone()),
            annotations: world.annotations.clone(),
            bridges: world.bridges.clone(),
            hot: world.hot.clone(),
            reach: world.reach.clone(),
            findings: world.findings.clone(),
        };
        ScanComparer::new(
            ports,
            limits,
            MetricRules::from_config(&Config::resolve(&[]).expect("valid")),
        )
    }

    const RISK: RiskRules = RiskRules {
        many_callers: 10,
        soft_for_medium: 2,
    };

    const LIMITS: CompareLimits = CompareLimits {
        max_symbols: 100,
        max_usages: 10,
        risk: RISK,
    };

    fn ask(
        base: Option<SnapshotId>,
        target: Option<SnapshotId>,
        impact: bool,
    ) -> ComparisonRequest {
        ComparisonRequest {
            project: PROJECT,
            base,
            target,
            more_targets: Vec::new(),
            only_in_between: false,
            only_from: None,
            with_impact: impact,
            filter: ChangeFilter::default(),
            window: None,
            sort: None,
        }
    }

    fn names(facts: &[SymbolFact]) -> Vec<&str> {
        facts
            .iter()
            .map(|fact| fact.qualified_name.as_str())
            .collect()
    }

    #[test]
    fn the_default_compares_the_scan_before_the_newest_with_the_newest() {
        let answer = comparer(&world(), LIMITS)
            .compare(&ask(None, None, false))
            .unwrap();
        assert_eq!((answer.base.snapshot, answer.target.snapshot), (MID, NEW));
        assert_eq!(names(&answer.removed.items), vec!["App.Gone"]);
        assert_eq!(names(&answer.added.items), vec!["App.Fresh"]);
        let changed: Vec<&str> = answer
            .changed
            .items
            .iter()
            .map(|matched| matched.target.qualified_name.as_str())
            .collect();
        assert_eq!(changed, vec!["App.Adapter", "App.Body", "App.Sig"]);
        assert!(answer.impact.is_none(), "no impact unless asked for");
        assert!(!answer.is_cut());
    }

    #[test]
    fn the_scans_to_choose_from_can_be_given_apart_from_the_history_of_the_project() {
        let mut world = world();
        world.index.history = Vec::new();
        let states = [entry(NEW), entry(OLD)].map(|state| ScanEntry {
            base_scan: true,
            ..state
        });
        let comparer = comparer(&world, LIMITS);
        let request = ask(Some(OLD), Some(NEW), false);
        let refused = comparer.compare(&request).unwrap_err();
        assert_eq!(refused.code(), ErrorCode::SnapshotNotFound);
        let answer = comparer
            .compare_among(&request, &states, &|| Ok(states.to_vec()))
            .unwrap();
        assert_eq!((answer.base.snapshot, answer.target.snapshot), (OLD, NEW));
        let older_first = [states[1].clone(), states[0].clone()];
        let refused = comparer
            .compare_among(&request, &older_first, &|| Ok(older_first.to_vec()))
            .unwrap_err();
        assert_eq!(refused.code(), ErrorCode::ComparisonOrderInvalid);
    }

    #[test]
    fn a_state_that_retention_removes_while_comparing_among_scans_is_reported() {
        let mut world = world();
        world.index.history = Vec::new();
        let states = [entry(NEW), entry(OLD)];
        let comparer = comparer(&world, LIMITS);
        let request = ask(Some(OLD), Some(NEW), false);
        let gone = comparer
            .compare_among(&request, &states, &|| Ok(vec![entry(NEW)]))
            .unwrap_err();
        assert_eq!(gone.code(), ErrorCode::SnapshotNotFound);
    }

    #[test]
    fn the_default_ignores_a_base_scan_that_is_the_newest_row() {
        let mut world = world();
        let base = ScanEntry {
            base_scan: true,
            ..entry(SnapshotId::new(40))
        };
        world.index.history.insert(0, base);
        let answer = comparer(&world, LIMITS)
            .compare(&ask(None, None, false))
            .unwrap();
        assert_eq!((answer.base.snapshot, answer.target.snapshot), (MID, NEW));
    }

    #[test]
    fn a_base_scan_is_listed_with_its_mark_and_does_not_use_up_the_number_shown() {
        let mut world = world_with_repeated_scans();
        let base = ScanEntry {
            base_scan: true,
            ..entry(SnapshotId::new(40))
        };
        world.index.history.insert(0, base);
        let answer = codeskimr_application::compare::ScanListAnswer::new(&world.index.history, 2);
        let shown: Vec<(u64, bool)> = answer.scans.iter().map(|s| (s.scan, s.base_scan)).collect();
        assert_eq!(shown, vec![(40, true), (103, false), (102, false)]);
    }

    #[test]
    fn several_targets_are_compared_as_one_and_name_what_was_only_in_between() {
        let mut request = ask(Some(OLD), Some(NEW), false);
        request.more_targets = vec![MID];
        let answer = comparer(&world(), LIMITS).compare(&request).unwrap();
        assert_eq!((answer.base.snapshot, answer.target.snapshot), (OLD, NEW));
        assert_eq!(answer.added.total, 6, "the five of the newest and Gone");
        assert_eq!(
            answer.in_between,
            BTreeMap::from([("App.Gone".to_owned(), MID)]),
            "the symbol and the snapshot it comes from"
        );
        assert!(
            !answer
                .removed
                .items
                .iter()
                .any(|fact| fact.qualified_name.as_str() == "App.Gone")
        );
    }

    #[test]
    fn only_the_listed_rows_name_where_they_come_from() {
        for offset in 0..6 {
            let mut request = ask(Some(OLD), Some(NEW), false);
            request.more_targets = vec![MID];
            request.window = Some(ListWindow {
                offset,
                limit: 1,
                usages: 1,
            });
            let answer = comparer(&world(), LIMITS).compare(&request).unwrap();
            let listed = names(&answer.added.items);
            let expected = if listed == ["App.Gone"] {
                BTreeMap::from([("App.Gone".to_owned(), MID)])
            } else {
                BTreeMap::new()
            };
            assert_eq!(answer.in_between, expected, "offset {offset}: {listed:?}");
        }
    }

    #[test]
    fn the_filter_in_between_keeps_only_what_an_older_target_alone_has() {
        let mut request = ask(Some(OLD), Some(NEW), false);
        request.more_targets = vec![MID];
        request.only_in_between = true;
        let answer = comparer(&world(), LIMITS).compare(&request).unwrap();
        assert_eq!(names(&answer.added.items), vec!["App.Gone"]);
        assert_eq!(answer.added.total, 1);
        assert_eq!(answer.removed.total + answer.changed.total, 0);
        assert_eq!(
            answer.in_between,
            BTreeMap::from([("App.Gone".to_owned(), MID)]),
            "the symbol and the snapshot it comes from"
        );
    }

    #[test]
    fn the_filter_from_keeps_what_the_state_of_one_target_snapshot_has() {
        let mut request = ask(Some(OLD), Some(NEW), false);
        request.more_targets = vec![MID];
        request.only_from = Some(MID);
        let answer = comparer(&world(), LIMITS).compare(&request).unwrap();
        assert_eq!(names(&answer.added.items), vec!["App.Gone"]);
        request.only_from = Some(NEW);
        let answer = comparer(&world(), LIMITS).compare(&request).unwrap();
        assert_eq!(answer.added.total, 5, "the five of the newest, not Gone");
        assert_eq!(
            answer.removed.total, 0,
            "a removed symbol has no target state"
        );
    }

    #[test]
    fn the_filter_from_also_keeps_a_changed_symbol_by_the_snapshot_of_its_target_state() {
        let mut world = world();
        world.source.facts.get_mut(&OLD).unwrap().push(fact(
            101,
            "App.Gone",
            "void Gone(int x)",
            "g0",
        ));
        let mut request = ask(Some(OLD), Some(NEW), false);
        request.more_targets = vec![MID];
        request.only_from = Some(MID);
        let answer = comparer(&world, LIMITS).compare(&request).unwrap();
        let changed: Vec<&str> = answer
            .changed
            .items
            .iter()
            .map(|matched| matched.target.qualified_name.as_str())
            .collect();
        assert_eq!(
            changed,
            vec!["App.Gone"],
            "its target state is the one of MID"
        );
        assert_eq!(answer.added.total, 0);
        assert_eq!(
            answer.in_between,
            BTreeMap::from([("App.Gone".to_owned(), MID)])
        );
    }

    #[test]
    fn the_filter_from_needs_one_of_the_targets() {
        let mut request = ask(Some(OLD), Some(NEW), false);
        request.more_targets = vec![MID];
        request.only_from = Some(OLD);
        let error = comparer(&world(), LIMITS).compare(&request).unwrap_err();
        assert_eq!(error.code(), ErrorCode::RequestInvalid);
    }

    #[test]
    fn the_filter_in_between_needs_several_targets() {
        let mut request = ask(Some(OLD), Some(NEW), false);
        request.only_in_between = true;
        let error = comparer(&world(), LIMITS).compare(&request).unwrap_err();
        assert_eq!(error.code(), ErrorCode::RequestInvalid);
    }

    #[test]
    fn one_target_names_nothing_in_between() {
        let answer = comparer(&world(), LIMITS)
            .compare(&ask(Some(OLD), Some(NEW), false))
            .unwrap();
        assert!(answer.in_between.is_empty());
    }

    #[test]
    fn a_further_target_that_is_not_newer_than_the_base_gives_cmp_101() {
        let mut request = ask(Some(MID), Some(NEW), false);
        request.more_targets = vec![OLD];
        assert!(comparer(&world(), LIMITS).compare(&request).is_err());
    }

    #[test]
    fn a_chosen_pair_is_compared_as_named() {
        let answer = comparer(&world(), LIMITS)
            .compare(&ask(Some(OLD), Some(MID), false))
            .unwrap();
        assert_eq!((answer.base.snapshot, answer.target.snapshot), (OLD, MID));
        assert_eq!(answer.removed.total, 1);
        assert_eq!(answer.added.total, 5);
    }

    #[test]
    fn a_snapshot_that_is_not_retained_gives_cmp_201() {
        let gone = SnapshotId::new(5);
        for request in [ask(Some(gone), None, false), ask(None, Some(gone), false)] {
            let error = comparer(&world(), LIMITS).compare(&request).unwrap_err();
            assert_eq!(error.code(), ErrorCode::SnapshotNotFound);
        }
    }

    #[test]
    fn a_project_with_one_scan_has_nothing_to_compare() {
        let mut world = world();
        world.index.history = vec![entry(NEW)];
        let error = comparer(&world, LIMITS)
            .compare(&ask(None, None, false))
            .unwrap_err();
        assert_eq!(error.code(), ErrorCode::SnapshotNotFound);
        world.index.history.clear();
        let error = comparer(&world, LIMITS)
            .compare(&ask(None, None, false))
            .unwrap_err();
        assert_eq!(error.code(), ErrorCode::SnapshotNotFound);
    }

    #[test]
    fn a_base_that_is_not_older_than_the_target_gives_cmp_101() {
        let request = ask(Some(NEW), Some(MID), false);
        let error = comparer(&world(), LIMITS).compare(&request).unwrap_err();
        assert_eq!(error.code(), ErrorCode::ComparisonOrderInvalid);
    }

    /// The history of three scans of `NEW` (the first wrote it, two found nothing changed), `MID`
    /// before them: every scan is an entry of its own (ADR 0093).
    fn world_with_repeated_scans() -> World {
        let mut world = world();
        let again = |scan: u64| ScanEntry {
            scan,
            files_changed: Some(0),
            program_version: None,
            origin: None,
            wrote: false,
            ..entry(NEW)
        };
        world.index.history = vec![again(103), again(102), entry(NEW), entry(MID), entry(OLD)];
        world
    }

    #[test]
    fn the_list_of_scans_shows_no_more_than_the_number_set_also_if_an_older_scan_wrote_a_snapshot()
    {
        let world = world_with_repeated_scans();
        let answer = codeskimr_application::compare::ScanListAnswer::new(&world.index.history, 2);
        let shown: Vec<(u64, bool)> = answer.scans.iter().map(|s| (s.scan, s.wrote)).collect();
        assert_eq!(shown.len(), 2, "{shown:?}");
        assert!(shown.iter().all(|(_, wrote)| !wrote), "{shown:?}");
    }

    #[test]
    fn the_default_of_two_scans_in_a_row_without_changes_is_an_empty_comparison() {
        let answer = comparer(&world_with_repeated_scans(), LIMITS)
            .compare(&ask(None, None, true))
            .unwrap();
        assert_eq!((answer.base.scan, answer.target.scan), (102, 103));
        assert_eq!((answer.base.snapshot, answer.target.snapshot), (NEW, NEW));
        assert_eq!(
            answer.added.total + answer.removed.total + answer.changed.total,
            0
        );
        assert_eq!(answer.layers.new_violations.len(), 0);
    }

    #[test]
    fn a_snapshot_named_twice_is_compared_with_itself_from_its_first_to_its_last_scan() {
        let answer = comparer(&world_with_repeated_scans(), LIMITS)
            .compare(&ask(Some(NEW), Some(NEW), false))
            .unwrap();
        assert_eq!((answer.base.scan, answer.target.scan), (30, 103));
        assert_eq!(answer.changed.total, 0);
    }

    #[test]
    fn a_named_snapshot_stands_for_its_newest_scan() {
        let answer = comparer(&world_with_repeated_scans(), LIMITS)
            .compare(&ask(Some(MID), None, false))
            .unwrap();
        assert_eq!((answer.base.snapshot, answer.target.scan), (MID, 103));
    }

    #[test]
    fn different_naming_rules_ask_for_a_full_scan() {
        let mut world = world();
        world.source.rules.insert(NEW, "rules-2".to_owned());
        let error = comparer(&world, LIMITS)
            .compare(&ask(None, None, false))
            .unwrap_err();
        assert_eq!(error.code(), ErrorCode::NamingRulesDiffer);
        assert!(error.code().retryable());
        world.source.rules.remove(&NEW);
        let error = comparer(&world, LIMITS)
            .compare(&ask(None, None, false))
            .unwrap_err();
        assert_eq!(
            error.code(),
            ErrorCode::NamingRulesDiffer,
            "a record against none"
        );
        world.source.rules.remove(&MID);
        assert!(
            comparer(&world, LIMITS)
                .compare(&ask(None, None, false))
                .is_ok()
        );
    }

    #[test]
    fn a_scan_that_retention_removes_while_reading_is_reported() {
        let world = world();
        let mut world = world;
        world.index.vanish_after = Some(1);
        let error = comparer(&world, LIMITS)
            .compare(&ask(None, None, false))
            .unwrap_err();
        assert_eq!(error.code(), ErrorCode::SnapshotNotFound);
    }

    #[test]
    fn usages_are_adapted_when_the_symbol_around_them_is_touched() {
        let answer = comparer(&world(), LIMITS)
            .compare(&ask(None, None, true))
            .unwrap();
        let impact = answer.impact.unwrap();
        let subjects: Vec<&str> = impact
            .symbols
            .items
            .iter()
            .map(|one| one.subject.symbol.qualified_name.as_str())
            .collect();
        assert_eq!(
            subjects,
            vec!["App.Gone", "App.Sig"],
            "content changes have none"
        );
        let gone = &impact.symbols.items[0];
        let status: Vec<UsageStatus> = gone.usages.items.iter().map(|usage| usage.status).collect();
        assert_eq!(status, vec![UsageStatus::NotTouched, UsageStatus::Adapted]);
        assert_eq!(gone.not_touched(), 1);
        let sig = &impact.symbols.items[1];
        assert_eq!(sig.usages.total, 3);
        assert_eq!(sig.not_touched(), 2);
    }

    /// A function that moved to another name is paired by name and shape (ADR 0225): the usage
    /// whose holder uses it in the target scan too is adapted, the other one stays open.
    #[test]
    fn a_usage_that_finds_the_moved_symbol_in_the_target_is_adapted() {
        let mut world = world();
        let function = |id: u64, name: &str| SymbolFact {
            kind: SymbolKind::Function,
            ..fact(id, name, "void Moved()", "m")
        };
        world
            .source
            .facts
            .get_mut(&MID)
            .unwrap()
            .push(function(6, "Old.Moved"));
        world
            .source
            .facts
            .get_mut(&NEW)
            .unwrap()
            .push(function(17, "New.Moved"));
        world
            .usages
            .of
            .insert(6, vec![(4, "src/c.cs"), (9, "src/z.cs")]);
        world.usages.of.insert(17, vec![(4, "src/c.cs")]);
        let answer = comparer(&world, LIMITS)
            .compare(&ask(None, None, true))
            .unwrap();
        let impact = answer.impact.unwrap();
        let moved = impact
            .symbols
            .items
            .iter()
            .find(|one| one.subject.symbol.qualified_name.as_str() == "Old.Moved")
            .expect("the move is an impact subject");
        let status: Vec<UsageStatus> = moved.usages.items.iter().map(|u| u.status).collect();
        assert_eq!(status, vec![UsageStatus::Adapted, UsageStatus::NotTouched]);
        assert!(answer.moved.items.iter().any(|one| one.by_shape));
    }

    /// With several targets a moved symbol is looked up in the target snapshot it comes from
    /// (ADR 0278): `New.Moved` is only in `MID`, so its usages are read there.
    #[test]
    fn a_moved_symbol_of_an_older_target_is_read_in_the_snapshot_it_comes_from() {
        let mut world = world();
        let function = |id: u64, name: &str| SymbolFact {
            kind: SymbolKind::Function,
            ..fact(id, name, "void Moved()", "m")
        };
        for (snapshot, moved) in [
            (OLD, function(6, "Old.Moved")),
            (MID, function(17, "New.Moved")),
        ] {
            world.source.facts.get_mut(&snapshot).unwrap().push(moved);
        }
        world
            .usages
            .of
            .insert(6, vec![(4, "src/c.cs"), (9, "src/z.cs")]);
        world.usages.of.insert(17, vec![(4, "src/c.cs")]);
        let mut request = ask(Some(OLD), Some(NEW), true);
        request.more_targets = vec![MID];
        let answer = comparer(&world, LIMITS).compare(&request).unwrap();
        let impact = answer
            .impact
            .expect("the usages are read with several targets");
        let moved = impact
            .symbols
            .items
            .iter()
            .find(|one| one.subject.symbol.qualified_name.as_str() == "Old.Moved")
            .expect("the move is an impact subject");
        let status: Vec<UsageStatus> = moved.usages.items.iter().map(|u| u.status).collect();
        assert_eq!(status, vec![UsageStatus::Adapted, UsageStatus::NotTouched]);
        let asked = world.usages.asked.lock().unwrap().clone();
        assert!(
            asked
                .iter()
                .any(|(snapshot, symbol, _)| (*snapshot, *symbol) == (MID, 17))
        );
    }

    /// The rule `orders` links the TypeScript callers 6 and 5 to the provider 2 (`App.Sig`).
    struct Linked;

    impl BridgeSource for Linked {
        fn view_of(&self, _: ProjectId, _: SnapshotId) -> Result<BridgeView, CodedError> {
            let side = BridgeSide::default();
            let rule = BridgeRule {
                name: "orders".to_owned(),
                kind: BridgeKind::Route,
                contract: "GET /orders".to_owned(),
                provider: side.clone(),
                consumer: side,
                reason: None,
            };
            let link = |from| BridgeLink {
                rule: "orders".to_owned(),
                from: SymbolId::new(from),
                to: SymbolId::new(2),
            };
            Ok(BridgeView {
                bridges: Bridges {
                    max_links: 500,
                    rule: vec![rule],
                },
                outcomes: Arc::new(vec![RuleOutcome::Linked(vec![link(6), link(5)])]),
            })
        }
    }

    fn detail_of(id: u64, name: &str, path: &str) -> SymbolDetail {
        let at = |line| Position { line, column: 0 };
        SymbolDetail {
            symbol: Symbol {
                is_test: false,
                is_entry: false,
                min_arguments: None,
                max_arguments: None,
                form: codeskimr_domain::CallForm::Member,
                return_type: None,
                type_parameters: None,
                id: SymbolId::new(id),
                file: FileId::new(1),
                kind: SymbolKind::Function,
                name: SymbolName::new(name).unwrap(),
                qualified_name: QualifiedName::new(name).unwrap(),
                parent: None,
                visibility: None,
                is_static: false,
                span: Span::new(at(0), at(1)).unwrap(),
                signature: None,
                doc: None,
                origin: SymbolOrigin::Syntax,
            },
            path: RelativePath::new(path).unwrap(),
            language: codeskimr_domain::LanguageId::new("typescript").unwrap(),
            members: Vec::new(),
            metrics: Vec::new(),
            same_name: 0,
        }
    }

    /// The distance below the start of the holder tells the code view where to mark, whatever line
    /// the holder stands on in the newest scan.
    #[test]
    fn a_usage_knows_how_far_below_the_start_of_its_holder_it_lies() {
        let mut world = world();
        let mut holder = detail_of(4, "App.Caller", "src/c.cs");
        holder.symbol.span = Span::new(
            Position { line: 0, column: 0 },
            Position { line: 9, column: 0 },
        )
        .unwrap();
        world.index.details.insert(4, holder);
        let answer = comparer(&world, LIMITS)
            .compare(&ask(None, None, true))
            .unwrap();
        let gone = &answer.impact.unwrap().symbols.items[0];
        let places: Vec<Option<u32>> = gone.usages.items.iter().map(|u| u.line_in_holder).collect();
        assert_eq!(
            places,
            vec![Some(0), None],
            "the holder that could not be read has none"
        );
    }

    #[test]
    fn consumers_over_a_bridge_are_listed_and_counted_apart() {
        let mut world = world();
        world.bridges = Arc::new(Linked);
        world
            .index
            .details
            .insert(6, detail_of(6, "loadOrders", "web/api.ts"));
        world
            .index
            .details
            .insert(5, detail_of(5, "App.Adapter", "src/d.cs"));
        let answer = comparer(&world, LIMITS)
            .compare(&ask(None, None, true))
            .unwrap();
        let impact = answer.impact.unwrap();
        let sig = &impact.symbols.items[1];
        let status: Vec<UsageStatus> = sig.bridged.items.iter().map(|usage| usage.status).collect();
        assert_eq!(status, vec![UsageStatus::NotTouched, UsageStatus::Adapted]);
        assert_eq!(sig.not_touched_bridged(), 1);
        assert_eq!(sig.bridged.items[0].consumer.rule, "orders");
        assert_eq!(
            sig.not_touched(),
            2,
            "the open places of the scan do not count the bridge"
        );
        let gone = &impact.symbols.items[0];
        assert!(
            gone.bridged.items.is_empty(),
            "a rule links only its own symbols"
        );
    }

    #[test]
    fn a_symbol_with_only_an_open_bridge_use_stays_in_only_open() {
        let mut world = world();
        world.usages.of.clear();
        world.bridges = Arc::new(Linked);
        world
            .index
            .details
            .insert(6, detail_of(6, "loadOrders", "web/api.ts"));
        let mut request = ask(None, None, true);
        request.filter.only_open = true;
        let answer = comparer(&world, LIMITS).compare(&request).unwrap();
        let impact = answer.impact.unwrap();
        let names: Vec<&str> = impact
            .symbols
            .items
            .iter()
            .map(|one| one.subject.symbol.qualified_name.as_str())
            .collect();
        assert_eq!(names, vec!["App.Sig"]);
    }

    #[test]
    fn open_places_that_are_only_probable_are_counted_apart() {
        let mut world = world();
        world.usages.probable.push(4);
        let answer = comparer(&world, LIMITS)
            .compare(&ask(None, None, true))
            .unwrap();
        let impact = answer.impact.unwrap();
        let gone = &impact.symbols.items[0];
        assert_eq!((gone.not_touched(), gone.not_touched_probable()), (1, 1));
        let sig = &impact.symbols.items[1];
        assert_eq!(
            (sig.not_touched(), sig.not_touched_probable()),
            (2, 2),
            "both open places of Sig sit in the probable holder; the adapted one does not count"
        );
    }

    #[test]
    fn the_usages_are_read_in_the_base_scan_one_step_deep() {
        let world = world();
        comparer(&world, LIMITS)
            .compare(&ask(Some(MID), Some(NEW), true))
            .unwrap();
        let asked = world.usages.asked.lock().unwrap().clone();
        assert_eq!(
            asked,
            vec![(MID, 1, 1), (MID, 2, 1), (MID, 5, 1), (MID, 3, 1)],
            "the symbols of the impact first, then those whose content alone changed"
        );
    }

    #[test]
    fn a_content_change_alone_has_a_usage_count_and_no_checklist() {
        let answer = comparer(&world(), LIMITS)
            .compare(&ask(Some(MID), Some(NEW), true))
            .unwrap();
        let impact = answer.impact.unwrap();
        assert_eq!(impact.content_usages.len(), 2);
        assert!(
            impact
                .symbols
                .items
                .iter()
                .all(|one| !impact.content_usages.contains_key(&one.subject.symbol.id)),
            "a symbol with a checklist has no separate count"
        );
    }

    #[test]
    fn a_window_lists_the_next_entries_and_fewer_usages() {
        let first = comparer(&world(), LIMITS)
            .compare(&ask(None, None, true))
            .unwrap();
        let window = ListWindow {
            offset: 1,
            limit: 1,
            usages: 1,
        };
        let second = comparer(&world(), LIMITS)
            .compare(&ComparisonRequest {
                window: Some(window),
                ..ask(None, None, true)
            })
            .unwrap();
        assert_eq!(second.changed.total, first.changed.total);
        assert_eq!(second.changed.items.len(), 1);
        assert_eq!(second.changed.items[0], first.changed.items[1]);
        let impact = second.impact.unwrap();
        let all = first.impact.unwrap();
        assert_eq!(impact.symbols.total, all.symbols.total);
        assert_eq!(impact.symbols.items.len(), 1);
        assert_eq!(
            impact.symbols.items[0].subject,
            all.symbols.items[1].subject
        );
        assert_eq!(impact.symbols.items[0].usages.items.len(), 1);
    }

    #[test]
    fn the_lists_say_when_they_are_cut() {
        let limits = CompareLimits {
            max_symbols: 1,
            max_usages: 1,
            risk: RISK,
        };
        let answer = comparer(&world(), limits)
            .compare(&ask(None, None, true))
            .unwrap();
        assert_eq!(answer.changed.total, 3);
        assert_eq!(answer.changed.items.len(), 1);
        assert!(answer.changed.is_cut() && answer.is_cut());
        let impact = answer.impact.unwrap();
        assert_eq!((impact.symbols.total, impact.symbols.items.len()), (2, 1));
        let gone = &impact.symbols.items[0];
        assert_eq!((gone.usages.total, gone.usages.items.len()), (2, 1));
    }

    fn sorted(column: ChangeColumn, descending: bool) -> ComparisonRequest {
        ComparisonRequest {
            sort: Some(ChangeSort { column, descending }),
            ..ask(None, None, true)
        }
    }

    #[test]
    fn a_sort_reaches_the_symbols_beyond_the_cut_of_the_list() {
        let all = comparer(&world(), LIMITS)
            .compare(&ask(None, None, true))
            .unwrap();
        let mut keys: Vec<String> = all
            .changed
            .items
            .iter()
            .map(|matched| matched.target.qualified_name.as_str().to_lowercase())
            .collect();
        keys.sort();
        let limits = CompareLimits {
            max_symbols: 1,
            max_usages: 10,
            risk: RISK,
        };
        let first = |descending| {
            comparer(&world(), limits)
                .compare(&sorted(ChangeColumn::Symbol, descending))
                .unwrap()
        };
        let (up, down) = (first(false), first(true));
        assert_eq!(up.changed.total, all.changed.total);
        assert_eq!(up.changed.items.len(), 1);
        let name = |answer: &codeskimr_application::compare::ScanComparison| {
            answer.changed.items[0]
                .target
                .qualified_name
                .as_str()
                .to_lowercase()
        };
        assert_eq!(&name(&up), keys.first().unwrap());
        assert_eq!(&name(&down), keys.last().unwrap());
    }

    #[test]
    fn a_sort_by_the_usages_reads_every_symbol_before_the_cut() {
        let limits = CompareLimits {
            max_symbols: 1,
            max_usages: 10,
            risk: RISK,
        };
        let top = |descending| {
            let answer = comparer(&world(), limits)
                .compare(&sorted(ChangeColumn::Usages, descending))
                .unwrap();
            let impact = answer.impact.unwrap();
            (impact.symbols.total, impact.symbols.items[0].usages.total)
        };
        let (total, most) = top(true);
        let (_, least) = top(false);
        assert_eq!(total, 2);
        assert!(most >= least);
    }

    #[test]
    fn an_unknown_column_of_the_sort_is_api_101() {
        let error = codeskimr_application::compare::change_sort("nonsense", false).unwrap_err();
        assert_eq!(error.code(), codeskimr_codes::ErrorCode::RequestInvalid);
        assert!(codeskimr_application::compare::change_sort("owner", true).is_ok());
    }

    fn filtered(filter: ChangeFilter) -> ComparisonRequest {
        ComparisonRequest {
            filter,
            ..ask(None, None, true)
        }
    }

    #[test]
    fn a_filter_finds_a_symbol_beyond_the_cut_of_the_list() {
        let limits = CompareLimits {
            max_symbols: 1,
            max_usages: 10,
            risk: RISK,
        };
        let by_name = |name: &str| {
            filtered(ChangeFilter {
                name: name.to_owned(),
                ..ChangeFilter::default()
            })
        };
        let answer = comparer(&world(), limits)
            .compare(&by_name("adapter"))
            .unwrap();
        assert_eq!(answer.changed.total, 1);
        assert_eq!(
            answer.changed.items[0].target.qualified_name.as_str(),
            "App.Adapter"
        );
        assert!(!answer.changed.is_cut());
        assert_eq!(answer.added.total, 0);
        assert_eq!(answer.removed.total, 0);
    }

    #[test]
    fn a_filter_does_not_change_which_usages_count_as_adapted() {
        let answer = comparer(&world(), LIMITS)
            .compare(&filtered(ChangeFilter {
                name: "gone".to_owned(),
                ..ChangeFilter::default()
            }))
            .unwrap();
        let impact = answer.impact.unwrap();
        assert_eq!(impact.symbols.total, 1);
        let status: Vec<UsageStatus> = impact.symbols.items[0]
            .usages
            .items
            .iter()
            .map(|usage| usage.status)
            .collect();
        assert_eq!(status, vec![UsageStatus::NotTouched, UsageStatus::Adapted]);
    }

    #[test]
    fn only_open_counts_the_symbols_that_stay_before_the_cut() {
        let limits = CompareLimits {
            max_symbols: 1,
            max_usages: 10,
            risk: RISK,
        };
        let world = world();
        let answer = comparer(&world, limits)
            .compare(&filtered(ChangeFilter {
                only_open: true,
                ..ChangeFilter::default()
            }))
            .unwrap();
        let impact = answer.impact.unwrap();
        assert_eq!((impact.symbols.total, impact.symbols.items.len()), (2, 1));
        let asked = world.usages.asked.lock().unwrap().len();
        assert_eq!(
            asked, 3,
            "every symbol is read to know which stay, and the one whose content alone changed is counted"
        );
    }

    #[test]
    fn new_layer_violations_and_cycles_are_those_the_base_did_not_have() {
        let answer = comparer(&world(), LIMITS)
            .compare(&ask(None, None, false))
            .unwrap();
        assert_eq!(answer.layers.new_violations.len(), 1);
        assert_eq!(answer.layers.new_violations[0].from.as_str(), "Domain");
        assert_eq!(answer.layers.new_cycles.len(), 1);
        let reverse = comparer(&world(), LIMITS).compare(&ask(Some(MID), Some(OLD), false));
        assert!(reverse.is_err(), "older as target is refused");
        let mut same = world();
        same.index.edges.insert(MID, same.index.edges[&NEW].clone());
        let answer = comparer(&same, LIMITS)
            .compare(&ask(None, None, false))
            .unwrap();
        assert!(answer.layers.new_violations.is_empty() && answer.layers.new_cycles.is_empty());
    }

    #[test]
    fn critical_symbols_are_named_when_a_change_touches_them() {
        let world = world();
        world
            .annotations
            .critical(SymbolKind::Method, "App.Gone", &[]);
        world
            .annotations
            .critical(SymbolKind::Method, "App.Body", &[]);
        world
            .annotations
            .critical(SymbolKind::Method, "App.Caller", &[]);
        let answer = comparer(&world, LIMITS)
            .compare(&ask(None, None, false))
            .unwrap();
        let named: Vec<(&str, CriticalOutcome)> = answer
            .critical
            .iter()
            .map(|change| (change.name.as_str(), change.outcome))
            .collect();
        assert_eq!(
            named,
            vec![
                ("App.Gone", CriticalOutcome::Removed),
                ("App.Body", CriticalOutcome::Changed)
            ]
        );
    }

    fn level_of<'a>(
        answer: &'a codeskimr_application::compare::ScanComparison,
        name: &str,
    ) -> &'a codeskimr_application::compare::RiskedSymbol {
        let found = answer
            .risk
            .iter()
            .find(|one| one.symbol.qualified_name.as_str() == name);
        found.expect("the symbol is listed")
    }

    #[test]
    fn a_broken_interface_with_open_usages_is_high_and_a_content_change_is_routine() {
        let answer = comparer(&world(), LIMITS)
            .compare(&ask(None, None, true))
            .unwrap();
        let gone = level_of(&answer, "App.Gone");
        assert_eq!(gone.assessment.level, RiskLevel::High);
        assert!(matches!(
            gone.assessment.reasons[0],
            RiskReason::OpenUsages { open: 1 }
        ));
        assert_eq!(
            level_of(&answer, "App.Sig").assessment.level,
            RiskLevel::High
        );
        assert_eq!(
            level_of(&answer, "App.Body").assessment.level,
            RiskLevel::Routine
        );
    }

    #[test]
    fn a_critical_mark_makes_a_symbol_high_even_without_the_usages() {
        let world = world();
        world
            .annotations
            .critical(SymbolKind::Method, "App.Body", &[]);
        let answer = comparer(&world, LIMITS)
            .compare(&ask(None, None, false))
            .unwrap();
        let body = level_of(&answer, "App.Body");
        assert_eq!(body.assessment.level, RiskLevel::High);
        assert_eq!(body.assessment.reasons, vec![RiskReason::Critical]);
        assert_eq!(
            level_of(&answer, "App.Gone").assessment.level,
            RiskLevel::Routine,
            "without the usages nothing is known to be open"
        );
    }

    /// The files that are named hot, whatever the project.
    struct HotPaths(&'static [&'static str]);

    impl HotFiles for HotPaths {
        fn hot_paths(&self, _: ProjectId) -> Result<HashSet<String>, CodedError> {
            Ok(self.0.iter().map(|path| (*path).to_owned()).collect())
        }
    }

    #[test]
    fn a_symbol_in_a_hot_file_has_the_reason_hotspot_and_others_do_not() {
        let mut world = world();
        world.hot = Arc::new(HotPaths(&["src/a.cs"]));
        let answer = comparer(&world, LIMITS)
            .compare(&ask(None, None, false))
            .unwrap();
        assert!(
            level_of(&answer, "App.Body")
                .assessment
                .reasons
                .contains(&RiskReason::Hotspot)
        );
        world.hot = Arc::new(HotPaths(&["src/other.cs"]));
        let calm = comparer(&world, LIMITS)
            .compare(&ask(None, None, false))
            .unwrap();
        assert_eq!(level_of(&calm, "App.Body").assessment.reasons, Vec::new());
    }

    fn body_metric(cc: f64) -> MetricFact {
        MetricFact {
            signature: Some("void Body()".to_owned()),
            ..metric_fact("App.Body", "src/a.cs", cc, 70.0)
        }
    }

    #[test]
    fn a_changed_symbol_that_got_more_complex_has_the_reason_complexity() {
        let mut world = world();
        for (snapshot, cc) in [(MID, 3.0), (NEW, 9.0)] {
            world.source.metrics.insert(snapshot, vec![body_metric(cc)]);
        }
        let answer = comparer(&world, LIMITS)
            .compare(&ask(None, None, false))
            .unwrap();
        assert_eq!(
            level_of(&answer, "App.Body").assessment.reasons,
            vec![RiskReason::Complexity]
        );
        world.source.metrics.insert(NEW, vec![body_metric(3.0)]);
        let calm = comparer(&world, LIMITS)
            .compare(&ask(None, None, false))
            .unwrap();
        assert_eq!(level_of(&calm, "App.Body").assessment.reasons, Vec::new());
    }

    /// The symbols of the target snapshot that the counted reach does not reach, whatever the
    /// project; the number of reads is counted.
    struct Unreached(Option<&'static [u64]>, Arc<Mutex<u32>>);

    impl UnreachedSymbols for Unreached {
        fn unreached(&self, _: SnapshotId) -> Result<Option<HashSet<SymbolId>>, CodedError> {
            *self.1.lock().unwrap_or_else(PoisonError::into_inner) += 1;
            Ok(self
                .0
                .map(|ids| ids.iter().map(|id| SymbolId::new(*id)).collect()))
        }
    }

    /// The reason of `App.Body` (id 13 in the target) with `reach` as the counted reach.
    fn reasons_of_body(reach: Option<&'static [u64]>, reads: &Arc<Mutex<u32>>) -> Vec<RiskReason> {
        let mut world = world();
        world.reach = Arc::new(Unreached(reach, reads.clone()));
        let answer = comparer(&world, LIMITS)
            .compare(&ask(None, None, false))
            .unwrap();
        level_of(&answer, "App.Body").assessment.reasons.clone()
    }

    #[test]
    fn a_changed_symbol_that_no_test_reaches_has_the_reason_untested() {
        let reads = Arc::new(Mutex::new(0));
        assert_eq!(
            reasons_of_body(Some(&[13]), &reads),
            vec![RiskReason::Untested]
        );
        assert_eq!(reasons_of_body(Some(&[99]), &reads), Vec::new());
    }

    #[test]
    fn a_symbol_that_only_an_older_target_has_is_not_untested_by_the_id_of_another_symbol() {
        let mut world = world();
        world.reach = Arc::new(Unreached(Some(&[13]), Arc::default()));
        world
            .source
            .facts
            .get_mut(&MID)
            .unwrap()
            .push(fact(13, "App.Only", "void Only()", "o"));
        let mut request = ask(Some(OLD), Some(NEW), false);
        request.more_targets = vec![MID];
        let answer = comparer(&world, LIMITS).compare(&request).unwrap();
        assert_eq!(
            level_of(&answer, "App.Only").assessment.reasons,
            Vec::new(),
            "id 13 is App.Body in the newest target"
        );
        assert!(
            level_of(&answer, "App.Body")
                .assessment
                .reasons
                .contains(&RiskReason::Untested)
        );
    }

    #[test]
    fn a_reach_that_was_not_counted_makes_no_symbol_untested() {
        assert_eq!(reasons_of_body(None, &Arc::new(Mutex::new(0))), Vec::new());
    }

    #[test]
    fn the_reach_is_read_once_for_all_pages_of_the_same_newest_target() {
        let reads = Arc::new(Mutex::new(0));
        let mut world = world();
        world.reach = Arc::new(Unreached(Some(&[13]), reads.clone()));
        let comparer = comparer(&world, LIMITS);
        for _ in 0..3 {
            comparer.compare(&ask(None, None, false)).unwrap();
        }
        assert_eq!(*reads.lock().unwrap(), 1);
    }

    #[test]
    fn a_changed_symbol_that_refers_over_a_new_violation_has_the_reason_layer_break() {
        let mut world = world();
        world.index.breakers = vec![13];
        let answer = comparer(&world, LIMITS)
            .compare(&ask(None, None, false))
            .unwrap();
        let body = level_of(&answer, "App.Body");
        assert!(body.assessment.reasons.contains(&RiskReason::LayerBreak));
        assert_eq!(body.assessment.level, RiskLevel::High);
        world.index.breakers = vec![99];
        let other = comparer(&world, LIMITS)
            .compare(&ask(None, None, false))
            .unwrap();
        let reasons = &level_of(&other, "App.Body").assessment.reasons;
        assert!(!reasons.contains(&RiskReason::LayerBreak));
    }

    #[test]
    fn without_a_new_pair_of_layers_nothing_is_read_and_no_symbol_breaks_layers() {
        let mut world = world();
        world.index.breakers = vec![13];
        world
            .index
            .edges
            .insert(MID, world.index.edges[&NEW].clone());
        let answer = comparer(&world, LIMITS)
            .compare(&ask(None, None, false))
            .unwrap();
        let reasons = &level_of(&answer, "App.Body").assessment.reasons;
        assert!(!reasons.contains(&RiskReason::LayerBreak));
        assert_eq!(*world.index.breaker_reads.lock().unwrap(), 0);
    }

    #[test]
    fn the_layer_breakers_are_read_once_for_all_pages_of_the_same_newest_target() {
        let mut world = world();
        world.index.breakers = vec![13];
        let comparer = comparer(&world, LIMITS);
        for _ in 0..3 {
            comparer.compare(&ask(None, None, false)).unwrap();
        }
        assert_eq!(*world.index.breaker_reads.lock().unwrap(), 1);
    }

    #[test]
    fn the_layer_breakers_are_asked_about_the_listed_symbols_once_each_in_order() {
        let mut world = world();
        world.index.breakers = vec![13];
        comparer(&world, LIMITS)
            .compare(&ask(None, None, false))
            .unwrap();
        let asked = world.index.breaker_asked.lock().unwrap();
        assert_eq!(asked.len(), 1);
        let mut sorted = asked[0].clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(asked[0], sorted, "sorted, each symbol once");
        assert!(asked[0].contains(&13), "the listed symbol App.Body");
    }

    /// The stored places of the findings by snapshot; a snapshot that is not in the map was not
    /// checked. The number of reads is counted.
    struct Findings(
        HashMap<SnapshotId, Vec<(&'static str, &'static str)>>,
        Arc<Mutex<u32>>,
    );

    impl NewFindings for Findings {
        fn places(
            &self,
            snapshot: SnapshotId,
        ) -> Result<Option<HashSet<FindingPlace>>, CodedError> {
            *self.1.lock().unwrap_or_else(PoisonError::into_inner) += 1;
            Ok(self.0.get(&snapshot).map(|places| {
                places
                    .iter()
                    .map(|(path, name)| FindingPlace {
                        path: (*path).to_owned(),
                        name: (*name).to_owned(),
                    })
                    .collect()
            }))
        }
    }

    /// The comparison of the middle snapshot with the newest, `App.Body` being in `src/a.cs`.
    fn answer_with_findings(
        before: Option<&[(&'static str, &'static str)]>,
        after: Option<&[(&'static str, &'static str)]>,
        reads: &Arc<Mutex<u32>>,
    ) -> codeskimr_application::compare::ScanComparison {
        let mut stored = HashMap::new();
        for (snapshot, places) in [(MID, before), (NEW, after)] {
            if let Some(places) = places {
                stored.insert(snapshot, places.to_vec());
            }
        }
        let mut world = world();
        world.findings = Arc::new(Findings(stored, reads.clone()));
        comparer(&world, LIMITS)
            .compare(&ask(None, None, false))
            .unwrap()
    }

    const BODY: (&str, &str) = ("src/a.cs", "Body");

    #[test]
    fn a_changed_symbol_with_a_finding_that_the_base_did_not_have_has_the_reason_new_finding() {
        let answer = answer_with_findings(Some(&[]), Some(&[BODY]), &Arc::default());
        assert!(answer.new_finding_checked);
        let reasons = &level_of(&answer, "App.Body").assessment.reasons;
        assert!(reasons.contains(&RiskReason::NewFinding));
    }

    #[test]
    fn a_finding_that_the_base_had_too_is_not_new() {
        let answer = answer_with_findings(Some(&[BODY]), Some(&[BODY]), &Arc::default());
        assert!(answer.new_finding_checked);
        let reasons = &level_of(&answer, "App.Body").assessment.reasons;
        assert!(!reasons.contains(&RiskReason::NewFinding));
    }

    #[test]
    fn a_finding_in_another_file_does_not_count_for_the_symbol() {
        let other = [("src/other.cs", "Body")];
        let answer = answer_with_findings(Some(&[]), Some(&other), &Arc::default());
        let reasons = &level_of(&answer, "App.Body").assessment.reasons;
        assert!(!reasons.contains(&RiskReason::NewFinding));
    }

    #[test]
    fn a_snapshot_that_was_not_checked_gives_no_reason_and_says_so() {
        for (before, after) in [
            (None, Some(&[BODY][..])),
            (Some(&[][..]), None),
            (None, None),
        ] {
            let answer = answer_with_findings(before, after, &Arc::default());
            assert!(!answer.new_finding_checked);
            let reasons = &level_of(&answer, "App.Body").assessment.reasons;
            assert!(!reasons.contains(&RiskReason::NewFinding));
        }
    }

    #[test]
    fn the_findings_are_read_once_for_all_pages_of_the_same_pair() {
        let reads = Arc::new(Mutex::new(0));
        let mut stored = HashMap::new();
        stored.insert(MID, vec![]);
        stored.insert(NEW, vec![BODY]);
        let mut world = world();
        world.findings = Arc::new(Findings(stored, reads.clone()));
        let comparer = comparer(&world, LIMITS);
        for _ in 0..3 {
            comparer.compare(&ask(None, None, false)).unwrap();
        }
        assert_eq!(*reads.lock().unwrap(), 2, "base and target, once");
    }

    /// Counts how often the hot files are read.
    struct CountedHot(Arc<Mutex<u32>>);

    impl HotFiles for CountedHot {
        fn hot_paths(&self, _: ProjectId) -> Result<HashSet<String>, CodedError> {
            *self.0.lock().unwrap_or_else(PoisonError::into_inner) += 1;
            Ok(HashSet::new())
        }
    }

    #[test]
    fn the_hot_files_are_read_once_for_all_comparisons_of_the_same_newest_snapshot() {
        let reads = Arc::new(Mutex::new(0));
        let mut world = world();
        world.hot = Arc::new(CountedHot(reads.clone()));
        let comparer = comparer(&world, LIMITS);
        for _ in 0..3 {
            comparer.compare(&ask(None, None, false)).unwrap();
        }
        assert_eq!(*reads.lock().unwrap(), 1);
    }

    /// Compares the pair of the fixed scans for `project`.
    fn compare_for(comparer: &ScanComparer, project: ProjectId) {
        let request = ComparisonRequest {
            project,
            ..ask(Some(MID), Some(NEW), false)
        };
        comparer.compare(&request).unwrap();
    }

    #[test]
    fn a_new_snapshot_makes_the_hot_files_be_read_again() {
        let reads = Arc::new(Mutex::new(0));
        let mut world = world();
        world.hot = Arc::new(CountedHot(reads.clone()));
        let comparer = comparer(&world, LIMITS);
        compare_for(&comparer, PROJECT);
        compare_for(&comparer, PROJECT);
        assert_eq!(*reads.lock().unwrap(), 1);
        *world
            .index
            .written_later
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(entry(SnapshotId::new(40)));
        compare_for(&comparer, PROJECT);
        assert_eq!(*reads.lock().unwrap(), 2, "read again for the new snapshot");
        compare_for(&comparer, PROJECT);
        assert_eq!(*reads.lock().unwrap(), 2, "and kept for the one after");
    }

    #[test]
    fn another_project_makes_the_hot_files_be_read_again() {
        let reads = Arc::new(Mutex::new(0));
        let mut world = world();
        world.hot = Arc::new(CountedHot(reads.clone()));
        let comparer = comparer(&world, LIMITS);
        let other = ProjectId::new(PROJECT.get() + 1);
        compare_for(&comparer, PROJECT);
        compare_for(&comparer, other);
        assert_eq!(*reads.lock().unwrap(), 2);
        compare_for(&comparer, other);
        assert_eq!(*reads.lock().unwrap(), 2, "the held project is kept");
    }

    #[test]
    fn a_critical_mark_of_another_overload_does_not_count() {
        let world = world();
        world
            .annotations
            .critical(SymbolKind::Method, "App.Body", &["string"]);
        let answer = comparer(&world, LIMITS)
            .compare(&ask(None, None, false))
            .unwrap();
        assert_eq!(
            level_of(&answer, "App.Body").assessment.level,
            RiskLevel::Routine
        );
    }

    #[test]
    fn many_callers_are_a_reason_from_the_threshold_and_the_usages_are_marked_read() {
        let limits = CompareLimits {
            risk: RiskRules {
                many_callers: 3,
                soft_for_medium: 2,
            },
            ..LIMITS
        };
        let answer = comparer(&world(), limits)
            .compare(&ask(None, None, true))
            .unwrap();
        let sig = level_of(&answer, "App.Sig");
        assert!(sig.usages_read);
        assert!(
            sig.assessment
                .reasons
                .iter()
                .any(|reason| matches!(reason, RiskReason::ManyCallers { callers: 3 }))
        );
    }

    #[test]
    fn without_the_impact_a_broken_interface_says_its_usages_were_not_read() {
        let answer = comparer(&world(), LIMITS)
            .compare(&ask(None, None, false))
            .unwrap();
        assert!(!level_of(&answer, "App.Gone").usages_read);
        assert!(level_of(&answer, "App.Body").usages_read);
    }

    #[test]
    fn every_listed_symbol_has_a_level_in_the_order_of_the_lists() {
        let answer = comparer(&world(), LIMITS)
            .compare(&ask(None, None, true))
            .unwrap();
        let listed = answer.added.items.len()
            + answer.removed.items.len()
            + answer.changed.items.len()
            + answer.moved.items.len();
        assert_eq!(answer.risk.len(), listed);
        let causes: Vec<RiskCause> = answer.risk.iter().map(|one| one.cause).collect();
        let mut sorted = causes.clone();
        sorted.sort();
        assert_eq!(causes, sorted, "added, removed, changed, moved");
    }

    fn metric_fact(name: &str, path: &str, cc: f64, mi: f64) -> MetricFact {
        MetricFact {
            kind: SymbolKind::Method,
            qualified_name: QualifiedName::new(name).unwrap(),
            signature: Some("()".to_owned()),
            path: RelativePath::new(path).unwrap(),
            values: MetricValues {
                cc: Some(cc),
                mi: Some(mi),
                ..MetricValues::default()
            },
        }
    }

    fn metrics_world() -> World {
        let mut world = world();
        world.source.metrics.insert(
            MID,
            vec![
                metric_fact("App.Slow", "src/a.cs", 6.0, 71.0),
                metric_fact("App.Fast", "src/b.cs", 18.0, 49.0),
                metric_fact("App.Same", "src/c.cs", 3.0, 80.0),
                metric_fact("App.Test", "tests/t.cs", 3.0, 80.0),
            ],
        );
        world.source.metrics.insert(
            NEW,
            vec![
                metric_fact("App.Slow", "src/a.cs", 14.0, 58.0),
                metric_fact("App.Fast", "src/b.cs", 9.0, 61.0),
                metric_fact("App.Same", "src/c.cs", 3.0, 80.0),
                metric_fact("App.Test", "tests/t.cs", 30.0, 10.0),
            ],
        );
        world
    }

    fn metrics_request(include_tests: bool) -> MetricsRequest {
        MetricsRequest {
            more_targets: Vec::new(),
            project: PROJECT,
            base: None,
            target: None,
            level: MetricLevel::Member,
            include_tests,
            only: Vec::new(),
            sort: MetricSorts::default(),
        }
    }

    fn named(list: &[codeskimr_domain::MetricChange]) -> Vec<&str> {
        list.iter()
            .map(|change| change.target.qualified_name.as_str())
            .collect()
    }

    #[test]
    fn the_metric_lists_hold_what_got_worse_and_what_got_better() {
        let answer = comparer(&metrics_world(), LIMITS)
            .compare_metrics(&metrics_request(false))
            .unwrap();
        assert_eq!((answer.base.snapshot, answer.target.snapshot), (MID, NEW));
        assert_eq!(named(&answer.worse.items), vec!["App.Slow"]);
        assert_eq!(named(&answer.better.items), vec!["App.Fast"]);
        assert_eq!(answer.looked_at, 3, "the test file is left out");
    }

    #[test]
    fn several_targets_are_measured_as_one_combined_state() {
        let mut world = world();
        let facts = |list: &[(&str, f64, f64)]| -> Vec<MetricFact> {
            list.iter()
                .map(|(name, cc, mi)| metric_fact(name, "src/a.cs", *cc, *mi))
                .collect()
        };
        world.source.metrics.insert(
            OLD,
            facts(&[("App.Slow", 6.0, 71.0), ("App.Dropped", 5.0, 70.0)]),
        );
        world
            .source
            .metrics
            .insert(MID, facts(&[("App.Dropped", 20.0, 40.0)]));
        world
            .source
            .metrics
            .insert(NEW, facts(&[("App.Slow", 14.0, 58.0)]));
        let request = MetricsRequest {
            base: Some(OLD),
            target: Some(NEW),
            more_targets: vec![MID],
            ..metrics_request(false)
        };
        let answer = comparer(&world, LIMITS).compare_metrics(&request).unwrap();
        let mut worse = named(&answer.worse.items);
        worse.sort_unstable();
        worse.dedup();
        assert_eq!(worse, vec!["App.Dropped", "App.Slow"]);
        assert_eq!(answer.target.snapshot, NEW);
        assert_eq!(answer.looked_at, 2);
    }

    #[test]
    fn the_wire_request_hands_the_further_targets_on() {
        use codeskimr_application::compare::{MetricsWanted, metrics_request};
        let more = [MID];
        let wanted = MetricsWanted {
            more_targets: &more,
            ..MetricsWanted::default()
        };
        let request = metrics_request(PROJECT, (Some(OLD), Some(NEW)), wanted).unwrap();
        assert_eq!(request.more_targets, vec![MID]);
    }

    #[test]
    fn test_code_is_listed_when_the_request_asks_for_it() {
        let answer = comparer(&metrics_world(), LIMITS)
            .compare_metrics(&metrics_request(true))
            .unwrap();
        assert_eq!(named(&answer.worse.items), vec!["App.Test", "App.Slow"]);
    }

    #[test]
    fn the_metric_lists_say_so_when_they_are_cut() {
        let limits = CompareLimits {
            max_symbols: 1,
            ..LIMITS
        };
        let answer = comparer(&metrics_world(), limits)
            .compare_metrics(&metrics_request(true))
            .unwrap();
        assert_eq!((answer.worse.total, answer.worse.items.len()), (2, 1));
        assert!(answer.worse.is_cut());
    }

    #[test]
    fn a_sorted_metric_list_is_cut_after_the_sort_not_before() {
        let limits = CompareLimits {
            max_symbols: 1,
            ..LIMITS
        };
        let by_object = |descending| MetricSorts {
            worse: Some(MetricSort {
                column: MetricColumn::Object,
                descending,
            }),
            better: None,
        };
        let kept = |descending| {
            let request = MetricsRequest {
                sort: by_object(descending),
                ..metrics_request(true)
            };
            let answer = comparer(&metrics_world(), limits)
                .compare_metrics(&request)
                .unwrap();
            named(&answer.worse.items)
                .into_iter()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            kept(false),
            vec!["App.Slow"],
            "first by name, not the strongest move"
        );
        assert_eq!(kept(true), vec!["App.Test"]);
    }

    #[test]
    fn an_unknown_level_has_nothing_to_list() {
        let request = MetricsRequest {
            level: MetricLevel::Module,
            ..metrics_request(false)
        };
        let answer = comparer(&metrics_world(), LIMITS)
            .compare_metrics(&request)
            .unwrap();
        assert!(answer.worse.items.is_empty() && answer.better.items.is_empty());
    }

    fn labelled(
        id: SnapshotId,
        commit: &str,
        (branch, tag): (Option<&str>, Option<&str>),
    ) -> ScanEntry {
        ScanEntry {
            commit: CommitHash::new(commit).ok(),
            refs: ScanRefs {
                branch: branch.and_then(|name| RefLabel::new(name).ok()),
                tag: tag.and_then(|name| RefLabel::new(name).ok()),
            },
            ..entry(id)
        }
    }

    fn base_index() -> Index {
        let mut index = index();
        index.history = vec![
            labelled(NEW, "bbbbbbb2222222", (Some("main"), None)),
            labelled(MID, "aaaaaaa1111111", (Some("main"), Some("v1.0"))),
            labelled(OLD, "aaaaaaa9999999", (Some("topic"), Some("v0.9"))),
        ];
        index
    }

    fn base(
        kind: BaseKind,
        name: &str,
    ) -> Result<codeskimr_application::compare::BaseAnswer, CodedError> {
        resolve_base(&base_index(), PROJECT, (kind, name))
    }

    #[test]
    fn a_tag_names_the_snapshot_of_the_scan_that_read_it() {
        let found = base(BaseKind::Tag, "v1.0").unwrap();
        assert_eq!(
            (found.snapshot, found.tag.as_deref()),
            (MID.get(), Some("v1.0"))
        );
    }

    #[test]
    fn a_release_names_the_snapshot_that_carries_it() {
        let mut index = base_index();
        index.history[2].release = Some("v0.9.0".to_owned());
        let found = resolve_base(&index, PROJECT, (BaseKind::Release, "v0.9.0")).unwrap();
        assert_eq!(found.snapshot, OLD.get());
        let missing = resolve_base(&index, PROJECT, (BaseKind::Release, "v9.9.9")).unwrap_err();
        assert_eq!(missing.code(), ErrorCode::BaseNotFound);
    }

    #[test]
    fn a_branch_names_its_newest_scan() {
        assert_eq!(base(BaseKind::Branch, "main").unwrap().snapshot, NEW.get());
        assert_eq!(base(BaseKind::Branch, "topic").unwrap().snapshot, OLD.get());
    }

    #[test]
    fn a_commit_is_found_by_the_start_of_its_hash() {
        assert_eq!(
            base(BaseKind::Commit, "bbbbbbb").unwrap().snapshot,
            NEW.get()
        );
        assert_eq!(
            base(BaseKind::Commit, "aaaaaaa1").unwrap().snapshot,
            MID.get()
        );
    }

    #[test]
    fn a_start_of_a_hash_that_fits_two_commits_is_ambiguous() {
        let error = base(BaseKind::Commit, "aaaaaaa").unwrap_err();
        assert_eq!(error.code(), ErrorCode::BaseAmbiguous);
    }

    #[test]
    fn what_no_scan_read_is_not_found_and_too_short_a_hash_is_never_guessed() {
        for (kind, name) in [
            (BaseKind::Tag, "v2.0"),
            (BaseKind::Branch, "gone"),
            (BaseKind::Commit, "ccccccc"),
            (BaseKind::Commit, "aaa"),
            (BaseKind::Tag, "  "),
        ] {
            let error = base(kind, name).unwrap_err();
            assert_eq!(error.code(), ErrorCode::BaseNotFound, "{name}");
        }
    }

    #[test]
    fn a_tag_is_matched_whole_and_not_by_its_start() {
        assert_eq!(
            base(BaseKind::Tag, "v1").unwrap_err().code(),
            ErrorCode::BaseNotFound
        );
    }

    #[test]
    fn the_failures_never_repeat_what_was_typed() {
        for (kind, name) in [
            (BaseKind::Tag, "secret-name"),
            (BaseKind::Commit, "deadbeefcafe"),
        ] {
            let error = base(kind, name).unwrap_err();
            assert!(!format!("{error:?}{error}").contains(name));
        }
    }

    #[test]
    fn an_upper_case_hash_finds_the_commit() {
        assert_eq!(
            base(BaseKind::Commit, "BBBBBBB").unwrap().snapshot,
            NEW.get()
        );
    }
}
