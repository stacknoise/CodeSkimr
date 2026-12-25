//! Making a review from a comparison (ADR 0291): every page is read, removed symbols are left
//! out, the level orders the items.

use std::collections::BTreeMap;

use codeskimr_application::compare::{
    ComparisonRequest, LayerChanges, ListWindow, Listed, MetricComparison, MetricsRequest,
    RiskCause, RiskedSymbol, ScanComparison, ScanDiffs,
};
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::ScanEntry;
use codeskimr_application::review::start::{collect, file_items, levels};
use codeskimr_codes::{Coded, ErrorCode};
use codeskimr_domain::{
    AnnotationTarget, ItemTarget, ProjectId, QualifiedName, RelativePath, RiskAssessment,
    RiskLevel, RiskReason, ScanMode, ScanRefs, SnapshotId, SymbolFact, SymbolId, SymbolKind,
    Timestamp,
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
