# 0304 – A Rust field behind `Box`, `Arc`, `Rc` or a reference gives the type it holds

Status: accepted (Anton, 28 December 2026, decision card, option "Annehmen"; addendum to ADR 0283; the issue #2195; the measurement is in the PR)

## Context

ADR 0283 lets a Rust field report its declared type, but only a plain type name counts. `&Inner`, `Box<Inner>`, `Arc<Inner>` and `Rc<Inner>` gave none, so a member behind such a field (`self.shared.bump()`) stayed without a type and was matched by its bare name only. In Rust code these wrappers are common for fields.

## Options

1. Leave it.
2. Look through every generic type (`Option<Inner>`, `Rc<RefCell<Inner>>`). Wrong: a member of `Option` or `RefCell` is not reached by the same name on `Inner`; `Inner` is reached only after `?`, `unwrap` or `borrow()`, which the chain does not see.
3. Look through the wrappers that give their members through `Deref`: `Box`, `Arc`, `Rc` and references.

## Decision

Option 3.

- A pack names the wrappers as `transparent_types` in `language.toml` (Rust: `Box`, `Arc`, `Rc`). In a declared type that the pack reports (the Rust pack reports those of fields, not the results of callables), the pack drops a reference mark, a lifetime and `mut` in front of the type, looks through a wrapper of the list with one type argument and applies the rule again to what it holds. Anything else (`Option`, `RefCell`, `Vec`, `dyn Trait`, a tuple) gives no type, as before.
- Packs without the key are not touched.

## Consequences

- Measured on the Rust corpus (`tools/accuracy/measure.py rust --no-use-lines --with-imports`, level 1): 600 symbols, seed 2, precision 65.2 to 65.3 %, usages that are ours 2,639 to 2,636 (three wrong ones fewer, all of methods), exact 402 and recall 91.1 % unchanged; 150 symbols, seed 1: no change. The corpus holds 33 fields behind `Box`, `Arc` or `Rc`, so the gain is small but not negative.
- A member behind such a field is typed, so it is `certain` where only one type has the member and the wrong candidates of the same name drop out. No new reference is invented: a type that is not found stays without a target.
- The type of a field is part of the symbol facts, so a full scan is not needed for correctness; the types appear at the next scan of a file.
- Release notes: members behind `Box`, `Arc`, `Rc` and `&` fields in Rust are resolved more precisely.
