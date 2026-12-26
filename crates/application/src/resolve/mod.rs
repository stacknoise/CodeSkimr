//! Level-1 reference resolution (blueprint section 9.2): names to symbols with a confidence.
//!
//! The resolver sees only the global symbol table and the pending names that the analysis
//! reported, never a syntax tree (ADR 0013). It works in three passes, because later passes need
//! what earlier ones found: imports, then inheritance, then every other occurrence.

mod ambiguity;
mod consts;
mod context;
mod generics;
mod hierarchy;
mod kinds;
mod lookup;
mod table;

use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use codeskimr_codes::ErrorCode;
use codeskimr_domain::{FileId, Reference, ReferenceKind, Span, Symbol, SymbolId};

use crate::cancel::CancelToken;
use crate::error::CodedError;
use crate::ids::IdSequence;
use crate::ports::{PendingReference, Reach, ReferenceResolver, Resolution};
pub use ambiguity::{
    AmbiguityProfile, AmbiguousCollector, AmbiguousSite, AmbiguousSites, ambiguity_profile,
    ambiguous_occurrences, is_example_path,
};
use context::Context;
use lookup::Hit;
use table::SymbolTable;

/// The resolver of blueprint 9.2: local scopes, members of the enclosing type and its bases, the
/// declared type of the receiver, imports and namespaces, then the globally unique name.
#[derive(Debug, Clone, Copy)]
pub struct ScopedResolver {
    /// Most symbols a place may reach through the bare name (`scan.max_candidates`).
    max_candidates: usize,
    /// Threads that look the names of the last pass up (`scan.max_workers`, at least one).
    workers: usize,
}

impl ScopedResolver {
    /// A resolver that gives up the places whose bare name reaches more than `max_candidates`
    /// symbols (ADR 0084).
    #[must_use]
    pub const fn new(max_candidates: usize) -> Self {
        Self {
            max_candidates,
            workers: consts::MIN_WORKERS,
        }
    }

    /// The same resolver with `workers` threads for the pass that learns nothing. The result does
    /// not depend on the number: it is the one of a single thread.
    #[must_use]
    pub const fn with_workers(mut self, workers: usize) -> Self {
        self.workers = workers;
        self
    }
}

impl Default for ScopedResolver {
    fn default() -> Self {
        Self::new(consts::DEFAULT_MAX_CANDIDATES)
    }
}

/// The order in which occurrences are resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pass {
    /// Imports, which decide what a file sees.
    Imports,
    /// Base types, which decide what a type inherits.
    Inheritance,
    /// Everything else.
    Usages,
}

const PASSES: &[Pass] = &[Pass::Imports, Pass::Inheritance, Pass::Usages];

impl Pass {
    const fn of(kind: ReferenceKind) -> Self {
        match kind {
            ReferenceKind::Import => Self::Imports,
            ReferenceKind::Inherit | ReferenceKind::Implement => Self::Inheritance,
            _ => Self::Usages,
        }
    }
}

/// What makes two references the same edge.
type Edge = (SymbolId, FileId, Span, ReferenceKind, SymbolId);

impl ReferenceResolver for ScopedResolver {
    fn resolve(
        &self,
        symbols: &[Symbol],
        pending: &[PendingReference],
        reach: &Reach,
        (ids, cancel): (&IdSequence, &CancelToken),
    ) -> Result<Resolution, CodedError> {
        let mut context = Context::new(SymbolTable::new(symbols), self.max_candidates, reach);
        let mut merge = Merge::default();
        for &pass in PASSES {
            let occurrences: Vec<&PendingReference> = pending
                .iter()
                .filter(|p| Pass::of(p.kind) == pass)
                .collect();
            if pass == Pass::Usages {
                resolve_usages(
                    self.workers,
                    (&context, &occurrences),
                    (reach, cancel),
                    (ids, &mut merge),
                )?;
            } else {
                resolve_learning(&mut context, &occurrences, reach, (ids, cancel), &mut merge)?;
            }
        }
        Ok(Resolution {
            references: merge.references,
            given_up: merge.given_up,
        })
    }
}

/// The references found so far, in the order of the pending names, and the places given up.
#[derive(Default)]
struct Merge {
    seen: HashSet<Edge>,
    references: Vec<Reference>,
    given_up: u64,
}

impl Merge {
    /// Takes in the placed hits of one occurrence; an edge that is already there is kept once.
    fn add(&mut self, occurrence: &PendingReference, hit: Hit, ids: &IdSequence) {
        if self.seen.insert(edge_of(occurrence, &hit)) {
            self.references.push(reference_of(occurrence, hit, ids));
        }
    }
}

/// Resolves the occurrences of a pass one after the other: what an occurrence teaches (an import,
/// a base type) is known to the next one.
fn resolve_learning(
    context: &mut Context<'_>,
    occurrences: &[&PendingReference],
    reach: &Reach,
    (ids, cancel): (&IdSequence, &CancelToken),
    merge: &mut Merge,
) -> Result<(), CodedError> {
    for (done, occurrence) in occurrences.iter().enumerate() {
        if done % consts::CANCEL_CHECK_INTERVAL == 0 && cancel.is_cancelled() {
            return Err(CodedError::new(ErrorCode::ScanCancelled));
        }
        let hits = context.lookup(occurrence);
        merge.given_up += u64::from(hits.given_up);
        let hits = hits.hits;
        context.learn(occurrence, &hits);
        for hit in hits {
            if let Some(hit) = context.placed(occurrence, hit, &reach.test_files) {
                merge.add(occurrence, hit, ids);
            }
        }
    }
    Ok(())
}

/// What the occurrences of one block found: the placed hits with the index of their occurrence
/// in the block, and the places given up.
#[derive(Default)]
struct BlockResult {
    hits: Vec<(usize, Hit)>,
    given_up: u64,
}

/// Looks the occurrences of one block up. The context is only read: the pass teaches nothing.
fn resolve_block(
    context: &Context<'_>,
    block: &[&PendingReference],
    reach: &Reach,
    cancel: &CancelToken,
) -> Result<BlockResult, CodedError> {
    if cancel.is_cancelled() {
        return Err(CodedError::new(ErrorCode::ScanCancelled));
    }
    let mut found = BlockResult::default();
    for (index, occurrence) in block.iter().enumerate() {
        let lookup = context.lookup(occurrence);
        found.given_up += u64::from(lookup.given_up);
        found.hits.extend(
            lookup
                .hits
                .into_iter()
                .filter_map(|hit| context.placed(occurrence, hit, &reach.test_files))
                .map(|hit| (index, hit)),
        );
    }
    Ok(found)
}

/// Resolves the occurrences that learn nothing on `workers` threads: blocks of occurrences are
/// taken in turn, and the blocks are merged in their order, so that edges, duplicates and ids are
/// those of a sequential run whatever the number of workers.
fn resolve_usages(
    workers: usize,
    (context, occurrences): (&Context<'_>, &[&PendingReference]),
    (reach, cancel): (&Reach, &CancelToken),
    (ids, merge): (&IdSequence, &mut Merge),
) -> Result<(), CodedError> {
    let blocks: Vec<&[&PendingReference]> = occurrences.chunks(consts::BLOCK_SIZE).collect();
    let next = AtomicUsize::new(consts::FIRST_BLOCK);
    let results = thread::scope(|scope| {
        let handles: Vec<_> = (0..workers.min(blocks.len()).max(consts::MIN_WORKERS))
            .map(|_| scope.spawn(|| take_blocks(context, &blocks, &next, (reach, cancel))))
            .collect();
        handles
            .into_iter()
            .map(|handle| {
                handle
                    .join()
                    .unwrap_or_else(|_| Err(CodedError::new(ErrorCode::UnexpectedInternalError)))
            })
            .collect::<Result<Vec<_>, _>>()
    })?;
    let mut done: Vec<(usize, BlockResult)> = results.into_iter().flatten().collect();
    done.sort_by_key(|(index, _)| *index);
    for (index, found) in done {
        merge.given_up += found.given_up;
        let block = blocks.get(index).copied().unwrap_or_default();
        for (at, hit) in found.hits {
            if let Some(occurrence) = block.get(at) {
                merge.add(occurrence, hit, ids);
            }
        }
    }
    Ok(())
}

/// One worker: takes the next block until none is left or one fails.
fn take_blocks(
    context: &Context<'_>,
    blocks: &[&[&PendingReference]],
    next: &AtomicUsize,
    (reach, cancel): (&Reach, &CancelToken),
) -> Result<Vec<(usize, BlockResult)>, CodedError> {
    let mut mine = Vec::new();
    loop {
        let index = next.fetch_add(consts::BLOCK_STEP, Ordering::Relaxed);
        let Some(block) = blocks.get(index) else {
            return Ok(mine);
        };
        mine.push((index, resolve_block(context, block, reach, cancel)?));
    }
}

impl Context<'_> {
    /// The hit as it is stored: `None` if it points from production code into test code (test
    /// helpers are no target of code that ships, however unique their name is, so a library call
    /// of the same name is not taken for the helper; test code may use them), and a test
    /// reference if the occurrence is in test code: in a test file, or in a symbol that the pack
    /// marked as a test (ADR 0141). The hits are dropped after `learn`, which
    /// sees all of them: what a file imports or a type inherits does not depend on the target
    /// being kept.
    fn placed(
        &self,
        occurrence: &PendingReference,
        mut hit: Hit,
        test_files: &HashSet<FileId>,
    ) -> Option<Hit> {
        let from_test = test_files.contains(&occurrence.file)
            || self
                .table
                .get(occurrence.from)
                .is_some_and(|source| source.is_test);
        if from_test {
            hit.kind = kinds::in_test(hit.kind);
            return Some(hit);
        }
        let into_test = self
            .table
            .get(hit.to)
            .is_some_and(|target| target.is_test || test_files.contains(&target.file));
        (!into_test).then_some(hit)
    }
}

fn edge_of(occurrence: &PendingReference, hit: &Hit) -> Edge {
    (
        occurrence.from,
        occurrence.file,
        occurrence.span,
        hit.kind,
        hit.to,
    )
}

fn reference_of(occurrence: &PendingReference, hit: Hit, ids: &IdSequence) -> Reference {
    Reference {
        id: ids.reference(),
        from: occurrence.from,
        to: hit.to,
        file: occurrence.file,
        span: occurrence.span,
        kind: hit.kind,
        confidence: hit.confidence,
        verified: false,
    }
}
