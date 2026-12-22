# 0270 – Time-limited exception for the unsound `git2` advisory in the lint workspace

Status: proposed

## Context

Since 2026-12-22 the required check `deps` fails on `main` and on every new pull request. `cargo audit --deny unsound` reports RUSTSEC-2026-0706 for `git2` 0.21.0 in `tools/lints/no_literals/Cargo.lock`: `DiffBinaryFile::data()` can pass a null pointer to `slice::from_raw_parts()` (undefined behaviour). The patched version is `git2` 0.22.0.

`git2` reaches only the lint workspace, through `dylint_internal`, which `dylint_linting`, `dylint` and `dylint_testing` use. It is in neither `Cargo.lock` of the product nor in the one of `tools/accuracy/import_scip`. The lint is a build tool and neither ships nor runs in the product. The affected function is not called by it.

`cargo update` does not help: the newest release `dylint_internal` 6.7.0 and the main branch of Dylint still require `git2 = "^0.21"`, which excludes 0.22.

## Options

1. **Wait for a Dylint release** with `git2` 0.22. `deps` stays red and no pull request can be merged meanwhile.
2. **Time-limited exception** for exactly this advisory in the lint workspace, with the reason next to it and a review date.
3. Drop Dylint and write the lint differently. Large work package for an advisory that the lint cannot trigger.

## Decision

Option 2. `tools/ci/audit.sh` and `deny.toml` ignore exactly RUSTSEC-2026-0706, only for the lock file of the lint workspace, **until 2027-02-28**. Nothing else is loosened.

## Consequences

- On or before 2027-02-28 the exception is reviewed: removed as soon as Dylint uses `git2` 0.22 (`cargo update` in the lint workspace), otherwise renewed by a new ADR.
- If `git2` ever appears in the product, the exception does not cover it: the product lock file is audited without it.
- The exception follows the pattern of ADR 0043 (`paste`) and ADR 0069 (`chrono`).
