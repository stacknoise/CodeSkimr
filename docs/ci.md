# CI

The pipeline is `.github/workflows/ci.yml` and implements blueprint section 17.3.
All actions are pinned to commit SHAs, the workflow runs with `contents: read`, and Rust builds are cached.

## Required checks

These names must be entered as required status checks in the ruleset `main` (names match the job names exactly):

| Check | What it does | Blueprint |
|---|---|---|
| `pr-title` | PR title follows Conventional Commits; own workflow `pr-title.yml`, so a rename or a new description does not restart `ci.yml` | CLAUDE.md rule 3 |
| `fmt` | `cargo fmt --check`, `prettier --check` once `web/` exists | 17.3 (1) |
| `clippy` | clippy with workspace lints, warnings are errors | 17.3 (2) |
| `test` | `cargo test --workspace`, then the credential store tests against a real Secret Service (`gnome-keyring` inside `dbus-run-session`, switch `CODESKIMR_REAL_KEYSTORE`, issue #197) | 17.3 (8), 12.2 |
| `deps` | `cargo audit` (`tools/ci/audit.sh`, all three lock files; a yanked crate only warns, ADR 0165), `cargo deny` (`deny.toml`) for the workspace and again for the lint workspace in `tools/lints/no_literals`, `cargo machete`, the same strict audit, deny and machete for `tools/accuracy/import_scip` (issue #243; its `Cargo.lock` follows the product crates it depends on, so a PR that changes their dependencies also runs `cargo update --workspace --manifest-path tools/accuracy/import_scip/Cargo.toml`), and a check that `http-client-insecure-credentials` (plain-HTTP logins, only for the login tests) is not in the product's feature tree | 17.3 (10), S-03 |
| `build (ubuntu-latest)` | release build; after the export page, the program is built again with the UI inside and its size is checked against `tools/ci/binary-size-reference.toml` (`tools/ci/check_binary_size.sh`, at most 5 % growth, ADR 0222) | 17.3 (11) |
| `build (windows-latest)` | release build; the credential store tests against the real Credential Manager (issue #197) | 17.3 (11) |
| `build (macos-latest)` | release build; the credential store tests against the real Keychain, and the connection and stream limit tests with `ulimit -n 4096` (the test holds about 512 sockets, macOS allows 256 by default; issue #320) | 17.3 (11) |
| `test (windows-latest, indexer)` | `cargo test -p codeskimr_indexer` on Windows: process group (job object), timeout, cancel and limits of the level 2 runner (ADR 0033). Not in the ruleset yet. | 17.1, ADR 0033 |
| `container engine (docker)`, `container engine (podman)` | The tests of the container engine adapter (`crates/adapters/container/tests/engine`) against a real Docker and a real Podman on ubuntu-latest, with a test image made from busybox by `import` (no pull). Not in the ruleset yet (issue #1378, ADR 0138). | ADR 0138 |
| `architecture` | crate dependency direction (`tools/ci/architecture.toml`, rule file must match the workspace) and module cycles between the top-level modules of each crate (`tools/ci/check_architecture.py`, own unit tests); also runs the unit tests of the changelog generator (`tools/release`); also lists every use of `expose_secret` and `expose_user` in product code (method call, path call or function reference) and fails on a use that is not in `tools/ci/expose-secret-approved.toml` (`tools/ci/check_expose_secret.py`, blueprint 12.4); fails if the lines of `crates/app/src/ui_commands` without tests are above the ceiling in `tools/ci/app-size-ceiling.toml`, or a file is new in `crates/app/src/ui_commands/` that the list there does not name (`tools/ci/check_app_size.py`, ADR 0213; both values only fall, a pull request that moves a page lowers them); fails if two tracked paths differ only in case, which Windows and macOS cannot check out; runs `codeskimr check --strict` on the repository, so a finding that `.codeskimr-conventions-baseline.toml` does not know fails the job (ADR 0216) | 4.2, R-04, 17.3 (5) |
| `duplicates` | `jscpd`, threshold 0, 5 lines / 50 tokens (`.jscpd.json`); the screens of the manual exist and are written by an e2e test (not their age, ADR 0166) | R-01 |
| `literals` | Dylint lint `no_literals` on the product crates (`tools/lints/no_literals`, own test cases), ESLint rules from `web/eslint.literals.config.js` once `web/package.json` exists | R-06, 3.2 |
| `accuracy tools` | builds and vets the Go measuring tools under `tools/accuracy`, checks the SCIP import tool, compiles the Python scripts and runs `test_truth_imports.py` (tests without their reference tool are skipped). Not in the ruleset yet (issue #1627). | issue #1627 |
| `codegen` | regenerates the error code artifacts and fails on any diff; i18n keys and tokens follow (there is no OpenAPI client, ADR 0215) | 17.3 (6) |
| `bench` | skipped in pull requests and in the merge queue (ADR 0165), runs on request; the benchmarks run every night in `bench-nightly.yml` | 16.1 |
| `e2e` | placeholder until the frontend project (`web/package.json`) exists | 17.3 |

The placeholder `e2e` passes with a clearly printed "NOT ACTIVE YET" notice.
As soon as `web/package.json` appears, the job fails on purpose until it is wired up, so a placeholder cannot be forgotten.

## Run time and queue (December 2026)

The runners are shared by all open pull requests, so the minutes of the longest jobs (`test`, `e2e`) set how long a pull request waits. Measures that shorten them: `[profile.dev.package."*"] opt-level = 2` in `Cargo.toml` (libraries of others optimised in test builds), two Playwright workers in `e2e` (three were tried: the click on "New" in the helper `openNewForm` timed out once under the load) (one server and one data folder per worker), and `pr-title` in its own workflow, so editing a title or description no longer restarts the run. More jobs in parallel would not help: the number of concurrent runners is the bottleneck.

## Scheduled runs and the merge queue (ADR 0165)

- `bench-nightly.yml` (02:17 UTC): `tools/bench/ci.sh` on `main` against the last commit that is a day old. Failure: issue `bench-regression`.
- `coverage-nightly.yml` (03:52 UTC): `cargo llvm-cov` over `codeskimr_domain` and `codeskimr_application`, compared with the target of 80 % lines (blueprint 17.1, ADR 0215) by `tools/ci/check_coverage.sh`. Only a warning and a line in the job summary until the figure is known (issue #1607).
- `deps-daily.yml` (04:43 UTC): `tools/ci/audit.sh strict` and `cargo deny` for the three workspaces; yanked crates fail here. Failure: issue `deps-yanked`.
- `screens-nightly.yml` (03:31 UTC): `node tools/manual/check-screens.mjs --age`, no screen of the manual older than its e2e test (ADR 0166). Failure: issue `screens-stale`. The Release workflow runs the same check first.
- `ci.yml` reacts to `merge_group`. Turning the queue on, and taking `bench` out of the required checks, are changes of the ruleset (product owner). `pr-title` and `bench` are skipped in the queue.

## The `no_literals` lint

Rule R-06 is enforced by a Dylint lint in `tools/lints/no_literals`. It is a separate Cargo workspace with its own pinned nightly toolchain (`rust-toolchain.toml`), because lints link against compiler internals.

- Run it from the repository root: the check for `tests/` and `benches/` looks for `Cargo.toml` by relative path. Elsewhere, test files would be reported (safe direction).
- Run it locally: `cargo install --locked cargo-dylint@6.4.0 dylint-link@6.4.0`, then `cargo dylint --path tools/lints/no_literals --workspace` in the repository root.
- Its test cases are UI tests in `tools/lints/no_literals/ui/` (`flagged.rs`, `exempt.rs`, `consts.rs`, `build.rs`, `macro_definition.rs` with their `.stderr`). Run them with `cargo test` inside the lint folder. When the lint output changes on purpose, copy the new actual output (printed as `/tmp/<name>.stage-id.stderr`) over the `.stderr` file.
- What is reported: numbers other than `0` and `1` (also `0.0`), strings, characters, byte strings, floats, enum discriminants, array lengths and `concat!` calls and format strings with fixed text (`format!("{a}/{b}")`; `println!`/`eprintln!` always, because of the line break, `write!(f, "{x}")` only if it has fixed text). Error code `CHK-101`. A format string that consists only of placeholders and constants (`format!("{PREFIX}{name}{SUFFIX}")`) has no fixed text and is allowed on purpose: it joins named values, and the text itself lives in a constant, so nothing is hidden (review finding L-2). The rule is not meant to forbid joining; it forbids text and numbers written inside functions, so a separator or word typed into the template (`format!("{a}/{b}")`) is still reported.
- What is not reported (blueprint 3.2): `0`, `1`, booleans; test code (`#[cfg(test)]`, `#[test]`, and files in `tests/` or `benches/` directly below a crate root; a module named `tests` inside `src/` is still checked); the value of a `const` or `static` in a file named `consts.rs`; build scripts (`build.rs`); attributes and doc comments; text produced by foreign macros (derives, `std`).
- Interpretation (ADR 0043): developer tooling under `tools/` (code generator, CI scripts) and generated code in `OUT_DIR` are not product code and are not checked. Code behind `cfg(feature)` or another platform is not compiled by the Linux job and not checked. A literal written on the transcriber side of a `macro_rules!` (right of `=>`) is reported once, where the macro is defined, whether or not the defining crate uses it; attributes, `extern "C"`, `env!`-like built-ins and macros that generate test code are not reported, and a macro in `consts.rs` gets no exemption. This also covers macros from other workspace crates, whose users see them as foreign code (issue #26).
- Silencing: the step "no_literals is not silenced" of the `literals` job fails when the name `no_literals` appears in a Rust file, a `Cargo.toml` or `.cargo/` outside `tools/lints/no_literals/`. That covers `allow`, `expect`, `warn`, `cfg_attr`, `[lints]` tables and compiler flags, also over several lines. It does not read workflow files or scripts (`-A no_literals` or `--cap-lints allow` there is caught in review, since it changes the CI file).
- Moving the toolchain: change the date in `rust-toolchain.toml` together with `dylint_linting` and `dylint_testing` (`cargo dylint new` shows the matching date), fix the lint if the compiler API changed, and run the lint tests.
- TypeScript: `web/eslint.literals.config.js` sets `no-magic-numbers` (only 0 and 1) and `i18next/no-literal-string`, with the same exceptions (`*.test.ts`, `*.spec.ts`, `tests/`, `consts.ts`, generated files). The same file forbids non-null assertions (`value!`, rule R-10, `@typescript-eslint/no-non-null-assertion`): narrow the type with a check or `Show` instead. The job runs it as soon as `web/package.json` exists, so that WP for the frontend must add `eslint`, `typescript-eslint` and `eslint-plugin-i18next` as dev dependencies.

## Changing the pipeline

Never rename a job without updating the ruleset. Never loosen a check to get a PR green.
When a check is added, tell the product owner so it can be added as required.

## Architecture check: scope and limits

- Crate rules: direct dependencies only (normal, dev and build). Cargo rejects crate cycles itself.
- Module cycles: nodes are the top-level modules of a crate (`src/<name>.rs` or `src/<name>/`); edges come from `crate::`, `super::` and `self::` paths (comments and string literals are ignored). `lib.rs` and `main.rs` are the root and not a node. Cycles hidden behind re-exports or `use` of a glob from the root are not seen; the check can only report too little, never a false cycle from text in comments.
