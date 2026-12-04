//! Benchmark of the detection of design patterns (ADR 0152): `find_in_project` on a stored
//! snapshot with the size of a 100k-line project (20,000 symbols, 100,000 references). One symbol
//! in ten is a class, one in 200 is an interface with an observer name that twenty of the classes
//! inherit from, so the rules have real groups to judge. Budget: `patterns_find_ms`.

use std::hint::black_box;
use std::process::ExitCode;

use codeskimr_application::patterns::find_in_project;
use codeskimr_application::ports::FixedPatternLanguages;
use codeskimr_domain::{
    Confidence, FileId, Reference, ReferenceId, ReferenceKind, SymbolId, SymbolKind,
};
use codeskimr_storage::ProjectDb;
use criterion::Criterion;

mod common;

use common::{FILES, SYMBOLS, span};

const REFERENCES: u64 = 100_000;
const SPREAD_FROM: u64 = 7_919;
const SPREAD_TO: u64 = 104_729;
const LINES: u32 = 500;
/// One symbol in this many is a class.
const CLASS_EVERY: u64 = 10;
/// One symbol in this many is an interface that the classes of its block inherit from.
const INTERFACE_EVERY: u64 = 200;
/// Position in a block of the class that holds the interface and of its method `subscribe`.
const HOLDER_AT: u64 = 2;
const SUBSCRIBE_AT: u64 = 3;
const PROJECT: u64 = 1;

/// A reference of `kind` between two symbols, placed by the id.
fn link(kind: ReferenceKind, id: u64, ends: (u64, u64)) -> Option<Reference> {
    Some(Reference {
        kind,
        confidence: Confidence::Certain,
        verified: false,
        from: SymbolId::new(ends.0),
        to: SymbolId::new(ends.1),
        id: ReferenceId::new(id),
        span: span(u32::try_from(id).ok()? % LINES)?,
        file: FileId::new(ends.0 % FILES + 1),
    })
}

fn call(id: u64) -> Option<Reference> {
    let from = (id * SPREAD_FROM) % SYMBOLS + 1;
    link(ReferenceKind::Call, id, (from, (id * SPREAD_TO) % from + 1))
}

/// The class `class` inherits from the interface at the start of its block.
fn inherit(id: u64, class: u64) -> Option<Reference> {
    let interface = (class - 1) / INTERFACE_EVERY * INTERFACE_EVERY + 1;
    link(ReferenceKind::Inherit, id, (class, interface))
}

/// The method `subscribe` of the holder at `method - 1` takes the interface of its block.
fn takes(id: u64, method: u64) -> Option<Reference> {
    let interface = (method - 1) / INTERFACE_EVERY * INTERFACE_EVERY + 1;
    link(ReferenceKind::TypeUse, id, (method, interface))
}

fn store() -> Option<ProjectDb> {
    let mut symbols = Vec::new();
    for id in 1..=SYMBOLS {
        let mut made = if id % INTERFACE_EVERY == 1 {
            let mut interface = common::symbol(id, &format!("Item{id}Observer"))?;
            interface.kind = SymbolKind::Interface;
            interface
        } else if id % INTERFACE_EVERY == HOLDER_AT {
            let mut holder = common::symbol(id, &format!("Bus{id}"))?;
            holder.kind = SymbolKind::Class;
            holder
        } else if id % INTERFACE_EVERY == SUBSCRIBE_AT {
            let mut method = common::symbol(id, "subscribe")?;
            method.kind = SymbolKind::Method;
            method.parent = Some(SymbolId::new(id - 1));
            method
        } else {
            common::symbol(id, &format!("item{id}"))?
        };
        if id % CLASS_EVERY == 0 {
            made.kind = SymbolKind::Class;
        }
        symbols.push(made);
    }
    let mut references: Vec<Reference> = (1..=REFERENCES).filter_map(call).collect();
    let classes = (1..=SYMBOLS).filter(|id| id % CLASS_EVERY == 0);
    references.extend(
        classes
            .enumerate()
            .filter_map(|(at, class)| inherit(REFERENCES + u64::try_from(at).ok()? + 1, class)),
    );
    let after = REFERENCES + SYMBOLS / CLASS_EVERY;
    let methods = (1..=SYMBOLS).filter(|id| id % INTERFACE_EVERY == SUBSCRIBE_AT);
    references.extend(
        methods
            .enumerate()
            .filter_map(|(at, method)| takes(after + u64::try_from(at).ok()? + 1, method)),
    );
    common::store(1, symbols, references, Vec::new(), Vec::new())
}

/// The language of the files the bench stores: the one the rules judge here.
const BENCH_LANGUAGES: [&str; 1] = ["rust"];

fn queries(c: &mut Criterion) -> Option<()> {
    let store = store()?;
    let languages = FixedPatternLanguages(BENCH_LANGUAGES.map(str::to_owned).into_iter().collect());
    let found = match find_in_project((&store, &languages), PROJECT) {
        Ok(found) => found,
        Err(error) => {
            eprintln!("patterns failed: {error:?}");
            return None;
        }
    };
    eprintln!("patterns: {} places", found.places.len());
    let mut group = c.benchmark_group("patterns");
    group.bench_function("find_100k_loc", |b| {
        b.iter(|| black_box(find_in_project((&store, &languages), PROJECT)));
    });
    group.finish();
    Some(())
}

fn main() -> ExitCode {
    common::run(queries)
}
