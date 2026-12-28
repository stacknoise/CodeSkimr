# 0310 – An `impl` for a reference to a type belongs to the type

Status: accepted (Anton, 28 December 2026, decision card, option "Annehmen")

## Context

ADR 0039 lets the Rust pack treat `impl Type`, `impl Trait for Type` and `impl<T> Type<T>` as containers, so the methods are named `crate::module::Type::method`. A head with a reference, `impl<'a, R> Visit for &'a mut Parser<R>`, was left without a container: its methods are named `crate::module::visit_any`, as if they were free functions of the module. Two things go wrong (issue #2455): a call `parser.visit_any()` cannot reach a method that has no type, and a place that looks a symbol up by name (a stack frame `<&mut Parser<R> as Visit>::visit_any`) does not find it. Measured at the serde_json crate in a stack trace study: 7 of 55 distinct frames could not be found by name for this reason.

## Options

1. Keep the names; match by file and line only. Does not help usages or impact by name.
2. Read the self type through `&`, `&mut` and generic arguments (`&'a mut Parser<R>` is `Parser`) and make it the container (decision).
3. Also read `Box<Type>`, `Rc<Type>` and paths (`a::Type`). Different questions (ADR 0304 for wrappers); not part of this decision.

## Decision

Option 2. The pattern of the container in `languages/rust/symbols.scm` also takes `(reference_type type: …)` with a type name or a generic type name, so `impl Trait for &Type` and `impl Trait for &'a mut Type<T>` are containers of `Type`. Everything else of ADR 0039 stays: a head that is a path (`a::Type`), a slice or a tuple has no container; an impl produced by a macro still has no symbol (a separate, smaller case of #2455 that stays open).

## Measured

- `tools/accuracy/measure.py rust`, 150 symbols, seeds 1 to 4, the corpus of the repository: precision 65.4, 63.2, 65.7, 67.4 %, recall 86.4, 83.5, 79.5, 77.6 %, identical before and after (it has no impl for a reference).
- serde_json 1.0.133, level 1 scan of `src` (the reference tool rust-analyzer cannot fetch the dependencies of the crate in the build environment, so there is no precision or recall against it): 131 methods change their qualified name to one with the type in it; the number of methods whose parent symbol is not a type falls from 219 to 133. Our references 16786 → 18417; `call` and `read` certain 1936 → 2090, `read` probable 336 → 214, `override` 861 → 1012, `implement` 128 → 185.
- Side effect: `type_use` probable 10036 → 11566 and certain 1197 → 1040. Cause: the associated types of such an impl (`type Error = ...;`) now belong to the type, and a bare `Error` in a method body of the impl then also names `Type::Error`; in Rust it does not (`Self::Error` is written). The fixture `impls.rs` holds such an associated type, so the golden file records the new name. The same already happens inside `impl Trait for Type`; this change extends it to impls for references. A separate fix (a bare type name does not reach associated types) is not part of this decision.

## Consequences

- **Names change.** The methods of such an impl move from `crate::module::method` to `crate::module::Type::method`. The first scan after the update shows them under the new name; a project needs a full scan (the release notes say so). Nothing else about the naming rules changes, so no snapshot naming rule is recorded for it.
- **Stored data keyed by name.** The rewrite of ADR 0287 maps a prefix (folders to a package) and cannot be reused: it does not know which type a method belongs to. An annotation that sits on one of these methods under the old name loses its symbol at the full scan; the check for vanished targets (`docs/incremental-scan.md`) then raises the alert `orphaned`, because a symbol of the same simple name exists under the new name, and the person moves the annotation. The methods concerned are the few of impls for references; none of the stored data of the accuracy corpora is affected.
- **Equal names.** `impl Display for Type` and `impl Display for &Type` next to each other give two methods `Type::fmt`, as `impl Display for Type` and `impl Debug for Type` do today (several symbols of one qualified name are possible, ids tell them apart). Usages of `fmt` by name then stay `probable` over both, as before. The fixture `languages/rust/tests/impls.rs` holds the pair.
- A comparison with a snapshot of the old names shows these methods as removed and added once.
- The hierarchy: the `implement` reference of `impl Trait for &Type` now comes from `Type`, so `Type` implements `Trait` in the type graph, which the old names hid.
