//! Benchmark of the comparison of two scans (ADR 0097, issues #953 and #954): `scans.impact` on
//! two retained snapshots of a 100k-line project (20,000 symbols, 100,000 references) in which one
//! symbol in ten changed its content, one in a hundred was removed and as many were added. The
//! use case reads the symbols of both scans and, for the symbols it lists (at most
//! `compare.max_symbols`), the usages in the older scan; the low ids are used by most of the
//! references, so the first symbols are hubs. It has no absolute budget: like `similar`, it is
//! there so that a slowdown against the base commit fails the check.

use std::hint::black_box;
use std::process::ExitCode;
use std::sync::Arc;

use codeskimr_application::bridge_uses::{BridgeSource, empty_view};
use codeskimr_application::bridges::BridgeView;
use codeskimr_application::compare::{
    CompareLimits, ComparePorts, ComparisonRequest, MetricRules, NoHotFiles, NoUnreached,
    ScanComparer,
};
use codeskimr_application::config::Config;
use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{SnapshotStore, SymbolHash};
use codeskimr_domain::{
    ChangeFilter, Confidence, ContentHash, FileId, ProjectId, Reference, ReferenceId,
    ReferenceKind, RelativePath, SnapshotId, SymbolId,
};
use codeskimr_storage::ProjectDb;
use criterion::Criterion;

mod common;

use common::{Content, FILES, SYMBOLS, span};

const REFERENCES: u64 = 100_000;
const SPREAD_FROM: u64 = 7_919;
const SPREAD_TO: u64 = 104_729;
const LINES: u32 = 500;
const HUB_SHARE: u64 = 20;
const BASE: u64 = common::SNAPSHOT;
const TARGET: u64 = BASE + 1;
const PROJECT: u64 = 1;
/// One symbol in this many changed its content.
const CHANGED_EVERY: u64 = 10;
/// One symbol in this many was removed, and as many were added.
const REMOVED_EVERY: u64 = 100;
/// The retention of the store: both scans are kept.
const KEPT: u32 = 2;

/// A project without bridge rules, as most projects are.
struct NoBridges;

impl BridgeSource for NoBridges {
    fn view_of(&self, _: ProjectId, _: SnapshotId) -> Result<BridgeView, CodedError> {
        Ok(empty_view())
    }
}

/// Reference `id` of a graph with `SYMBOLS` symbols. Low ids are used much more often than high
/// ones, and one reference in `HUB_SHARE` points at symbol 1.
fn reference(id: u64) -> Option<Reference> {
    let from = (id * SPREAD_FROM) % SYMBOLS + 1;
    let to = if id.is_multiple_of(HUB_SHARE) {
        1
    } else {
        (id * SPREAD_TO) % from + 1
    };
    let confidence = if id.is_multiple_of(3) {
        Confidence::Probable
    } else {
        Confidence::Certain
    };
    Some(Reference {
        verified: false,
        kind: ReferenceKind::Call,
        confidence,
        span: span(u32::try_from(id).ok()? % LINES)?,
        file: FileId::new(id % FILES + 1),
        to: SymbolId::new(to),
        from: SymbolId::new(from),
        id: ReferenceId::new(id),
    })
}

fn hash((symbol, number): (u64, u64), version: u64) -> Option<SymbolHash> {
    Some(SymbolHash {
        symbol: SymbolId::new(symbol),
        hash: ContentHash::new(format!("h{number}v{version}")).ok()?,
    })
}

/// The content of one scan. The target has its own ids and files, as a full scan has; a symbol
/// keeps its name, so the comparison pairs it with the one of the base.
fn content(scan: u64) -> Option<Content> {
    let (shift, first_file) = if scan == BASE {
        (0, 1)
    } else {
        (SYMBOLS, FILES + 1)
    };
    let mut symbols = Vec::new();
    let mut hashes = Vec::new();
    for number in 1..=SYMBOLS {
        let removed = scan == TARGET && number % REMOVED_EVERY == 0;
        let name_number = if removed { SYMBOLS + number } else { number };
        let mut made = common::symbol(number + shift, &format!("item{name_number}"))?;
        made.file = FileId::new(first_file + number % FILES);
        let version = u64::from(scan == TARGET && number % CHANGED_EVERY == 0);
        hashes.push(hash((number + shift, number), version)?);
        symbols.push(made);
    }
    Some(Content {
        symbols,
        references: if scan == BASE {
            (1..=REFERENCES).filter_map(reference).collect()
        } else {
            Vec::new()
        },
        hashes,
        pending: Vec::new(),
    })
}

fn store() -> Option<ProjectDb> {
    let base = content(BASE)?;
    let store = common::store(KEPT, base.symbols, base.references, base.hashes, Vec::new())?;
    let mut target = common::data(TARGET, FILES + 1, content(TARGET)?);
    // The files of the target have their own ids but the paths of the base, as in a real rescan.
    for file in &mut target.files {
        file.path = RelativePath::new(format!("src/module{}.rs", file.id.get() - FILES)).ok()?;
    }
    store.persist(target).ok()?;
    Some(store)
}

fn comparer(store: &Arc<ProjectDb>) -> Option<ScanComparer> {
    let config = Config::defaults().ok()?;
    Some(ScanComparer::new(
        ComparePorts {
            index: store.clone(),
            source: store.clone(),
            usages: store.clone(),
            annotations: store.clone(),
            bridges: Arc::new(NoBridges),
            hot: Arc::new(NoHotFiles),
            reach: Arc::new(NoUnreached),
            findings: store.clone(),
        },
        CompareLimits::from(&config.compare),
        MetricRules::from_config(&config),
    ))
}

fn request(with_impact: bool) -> ComparisonRequest {
    ComparisonRequest {
        project: ProjectId::new(PROJECT),
        base: Some(SnapshotId::new(BASE)),
        target: Some(SnapshotId::new(TARGET)),
        more_targets: Vec::new(),
        only_in_between: false,
        only_from: None,
        with_impact,
        filter: ChangeFilter::default(),
        window: None,
        sort: None,
    }
}

fn queries(c: &mut Criterion) -> Option<()> {
    let store = Arc::new(store()?);
    let comparer = comparer(&store)?;
    let answer = comparer.compare(&request(true)).ok()?;
    let listed = answer
        .impact
        .as_ref()
        .map_or(0, |impact| impact.symbols.items.len());
    eprintln!(
        "compared: {} added, {} removed, {} changed, {} moved, {listed} symbols with usages listed",
        answer.added.total, answer.removed.total, answer.changed.total, answer.moved.total
    );
    // A set-up that compares nothing would measure nothing.
    (listed > 0 && answer.changed.total > 0).then_some(())?;
    let mut group = c.benchmark_group("scan_compare");
    for (name, with_impact) in [("plain_20k", false), ("impact_20k", true)] {
        group.bench_function(name, |b| {
            b.iter(|| black_box(comparer.compare(&request(with_impact))));
        });
    }
    group.finish();
    Some(())
}

fn main() -> ExitCode {
    common::run(queries)
}
