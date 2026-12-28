//! Making a review from a comparison (ADR 0291): every page is read, removed symbols are left
//! out, the level orders the items.

use std::collections::BTreeMap;

use codeskimr_application::compare::{
    ComparisonRequest, LayerChanges, ListWindow, Listed, MetricComparison, MetricsRequest,
    RiskCause, RiskedSymbol, ScanComparison, ScanDiffs,
};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::ScanEntry;
use codeskimr_application::review::levels_cache::{LevelsCache, LevelsKey};
use codeskimr_application::review::start::{Leveled, collect, file_items, levels};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{
    AnnotationTarget, ItemTarget, ProjectId, QualifiedName, RelativePath, ReviewId, ReviewScope,
    RiskAssessment, RiskLevel, RiskReason, ScanMode, ScanRefs, SnapshotId, SymbolFact, SymbolId,
    SymbolKind, Timestamp,
};

/// Answers every page of a fixed list of risked symbols.
struct Pages(Vec<RiskedSymbol>);

#[cfg(test)]
fn entry(id: u64) -> ScanEntry {
    ScanEntry {
        scan: id,
        snapshot: SnapshotId::new(id),
        created: Timestamp(1_700_000_000),
        commit: None,
        refs: ScanRefs::default(),
        mode: ScanMode::Full,
        files: 1,
        symbols: 1,
        duration_ms: None,
        files_changed: None,
        program_version: None,
        origin: None,
        steps: Vec::new(),
        wrote: true,
        release: None,
        base_scan: false,
    }
}

#[cfg(test)]
fn risked(name: &str, cause: RiskCause, level: RiskLevel) -> RiskedSymbol {
    RiskedSymbol {
        symbol: SymbolFact {
            id: SymbolId::new(1),
            kind: SymbolKind::Method,
            qualified_name: QualifiedName::new(name).unwrap(),
            signature: Some("void Run(int count, string label)".to_owned()),
            visibility: None,
            path: RelativePath::new("Shop/Cart.cs").unwrap(),
            content_hash: None,
        },
        cause,
        usages_read: true,
        assessment: RiskAssessment {
            level,
            reasons: Vec::new(),
        },
    }
}

impl ScanDiffs for Pages {
    fn compare(&self, request: &ComparisonRequest) -> Result<ScanComparison, CodedError> {
        let Some(window) = request.window else {
            return Err(CodedError::new(ErrorCode::RequestInvalid));
        };
        let page: Vec<RiskedSymbol> = self
            .0
            .iter()
            .skip(window.offset)
            .take(window.limit)
            .cloned()
            .collect();
        let facts: Vec<SymbolFact> = page.iter().map(|one| one.symbol.clone()).collect();
        Ok(ScanComparison {
            project: ProjectId::new(1),
            base: entry(10),
            target: entry(20),
            added: Listed {
                total: self.0.len(),
                items: facts,
            },
            removed: Listed::cut(Vec::new(), 1),
            changed: Listed::cut(Vec::new(), 1),
            moved: Listed::cut(Vec::new(), 1),
            critical: Vec::new(),
            layers: LayerChanges::default(),
            impact: None,
            in_between: BTreeMap::new(),
            risk: page,
            new_finding_checked: false,
        })
    }

    fn compare_metrics(&self, _: &MetricsRequest) -> Result<MetricComparison, CodedError> {
        Err(CodedError::new(ErrorCode::RequestInvalid))
    }
}

#[cfg(test)]
fn request() -> ComparisonRequest {
    ComparisonRequest {
        project: ProjectId::new(1),
        base: None,
        target: None,
        more_targets: vec![SnapshotId::new(15)],
        only_in_between: false,
        only_from: None,
        with_impact: true,
        filter: codeskimr_application::compare::change_filter(
            codeskimr_application::compare::FilterWanted {
                name: None,
                cause: None,
                kind: None,
                public_only: false,
                only_open: false,
            },
        )
        .unwrap(),
        window: None,
        sort: None,
    }
}

#[test]
fn every_page_is_read_removed_symbols_are_left_out_and_the_level_orders_the_items() {
    let all = vec![
        risked("Shop.Cart.Add", CauseOf::ADDED, RiskLevel::Routine),
        risked("Shop.Cart.Remove", CauseOf::REMOVED, RiskLevel::High),
        risked("Shop.Cart.Pay", CauseOf::ADDED, RiskLevel::High),
        risked("Shop.Cart.Total", CauseOf::ADDED, RiskLevel::Medium),
        risked("Shop.Cart.Add", CauseOf::ADDED, RiskLevel::Routine),
    ];
    let started = collect(
        &Pages(all),
        &request(),
        ListWindow {
            offset: 0,
            limit: 2,
            usages: 5,
        },
    )
    .unwrap();
    let names: Vec<String> = started
        .items
        .iter()
        .map(|item| match item {
            ItemTarget::Symbol(AnnotationTarget { name, .. }) => name.as_str().to_owned(),
            ItemTarget::File(path) => path.as_str().to_owned(),
        })
        .collect();
    assert_eq!(names, ["Shop.Cart.Pay", "Shop.Cart.Total", "Shop.Cart.Add"]);
    assert_eq!(started.scope.base, SnapshotId::new(10));
    assert_eq!(
        started.scope.targets,
        vec![SnapshotId::new(15), SnapshotId::new(20)]
    );
    let ItemTarget::Symbol(first) = &started.items[0] else {
        panic!("a symbol");
    };
    assert_eq!(first.parameters, ["int count", "string label"]);
}

#[test]
fn the_levels_keep_the_order_of_the_comparison_with_their_reasons_and_leave_removed_out() {
    let mut hot = risked("Shop.Cart.Total", CauseOf::ADDED, RiskLevel::Medium);
    hot.assessment.reasons = vec![RiskReason::Complexity, RiskReason::Hotspot];
    let all = vec![
        risked("Shop.Cart.Add", CauseOf::ADDED, RiskLevel::Routine),
        risked("Shop.Cart.Remove", CauseOf::REMOVED, RiskLevel::High),
        hot,
    ];
    let window = ListWindow {
        offset: 0,
        limit: 2,
        usages: 5,
    };
    let found = levels(&Pages(all), &request(), window).unwrap();
    let seen: Vec<(RiskLevel, usize)> = found
        .iter()
        .map(|one| (one.level, one.reasons.len()))
        .collect();
    assert_eq!(seen, [(RiskLevel::Routine, 0), (RiskLevel::Medium, 2)]);
    assert!(found.iter().all(|one| one.usages_read));
}

/// The two causes the test needs, under short names.
struct CauseOf;

impl CauseOf {
    const ADDED: RiskCause = RiskCause::Added;
    const REMOVED: RiskCause = RiskCause::Removed;
}

#[test]
fn a_file_path_must_not_be_empty() {
    assert_eq!(
        file_items(&["ci/build.yml".to_owned()]).unwrap(),
        vec![ItemTarget::File(RelativePath::new("ci/build.yml").unwrap())]
    );
    let error = file_items(&[String::new()]).unwrap_err();
    assert_eq!(error.code(), ErrorCode::RequestInvalid);
}

#[cfg(test)]
/// The scope of a review of the snapshots 1 and 2 and the list of snapshots the levels are read in.
fn levels_key(snapshots: &[u64]) -> LevelsKey {
    LevelsKey {
        scope: ReviewScope {
            base: SnapshotId::new(1),
            targets: vec![SnapshotId::new(2)],
            base_label: None,
            target_label: None,
        },
        snapshots: snapshots.iter().copied().map(SnapshotId::new).collect(),
        critical: Vec::new(),
    }
}

#[cfg(test)]
/// Reads the levels of review 5 of project 1 and counts how often `read` ran.
fn read_counted(cache: &LevelsCache, key: LevelsKey, reads: &mut u32) -> Vec<Leveled> {
    let slot = (ProjectId::new(1), ReviewId::new(5));
    cache
        .get_or_read(slot, key, || {
            *reads += 1;
            Ok(Vec::new())
        })
        .unwrap()
        .to_vec()
}

#[test]
fn the_levels_of_a_review_are_read_once_while_scope_and_snapshots_stay() {
    let cache = LevelsCache::default();
    let mut reads = 0;
    for _ in 0..3 {
        read_counted(&cache, levels_key(&[1, 2]), &mut reads);
    }
    assert_eq!(reads, 1);
}

#[test]
fn a_new_or_a_deleted_snapshot_or_another_scope_reads_the_levels_again() {
    let cache = LevelsCache::default();
    let mut reads = 0;
    read_counted(&cache, levels_key(&[1, 2]), &mut reads);
    read_counted(&cache, levels_key(&[1, 2, 3]), &mut reads);
    assert_eq!(reads, 2, "a new snapshot");
    read_counted(&cache, levels_key(&[2, 3]), &mut reads);
    assert_eq!(reads, 3, "a deleted snapshot");
    let mut wider = levels_key(&[2, 3]);
    wider.scope.targets.push(SnapshotId::new(3));
    read_counted(&cache, wider, &mut reads);
    assert_eq!(reads, 4, "another scope");
}

#[test]
fn a_failed_read_is_not_kept() {
    let cache = LevelsCache::default();
    let slot = (ProjectId::new(1), ReviewId::new(5));
    let failed = cache.get_or_read(slot, levels_key(&[1, 2]), || {
        Err(CodedError::new(ErrorCode::SnapshotNotFound))
    });
    assert!(failed.is_err());
    let mut reads = 0;
    read_counted(&cache, levels_key(&[1, 2]), &mut reads);
    assert_eq!(reads, 1);
}

#[test]
fn the_levels_of_two_reviews_are_kept_apart() {
    let cache = LevelsCache::default();
    let mut reads = 0;
    read_counted(&cache, levels_key(&[1, 2]), &mut reads);
    let other = (ProjectId::new(1), ReviewId::new(6));
    cache
        .get_or_read(other, levels_key(&[1, 2]), || {
            reads += 1;
            Ok(Vec::new())
        })
        .unwrap();
    read_counted(&cache, levels_key(&[1, 2]), &mut reads);
    assert_eq!(reads, 2);
}

#[test]
fn a_critical_mark_set_or_taken_away_reads_the_levels_again() {
    let cache = LevelsCache::default();
    let mut reads = 0;
    read_counted(&cache, levels_key(&[1, 2]), &mut reads);
    let mut marked = levels_key(&[1, 2]);
    marked.critical.push(AnnotationTarget {
        kind: SymbolKind::Method,
        name: QualifiedName::new("App.Body").unwrap(),
        parameters: Vec::new(),
    });
    read_counted(&cache, marked.clone(), &mut reads);
    assert_eq!(reads, 2, "a mark was set");
    read_counted(&cache, marked, &mut reads);
    assert_eq!(reads, 2);
    read_counted(&cache, levels_key(&[1, 2]), &mut reads);
    assert_eq!(reads, 3, "the mark was taken away");
}

#[test]
fn the_cache_starts_again_when_more_reviews_than_it_holds_are_asked_for() {
    let cache = LevelsCache::default();
    let mut reads = 0;
    for review in 0..40_u64 {
        cache
            .get_or_read(
                (ProjectId::new(1), ReviewId::new(review)),
                levels_key(&[1]),
                || {
                    reads += 1;
                    Ok(Vec::new())
                },
            )
            .unwrap();
    }
    assert_eq!(reads, 40);
    cache
        .get_or_read(
            (ProjectId::new(1), ReviewId::new(0)),
            levels_key(&[1]),
            || {
                reads += 1;
                Ok(Vec::new())
            },
        )
        .unwrap();
    assert_eq!(reads, 41, "the first review was let go");
}
